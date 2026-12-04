//! 독자가 읽는 것: 공개 글. 독자는 발행본만 본다.

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{
    content,
    error::ApiError,
    repositories::{self, BlogId, blogs::BlogProfile, posts::PublishedSummaryRow},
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
    let offset = i64::from(page.saturating_sub(1)) * i64::from(PAGE_SIZE);
    // 하나 더 읽어 다음 페이지가 있는지 본다.
    let mut posts =
        repositories::posts::published_list(pool, blog, i64::from(PAGE_SIZE) + 1, offset).await?;
    let has_older = posts.len() > PAGE_SIZE as usize;
    posts.truncate(PAGE_SIZE as usize);
    Ok(PostListPage { posts, has_older })
}

/// 독자가 여는 공개 글 하나(발행본).
pub struct PublishedPost {
    pub title: String,
    pub published_on: NaiveDate,
    pub category_name: String,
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
        body_html: content::html::render(&blocks),
    }))
}
