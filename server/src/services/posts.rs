//! 글: 초안 만들기, 읽기, 고치기(자동 저장), 지우기.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    content,
    error::{ApiError, ErrorCode},
    models::PostState,
    repositories::{
        self, BlogId,
        posts::{PostRow, PostSummaryRow},
    },
};

/// 빈 문서. Tiptap이 빈 에디터에서 내놓는 것과 같다(문서는 블록이 하나 이상 있어야 한다).
fn empty_body() -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph" }] })
}

/// 빈 초안을 만든다.
pub async fn create(pool: &PgPool, clock: &dyn Clock, blog: BlogId) -> Result<PostRow, ApiError> {
    Ok(repositories::posts::insert_draft(pool, blog, "", &empty_body(), clock.now()).await?)
}

/// 글 목록: 최근 고친 순. `state`가 있으면 그 상태의 글만.
pub async fn list(
    pool: &PgPool,
    blog: BlogId,
    state: Option<PostState>,
) -> Result<Vec<PostSummaryRow>, ApiError> {
    Ok(repositories::posts::list(pool, blog, state).await?)
}

/// 글 하나. 이 블로그에 없으면 `not_found`.
pub async fn get(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<PostRow, ApiError> {
    repositories::posts::of_blog(pool, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)
}

/// 주인이 고친 제목, 본문, 카테고리. 자동 저장이 보낸다.
pub struct PostEdit {
    pub title: String,
    /// ProseMirror JSON
    pub body: Value,
    /// 쓰는 동안에는 비어 있어도 된다.
    pub category_id: Option<Uuid>,
}

/// 글을 고친다(자동 저장). 글이나 카테고리가 이 블로그에 없으면 `not_found`.
///
/// 본문은 IR로 바꿔 본다. 서버가 모르는 노드나 마크, 허락하지 않는 링크가 있으면 `validation`이다.
pub async fn update(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    edit: PostEdit,
) -> Result<PostRow, ApiError> {
    content::from_prosemirror(&edit.body)
        .map_err(|e| ApiError::validation(format!("본문: {e}")))?;
    repositories::posts::update(
        pool,
        blog,
        id,
        &edit.title,
        &edit.body,
        edit.category_id,
        clock.now(),
    )
    .await
    .map_err(|e| {
        if repositories::posts::is_unknown_category(&e) {
            ApiError::not_found()
        } else {
            e.into()
        }
    })?
    .ok_or_else(ApiError::not_found)
}

/// 글을 발행한다: 그 순간의 제목, 본문, 카테고리가 발행본이 되고 글이 공개된다. 발행한 글을 돌려준다.
///
/// 트랜잭션 하나에서 글을 잠그고 한다.
///
/// 1. 이 블로그에 없으면 `not_found`
/// 2. 카테고리가 없으면 `category_required`
/// 3. 글 번호가 없으면(처음 발행) 블로그의 다음 글 번호를 매긴다
/// 4. 발행일이 없으면 오늘(블로그 시간대)로 적는다
/// 5. 지금의 제목, 본문, 카테고리를 발행본으로 굳히고 상태를 공개로 바꾼다
///
/// 다시 발행해도 글 번호와 발행일은 그대로다.
pub async fn publish(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    _version: i64,
) -> Result<PostRow, ApiError> {
    let mut tx = pool.begin().await?;
    let post = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if post.category_id.is_none() {
        return Err(ApiError::new(
            ErrorCode::CategoryRequired,
            "카테고리를 골라야 발행한다",
        ));
    }
    let number = match post.number {
        Some(number) => number,
        None => repositories::blogs::take_post_number(&mut *tx, blog).await?,
    };
    let published_on = post.published_on.unwrap_or_else(|| clock.today());
    let post =
        repositories::posts::publish(&mut *tx, blog, id, number, published_on, clock.now()).await?;
    tx.commit().await?;
    Ok(post)
}

/// 글을 지운다. 이 블로그에 없으면 `not_found`.
///
/// 지금은 초안밖에 없다. 공개 글을 `post_is_public`으로 거절하는 규칙은 발행 티켓(#27)이,
/// 그 글만 쓰던 그림을 함께 지우는 일은 그림 티켓(#25)이 여기에 더한다.
pub async fn delete(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<(), ApiError> {
    if repositories::posts::delete(pool, blog, id).await? {
        Ok(())
    } else {
        Err(ApiError::not_found())
    }
}
