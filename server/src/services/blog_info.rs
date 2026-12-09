use std::collections::{BTreeSet, HashMap};

use chrono::{Datelike, Days, NaiveDate};
use sqlx::PgPool;

use crate::{
    content,
    error::ApiError,
    repositories::{self, BlogId},
};

const YEAR_DAYS: u64 = 365;
const WRITING_LEVEL_STARTS: [i64; 3] = [300, 1_500, 5_000];
const PUBLISHED_DAY_LEVEL: u8 = 3;
const WEEK: Days = Days::new(7);

pub struct BlogInfo {
    pub public_posts: usize,
    pub writing_days: usize,
    pub reading_minutes: u32,
    pub first_published_on: Option<NaiveDate>,
    pub longest_streak_weeks: usize,
    pub current_streak_weeks: usize,
}

pub struct WritingRecordYear {
    pub days: Vec<RecordDay>,
    pub writing_days: usize,
    pub published_posts: usize,
}

pub struct RecordDay {
    pub date: NaiveDate,
    pub amount: Option<i64>,
    pub published_posts: usize,
}

impl RecordDay {
    pub fn level(&self) -> u8 {
        let written = self.amount.map_or(0, |amount| {
            let passed = WRITING_LEVEL_STARTS
                .iter()
                .filter(|&&start| amount >= start)
                .count();
            1 + u8::try_from(passed).unwrap_or(u8::MAX)
        });
        if self.published_posts > 0 {
            written.max(PUBLISHED_DAY_LEVEL)
        } else {
            written
        }
    }
}

struct PublicPost {
    published_on: NaiveDate,
    reading_minutes: u32,
}

pub async fn with_writing_record(
    pool: &PgPool,
    blog: BlogId,
    today: NaiveDate,
) -> Result<(BlogInfo, WritingRecordYear), ApiError> {
    let posts = public_posts(pool, blog).await?;
    let year_start = today - Days::new(YEAR_DAYS - 1);
    let first_drawn =
        year_start - Days::new(u64::from(year_start.weekday().num_days_from_sunday()));
    let amounts: HashMap<NaiveDate, i64> =
        repositories::writing_records::between(pool, blog, first_drawn, today)
            .await?
            .into_iter()
            .map(|row| (row.written_on, row.amount))
            .collect();
    let in_year = |date: &NaiveDate| (year_start..=today).contains(date);
    let writing_days = amounts.keys().filter(|date| in_year(date)).count();
    let mut published_on_day: HashMap<NaiveDate, usize> = HashMap::new();
    for post in &posts {
        *published_on_day.entry(post.published_on).or_default() += 1;
    }
    let days = first_drawn
        .iter_days()
        .take_while(|date| *date <= today)
        .map(|date| RecordDay {
            date,
            amount: amounts.get(&date).copied(),
            published_posts: published_on_day.get(&date).copied().unwrap_or(0),
        })
        .collect();
    let weeks: BTreeSet<NaiveDate> = posts.iter().map(|p| week_of(p.published_on)).collect();
    let info = BlogInfo {
        public_posts: posts.len(),
        writing_days,
        reading_minutes: posts.iter().map(|p| p.reading_minutes).sum(),
        first_published_on: posts.iter().map(|p| p.published_on).min(),
        longest_streak_weeks: longest_streak(&weeks),
        current_streak_weeks: current_streak(&weeks, today),
    };
    let record = WritingRecordYear {
        days,
        writing_days,
        published_posts: posts.iter().filter(|p| in_year(&p.published_on)).count(),
    };
    Ok((info, record))
}

async fn public_posts(pool: &PgPool, blog: BlogId) -> Result<Vec<PublicPost>, ApiError> {
    repositories::posts::published_bodies(pool, blog)
        .await?
        .into_iter()
        .map(|row| {
            let blocks = content::from_prosemirror(&row.body)
                .map_err(|e| ApiError::internal(format!("공개 글의 발행본: {e}")))?;
            Ok(PublicPost {
                published_on: row.published_on,
                reading_minutes: content::ir::reading_minutes(&blocks),
            })
        })
        .collect()
}

fn week_of(date: NaiveDate) -> NaiveDate {
    date - Days::new(u64::from(date.weekday().num_days_from_monday()))
}

fn longest_streak(weeks: &BTreeSet<NaiveDate>) -> usize {
    let mut longest = 0;
    let mut run = 0;
    let mut previous: Option<NaiveDate> = None;
    for &week in weeks {
        run = if previous.is_some_and(|p| p + WEEK == week) {
            run + 1
        } else {
            1
        };
        longest = longest.max(run);
        previous = Some(week);
    }
    longest
}

fn current_streak(weeks: &BTreeSet<NaiveDate>, today: NaiveDate) -> usize {
    let this_week = week_of(today);
    let mut week = if weeks.contains(&this_week) {
        this_week
    } else {
        this_week - WEEK
    };
    let mut run = 0;
    while weeks.contains(&week) {
        run += 1;
        week = week - WEEK;
    }
    run
}
