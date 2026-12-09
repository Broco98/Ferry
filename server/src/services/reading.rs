use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::BLOG_TIME_ZONE,
    content::{self, html::RenderedBody},
    error::ApiError,
    repositories::{
        self, BlogId,
        posts::{PublishedCardRow, PublishedSummaryRow},
    },
    services::categories::CategoryNode,
};

pub const PAGE_SIZE: u32 = 20;
pub const MAX_LOADED_PAGES: u32 = 20;
pub const RECENT_POSTS: i64 = 3;
pub const HOME_CARDS: i64 = 6;
pub const COVER_COLORS: usize = 6;
const EXCERPT_CHARACTERS: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Newest,
    Oldest,
}

pub struct Cover {
    pub image_url: Option<String>,
    pub color: usize,
}

pub struct PostCard {
    pub number: i64,
    pub title: String,
    pub excerpt: String,
    pub category_name: String,
    pub published_on: NaiveDate,
    pub reading_minutes: u32,
    pub cover: Cover,
}

pub struct PostCardPage {
    pub cards: Vec<PostCard>,
    pub has_more: bool,
}

pub struct PageRange {
    pub first: u32,
    pub last: u32,
}

impl PageRange {
    pub fn new(first: u32, loaded: Option<u32>) -> Self {
        let first = first.max(1);
        let last = loaded
            .unwrap_or(first)
            .clamp(first, first + MAX_LOADED_PAGES - 1);
        Self { first, last }
    }

    fn limit_and_offset(&self) -> (i64, i64) {
        let pages = i64::from(self.last - self.first + 1);
        let offset = i64::from(self.first - 1) * i64::from(PAGE_SIZE);
        (pages * i64::from(PAGE_SIZE) + 1, offset)
    }
}

pub async fn all_posts(
    pool: &PgPool,
    blog: BlogId,
    categories: &[ReaderCategory],
    order: Order,
    range: &PageRange,
) -> Result<PostCardPage, ApiError> {
    let (limit, offset) = range.limit_and_offset();
    let rows =
        repositories::posts::published_cards(pool, blog, order == Order::Newest, limit, offset)
            .await?;
    card_page(rows, categories, range)
}

pub async fn category_posts(
    pool: &PgPool,
    blog: BlogId,
    categories: &[ReaderCategory],
    category_id: Uuid,
    order: Order,
    range: &PageRange,
) -> Result<PostCardPage, ApiError> {
    let (limit, offset) = range.limit_and_offset();
    let rows = repositories::posts::published_cards_in_category(
        pool,
        blog,
        category_id,
        order == Order::Newest,
        limit,
        offset,
    )
    .await?;
    card_page(rows, categories, range)
}

pub async fn home_cards(
    pool: &PgPool,
    blog: BlogId,
    categories: &[ReaderCategory],
) -> Result<Vec<PostCard>, ApiError> {
    let rows = repositories::posts::published_cards(pool, blog, true, HOME_CARDS, 0).await?;
    rows.into_iter()
        .map(|row| post_card(row, categories))
        .collect()
}

pub async fn recent_posts(
    pool: &PgPool,
    blog: BlogId,
) -> Result<Vec<PublishedSummaryRow>, ApiError> {
    Ok(repositories::posts::published_list(pool, blog, RECENT_POSTS, 0).await?)
}

fn card_page(
    mut rows: Vec<PublishedCardRow>,
    categories: &[ReaderCategory],
    range: &PageRange,
) -> Result<PostCardPage, ApiError> {
    let shown = (range.last - range.first + 1) as usize * PAGE_SIZE as usize;
    let has_more = rows.len() > shown;
    rows.truncate(shown);
    let cards = rows
        .into_iter()
        .map(|row| post_card(row, categories))
        .collect::<Result<_, _>>()?;
    Ok(PostCardPage { cards, has_more })
}

fn post_card(row: PublishedCardRow, categories: &[ReaderCategory]) -> Result<PostCard, ApiError> {
    let blocks = content::from_prosemirror(&row.body)
        .map_err(|e| ApiError::internal(format!("글 {}의 발행본: {e}", row.number)))?;
    let color = find_category(categories, row.category_number).map_or(0, |c| c.cover_color);
    let excerpt = content::ir::first_paragraph_text(&blocks)
        .map(|text| text.chars().take(EXCERPT_CHARACTERS).collect())
        .unwrap_or_default();
    Ok(PostCard {
        number: row.number,
        title: row.title,
        excerpt,
        category_name: row.category_name,
        published_on: row.published_on,
        reading_minutes: content::ir::reading_minutes(&blocks),
        cover: Cover {
            image_url: content::ir::first_image(&blocks).map(|image| image.file.url()),
            color,
        },
    })
}

