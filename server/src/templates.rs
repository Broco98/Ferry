use askama::Template;
use chrono::{Datelike, NaiveDate};

use crate::services::blog_info::{BlogInfo, WritingRecordYear};

pub const PUBLIC_CSS: &str = include_str!("../static/public.css");
pub const PUBLIC_JS: &str = include_str!("../../frontend/src/public.js");
pub const FONT_STYLESHEET: &str = "/fonts/pretendard-1.3.9/pretendardvariable-dynamic-subset.css";
pub const FERRY_REPOSITORY: &str = "https://github.com/Broco98/Ferry";

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

const fn content_hash(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let mut hash = FNV1A_OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
}

const PUBLIC_CSS_HASH: u64 = content_hash(PUBLIC_CSS);
const PUBLIC_JS_HASH: u64 = content_hash(PUBLIC_JS);

pub fn stylesheet_href() -> String {
    format!("/assets/public.css?v={PUBLIC_CSS_HASH:016x}")
}

pub fn script_href() -> String {
    format!("/assets/public.js?v={PUBLIC_JS_HASH:016x}")
}

pub const FRAME_IDS: [&str; 4] = ["sidebar", "side-recent-title", "content", "menu-close"];

pub struct Frame {
    pub blog_name: String,
    pub tagline: String,
    pub threads_url: String,
    pub github_url: String,
    pub at_home: bool,
    pub at_all_posts: bool,
    pub total_posts: i64,
    pub categories: Vec<CategoryNavItem>,
    pub recent_posts: Vec<RecentPost>,
    pub crumbs: Vec<Crumb>,
}

impl Frame {
    pub fn blog_initial(&self) -> String {
        self.blog_name.chars().take(1).collect()
    }

    pub fn has_links(&self) -> bool {
        !self.threads_url.is_empty() || !self.github_url.is_empty()
    }
}

pub struct CategoryNavItem {
    pub number: i64,
    pub name: String,
    pub post_count: i64,
    pub current: bool,
    pub holds_current_post: bool,
    pub open: bool,
    pub children: Vec<CategoryNavItem>,
}

pub struct RecentPost {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
}

pub struct Crumb {
    pub name: String,
    pub href: Option<String>,
}

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    pub frame: Frame,
    pub blog_description: &'a str,
    pub blog_info: Vec<BlogInfoItem>,
    pub writing_record: WritingRecordView,
    pub list: PostListView,
}

pub struct BlogInfoItem {
    pub name: &'static str,
    pub value: String,
}

pub fn blog_info_items(info: &BlogInfo, today: NaiveDate) -> Vec<BlogInfoItem> {
    let item = |name, value| BlogInfoItem { name, value };
    vec![
        item("발행한 글", format!("{}편", info.public_posts)),
        item("글 쓴 날 (1년)", format!("{}일", info.writing_days)),
        item("다 읽는 데", reading_time(info.reading_minutes)),
        item(
            "첫 글",
            info.first_published_on
                .map_or_else(|| "—".to_owned(), |date| list_date(date, today)),
        ),
        item("최장 연속 발행", format!("{}주", info.longest_streak_weeks)),
        item("지금 연속 발행", format!("{}주", info.current_streak_weeks)),
    ]
}

pub fn reading_time(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes}분"),
        (hours, 0) => format!("{hours}시간"),
        (hours, minutes) => format!("{hours}시간 {minutes}분"),
    }
}

pub struct WritingRecordView {
    pub weeks: usize,
    pub months: Vec<MonthLabel>,
    pub cells: Vec<RecordCell>,
    pub writing_days: usize,
    pub published_posts: usize,
}

pub struct MonthLabel {
    pub column: usize,
    pub name: String,
}

pub struct RecordCell {
    pub level: u8,
    pub published: bool,
    pub title: String,
}

const DAYS_IN_WEEK: usize = 7;
const MONTH_LABEL_MIN_COLUMNS: usize = 3;

