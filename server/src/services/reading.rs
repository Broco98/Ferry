//! 독자가 읽는 것: 공개 글. 독자는 발행본만 본다.

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{
    content,
    error::ApiError,
    repositories::{self, BlogId, blogs::BlogProfile},
};

/// 블로그 이름과 블로그 소개.
pub async fn blog(pool: &PgPool, blog: BlogId) -> Result<BlogProfile, ApiError> {
    Ok(repositories::blogs::profile(pool, blog).await?)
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