pub fn total_posts(categories: &[ReaderCategory]) -> i64 {
    categories.iter().map(|c| c.post_count).sum()
}

pub struct ReaderCategory {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
    pub post_count: i64,
    pub cover_color: usize,
    pub children: Vec<ReaderCategory>,
}

pub async fn categories(pool: &PgPool, blog: BlogId) -> Result<Vec<ReaderCategory>, ApiError> {
    let tree = super::categories::tree(pool, blog).await?;
    let counts: HashMap<Uuid, i64> = repositories::posts::public_count_by_category(pool, blog)
        .await?
        .into_iter()
        .collect();
    Ok(tree
        .into_iter()
        .enumerate()
        .filter_map(|(rank, node)| reader_category(node, &counts, rank % COVER_COLORS))
        .collect())
}

fn reader_category(
    node: CategoryNode,
    counts: &HashMap<Uuid, i64>,
    cover_color: usize,
) -> Option<ReaderCategory> {
    let children: Vec<ReaderCategory> = node
        .children
        .into_iter()
        .filter_map(|child| reader_category(child, counts, cover_color))
        .collect();
    let own = counts.get(&node.category.id).copied().unwrap_or(0);
    let post_count = own + children.iter().map(|c| c.post_count).sum::<i64>();
    (post_count > 0).then_some(ReaderCategory {
        id: node.category.id,
        number: node.category.number,
        name: node.category.name,
        post_count,
        cover_color,
        children,
    })
}

pub fn find_category(categories: &[ReaderCategory], number: i64) -> Option<&ReaderCategory> {
    categories.iter().find_map(|c| {
        if c.number == number {
            Some(c)
        } else {
            find_category(&c.children, number)
        }
    })
}

pub fn category_path(categories: &[ReaderCategory], number: i64) -> Vec<&ReaderCategory> {
    for category in categories {
        if category.number == number {
            return vec![category];
        }
        let mut path = category_path(&category.children, number);
        if !path.is_empty() {
            path.insert(0, category);
            return path;
        }
    }
    Vec::new()
}

pub struct PublishedPost {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub last_published_on: NaiveDate,
    pub reading_minutes: u32,
    pub category_number: i64,
    pub body: RenderedBody,
}

pub async fn post(
    pool: &PgPool,
    blog: BlogId,
    number: i64,
    taken_ids: &[&str],
) -> Result<Option<PublishedPost>, ApiError> {
    let Some(row) = repositories::posts::published_by_number(pool, blog, number).await? else {
        return Ok(None);
    };
    let blocks = content::from_prosemirror(&row.body)
        .map_err(|e| ApiError::internal(format!("글 {number}의 발행본: {e}")))?;
    Ok(Some(PublishedPost {
        number,
        title: row.title,
        published_on: row.published_on,
        last_published_on: row.published_at.with_timezone(&BLOG_TIME_ZONE).date_naive(),
        reading_minutes: content::ir::reading_minutes(&blocks),
        category_number: row.category_number,
        body: content::html::render(&blocks, taken_ids),
    }))
}

pub const OTHER_POSTS_IN_CATEGORY: i64 = 4;

pub struct PostEnd {
    pub other_posts: Vec<PublishedSummaryRow>,
    pub previous: Option<PublishedSummaryRow>,
    pub next: Option<PublishedSummaryRow>,
}

pub async fn post_end(
    pool: &PgPool,
    blog: BlogId,
    post: &PublishedPost,
    category: &ReaderCategory,
) -> Result<PostEnd, ApiError> {
    let other_posts = repositories::posts::published_list_in_category_except(
        pool,
        blog,
        category.id,
        post.number,
        OTHER_POSTS_IN_CATEGORY,
    )
    .await?;
    let previous =
        repositories::posts::published_just_before(pool, blog, post.published_on, post.number)
            .await?;
    let next =
        repositories::posts::published_just_after(pool, blog, post.published_on, post.number)
            .await?;
    Ok(PostEnd {
        other_posts,
        previous,
        next,
    })
}
