use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    content,
    error::ApiError,
    repositories::{self, BlogId, posts::PublishedSummaryRow},
    services::categories::CategoryNode,
};

pub const PAGE_SIZE: u32 = 20;
pub const RECENT_POSTS: i64 = 3;

pub struct PostListPage {
    pub posts: Vec<PublishedSummaryRow>,
    pub has_older: bool,
}

pub async fn home(pool: &PgPool, blog: BlogId, page: u32) -> Result<PostListPage, ApiError> {
    let (limit, offset) = limit_and_offset(page);
    let posts = repositories::posts::published_list(pool, blog, limit, offset).await?;
    Ok(list_page(posts))
}

pub async fn category_posts(
    pool: &PgPool,
    blog: BlogId,
    category_id: Uuid,
    page: u32,
) -> Result<PostListPage, ApiError> {
    let (limit, offset) = limit_and_offset(page);
    let posts =
        repositories::posts::published_list_in_category(pool, blog, category_id, limit, offset)
            .await?;
    Ok(list_page(posts))
}

pub async fn recent_posts(
    pool: &PgPool,
    blog: BlogId,
) -> Result<Vec<PublishedSummaryRow>, ApiError> {
    Ok(repositories::posts::published_list(pool, blog, RECENT_POSTS, 0).await?)
}

fn limit_and_offset(page: u32) -> (i64, i64) {
    let offset = i64::from(page.saturating_sub(1)) * i64::from(PAGE_SIZE);
    (i64::from(PAGE_SIZE) + 1, offset)
}

fn list_page(mut posts: Vec<PublishedSummaryRow>) -> PostListPage {
    let has_older = posts.len() > PAGE_SIZE as usize;
    posts.truncate(PAGE_SIZE as usize);
    PostListPage { posts, has_older }
}

pub struct ReaderCategory {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
    pub post_count: i64,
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
        .filter_map(|node| reader_category(node, &counts))
        .collect())
}

fn reader_category(node: CategoryNode, counts: &HashMap<Uuid, i64>) -> Option<ReaderCategory> {
    let children: Vec<ReaderCategory> = node
        .children
        .into_iter()
        .filter_map(|child| reader_category(child, counts))
        .collect();
    let own = counts.get(&node.category.id).copied().unwrap_or(0);
    let post_count = own + children.iter().map(|c| c.post_count).sum::<i64>();
    (post_count > 0).then_some(ReaderCategory {
        id: node.category.id,
        number: node.category.number,
        name: node.category.name,
        post_count,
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
    pub title: String,
    pub published_on: NaiveDate,
    pub category_name: String,
    pub category_number: i64,
    pub safe_body_html: String,
}

pub async fn post(
    pool: &PgPool,
    blog: BlogId,
    number: i64,
) -> Result<Option<PublishedPost>, ApiError> {
    let Some(row) = repositories::posts::published_by_number(pool, blog, number).await? else {
        return Ok(None);
    };
    let blocks = content::from_prosemirror(&row.body)
        .map_err(|e| ApiError::internal(format!("글 {number}의 발행본: {e}")))?;
    Ok(Some(PublishedPost {
        title: row.title,
        published_on: row.published_on,
        category_name: row.category_name,
        category_number: row.category_number,
        safe_body_html: content::html::render(&blocks),
    }))
}
