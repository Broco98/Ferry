//! 독자가 읽는 것: 공개 글. 독자는 발행본만 본다.

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    content,
    error::ApiError,
    repositories::{self, BlogId, blogs::BlogProfile, posts::PublishedSummaryRow},
    services::categories::CategoryNode,
};

/// 블로그 이름과 블로그 소개.
pub async fn blog(pool: &PgPool, blog: BlogId) -> Result<BlogProfile, ApiError> {
    Ok(repositories::blogs::profile(pool, blog).await?)
}

/// 공개 글 목록 한 페이지에 보이는 글 수.
pub const PAGE_SIZE: u32 = 20;

/// 공개 글 목록의 한 페이지.
pub struct PostListPage {
    /// 발행일 최신순
    pub posts: Vec<PublishedSummaryRow>,
    /// 다음 페이지(더 오래된 글)가 있다.
    pub has_older: bool,
}

/// 홈의 공개 글 목록: 발행일 최신순, `page`(1부터)번째 페이지.
pub async fn home(pool: &PgPool, blog: BlogId, page: u32) -> Result<PostListPage, ApiError> {
    let (limit, offset) = page_window(page);
    let posts = repositories::posts::published_list(pool, blog, limit, offset).await?;
    Ok(list_page(posts))
}

/// 카테고리 글 목록: 이 카테고리와 그 하위 카테고리의 공개 글(발행본의 카테고리 기준).
/// 발행일 최신순, `page`(1부터)번째 페이지.
pub async fn category_posts(
    pool: &PgPool,
    blog: BlogId,
    category_id: Uuid,
    page: u32,
) -> Result<PostListPage, ApiError> {
    let (limit, offset) = page_window(page);
    let posts =
        repositories::posts::published_list_in_category(pool, blog, category_id, limit, offset)
            .await?;
    Ok(list_page(posts))
}

/// `page`번째 페이지를 읽을 (limit, offset). 하나 더 읽어 다음 페이지가 있는지 본다([`list_page`]).
fn page_window(page: u32) -> (i64, i64) {
    let offset = i64::from(page.saturating_sub(1)) * i64::from(PAGE_SIZE);
    (i64::from(PAGE_SIZE) + 1, offset)
}

fn list_page(mut posts: Vec<PublishedSummaryRow>) -> PostListPage {
    let has_older = posts.len() > PAGE_SIZE as usize;
    posts.truncate(PAGE_SIZE as usize);
    PostListPage { posts, has_older }
}

/// 독자의 카테고리 목록에 보이는 카테고리 하나.
pub struct ReaderCategory {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
    /// 이 카테고리와 하위 카테고리의 공개 글 수(발행본의 카테고리 기준)
    pub post_count: i64,
    /// 공개 글이 있는 하위 카테고리. 만든 순
    pub children: Vec<ReaderCategory>,
}

/// 독자의 카테고리 목록(트리). 하위까지 공개 글이 하나도 없는 카테고리는 빠진다. 형제 사이는 만든 순이다.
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

/// 하위까지 공개 글이 하나도 없으면 `None`.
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

/// 독자의 카테고리 목록에서 이 카테고리 번호의 카테고리. 목록에 없으면 독자에게는 없는 카테고리다.
pub fn find_category(categories: &[ReaderCategory], number: i64) -> Option<&ReaderCategory> {
    categories.iter().find_map(|c| {
        if c.number == number {
            Some(c)
        } else {
            find_category(&c.children, number)
        }
    })
}

/// 독자가 여는 공개 글 하나(발행본).
pub struct PublishedPost {
    pub title: String,
    pub published_on: NaiveDate,
    pub category_name: String,
    pub category_number: i64,
    /// 발행본 본문을 렌더한 HTML. 글자는 이스케이프했고, 링크는 http, https, mailto만 남았다.
    pub body_html: String,
}

/// 이 글 번호의 공개 글. 초안, 비공개 글, 지운 글, 없는 번호는 모두 `None`이다(로그인한 주인에게도).
///
/// 본문은 요청마다 발행본 JSON에서 렌더한다.
pub async fn post(
    pool: &PgPool,
    blog: BlogId,
    number: i64,
) -> Result<Option<PublishedPost>, ApiError> {
    let Some(row) = repositories::posts::published_by_number(pool, blog, number).await? else {
        return Ok(None);
    };
    // 발행본은 저장할 때 검사한 본문이다. 바꾸지 못하면 서버의 잘못이다.
    let blocks = content::from_prosemirror(&row.body)
        .map_err(|e| ApiError::internal(format!("글 {number}의 발행본: {e}")))?;
    Ok(Some(PublishedPost {
        title: row.title,
        published_on: row.published_on,
        category_name: row.category_name,
        category_number: row.category_number,
        body_html: content::html::render(&blocks),
    }))
}