impl WritingRecordView {
    pub fn new(record: &WritingRecordYear, today: NaiveDate) -> Self {
        let weeks = record.days.len().div_ceil(DAYS_IN_WEEK);
        let mut months: Vec<MonthLabel> = Vec::new();
        let mut month_shown = None;
        for (index, week) in record.days.chunks(DAYS_IN_WEEK).enumerate() {
            let column = index + 1;
            let month = week[0].date.month();
            if month_shown == Some(month) {
                continue;
            }
            month_shown = Some(month);
            if weeks + 1 - column < MONTH_LABEL_MIN_COLUMNS {
                continue;
            }
            if months
                .last()
                .is_some_and(|m| column - m.column < MONTH_LABEL_MIN_COLUMNS)
            {
                months.pop();
            }
            months.push(MonthLabel {
                column,
                name: format!("{month}월"),
            });
        }
        let cells = record
            .days
            .iter()
            .map(|day| {
                let what = if day.published_posts > 0 {
                    format!("글을 쓰고 {}편 발행", day.published_posts)
                } else if day.amount.is_some() {
                    "글을 썼어요".to_owned()
                } else {
                    "기록 없음".to_owned()
                };
                RecordCell {
                    level: day.level(),
                    published: day.published_posts > 0,
                    title: format!("{} · {what}", list_date(day.date, today)),
                }
            })
            .collect();
        Self {
            weeks,
            months,
            cells,
            writing_days: record.writing_days,
            published_posts: record.published_posts,
        }
    }
}

pub struct PostCardView {
    pub number: i64,
    pub title: String,
    pub excerpt: String,
    pub category_name: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub reading_minutes: u32,
    pub cover_image_url: Option<String>,
    pub cover_color: usize,
}

pub struct PostListView {
    pub items: Vec<PostCardView>,
    pub as_list: bool,
    pub oldest_first: bool,
    pub total: i64,
    pub loaded_pages: u32,
    pub more_href: Option<String>,
    pub show_end: bool,
    pub sort_href: String,
    pub view_href: String,
}

impl PostListView {
    pub fn view_name(&self) -> &'static str {
        if self.as_list { "list" } else { "card" }
    }

    pub fn sort_name(&self) -> &'static str {
        if self.oldest_first { "old" } else { "new" }
    }
}

pub struct SubCategory {
    pub number: i64,
    pub name: String,
    pub post_count: i64,
}

#[derive(Template)]
#[template(path = "all_posts.html")]
pub struct AllPostsPage {
    pub frame: Frame,
    pub list: PostListView,
}

#[derive(Template)]
#[template(path = "post.html")]
pub struct PostPage<'a> {
    pub frame: Frame,
    pub title: &'a str,
    pub category_path: Vec<CategoryLink>,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub reading_minutes: u32,
    pub republished: Option<DateText>,
    pub safe_body_html: &'a str,
    pub sections: Vec<TocItem>,
    pub link_to_copy: String,
    pub other_posts: Option<OtherPosts>,
    pub previous: Option<PostLink>,
    pub next: Option<PostLink>,
}

#[derive(Clone)]
pub struct CategoryLink {
    pub number: i64,
    pub name: String,
}

pub struct DateText {
    pub date: NaiveDate,
    pub text: String,
}

pub struct TocItem {
    pub id: String,
    pub title: String,
    pub indented: bool,
}

pub struct PostLink {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
}

pub struct OtherPosts {
    pub parents: Vec<CategoryLink>,
    pub category: CategoryLink,
    pub posts: Vec<PostLink>,
    pub all_count: Option<i64>,
}

#[derive(Template)]
#[template(path = "category.html")]
pub struct CategoryPage<'a> {
    pub frame: Frame,
    pub category_name: &'a str,
    pub sub_categories: Vec<SubCategory>,
    pub list: PostListView,
}

#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundPage {
    pub frame: Frame,
}

pub fn korean_date(date: NaiveDate) -> String {
    format!("{}년 {}월 {}일", date.year(), date.month(), date.day())
}

pub fn list_date(date: NaiveDate, today: NaiveDate) -> String {
    if date.year() == today.year() {
        format!("{}월 {}일", date.month(), date.day())
    } else {
        korean_date(date)
    }
}

pub fn post_title(title: &str) -> &str {
    if title.trim().is_empty() {
        "제목 없음"
    } else {
        title
    }
}
