//! 글: 초안 만들기, 읽기, 고치기(자동 저장), 발행, 비공개로 바꾸기, 지우기.
//!
//! 본문의 그림: 저장할 때마다 지금 본문이 쓰는 그림의 사용 기록을 다시 적고([`update`]),
//! 발행할 때마다 발행본이 쓰는 그림의 사용 기록을 다시 적는다([`publish`]).
//! 글을 지울 때 그 글(지금 본문과 발행본)만 쓰던 그림을 함께 지운다([`delete`]).

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    content,
    error::{ApiError, Edited, ErrorCode},
    models::{ImageUser, PostState},
    repositories::{
        self, BlogId,
        posts::{PostRow, PostSummaryRow},
    },
    services,
    storage::Storage,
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
/// 저장하면 같은 트랜잭션에서 지금 본문이 쓰는 그림의 사용 기록을 다시 적는다(본문에서 뺀 그림은 지우지 않는다).
///
/// `version`은 이 기기가 마지막으로 받은 것이다. 지금 글의 것과 다르면(그 사이 다른 기기가 고쳤으면)
/// 고치지 않고 [`Edited::Conflict`]로 지금 글을 준다. 같으면 고치고 `version`을 올린다.
pub async fn update(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    version: i64,
    edit: PostEdit,
) -> Result<Edited<PostRow>, ApiError> {
    let blocks = content::from_prosemirror(&edit.body)
        .map_err(|e| ApiError::validation(format!("본문: {e}")))?;
    let mut tx = pool.begin().await?;
    let current = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if current.version != version {
        return Ok(Edited::Conflict(current));
    }
    let post = repositories::posts::update(
        &mut *tx,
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
    .ok_or_else(ApiError::not_found)?;
    services::images::record_uses(
        &mut tx,
        blog,
        ImageUser::PostBody(id),
        &content::ir::images(&blocks),
    )
    .await?;
    tx.commit().await?;
    Ok(Edited::Saved(post))
}

/// 글을 발행한다: 그 순간의 제목, 본문, 카테고리가 발행본이 되고 글이 공개된다. 발행한 글을 돌려준다.
///
/// 트랜잭션 하나에서 글을 잠그고 한다.
///
/// 1. 이 블로그에 없으면 `not_found`
/// 2. `version`이 지금 글의 것과 다르면(주인이 본 것과 내용이 다르면) 발행하지 않고 [`Edited::Conflict`]로 지금 글을 준다
/// 3. 카테고리가 없으면 `category_required`
/// 4. 글 번호가 없으면(처음 발행) 블로그의 다음 글 번호를 매긴다
/// 5. 발행일이 없으면 오늘(블로그 시간대)로 적는다
/// 6. 지금의 제목, 본문, 카테고리를 발행본으로 굳히고 상태를 공개로 바꾼다
/// 7. 발행본이 쓰는 그림의 사용 기록을 다시 적는다(독자는 공개 글의 발행본이 쓰는 그림만 연다)
///
/// 다시 발행해도 글 번호와 발행일은 그대로다. 발행은 글의 내용을 바꾸지 않으므로 `version`은 오르지 않는다.
pub async fn publish(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    version: i64,
) -> Result<Edited<PostRow>, ApiError> {
    let mut tx = pool.begin().await?;
    let post = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if post.version != version {
        return Ok(Edited::Conflict(post));
    }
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
    // 잠근 글의 지금 본문이 새 발행본이다. 저장할 때 검사한 본문이라 바꾸지 못하면 서버의 잘못이다.
    let blocks = content::from_prosemirror(&post.body)
        .map_err(|e| ApiError::internal(format!("글 {id}의 본문: {e}")))?;
    let post =
        repositories::posts::publish(&mut *tx, blog, id, number, published_on, clock.now()).await?;
    services::images::record_uses(
        &mut tx,
        blog,
        ImageUser::PostPublished(id),
        &content::ir::images(&blocks),
    )
    .await?;
    tx.commit().await?;
    Ok(Edited::Saved(post))
}

/// 공개 글을 비공개로 바꾼다: 독자에게서 사라진다. 비공개로 바꾼 글을 돌려준다.
///
/// - 이 블로그에 없으면 `not_found`
/// - 공개 글이 아니면(초안, 이미 비공개) `validation`
///
/// 글 번호, 발행일, 발행본은 남는다. 다시 발행하면 같은 글 주소로 돌아온다([`publish`]).
pub async fn unpublish(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<PostRow, ApiError> {
    let mut tx = pool.begin().await?;
    let post = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if post.state != PostState::Public {
        return Err(ApiError::validation("공개 글만 비공개로 바꾼다"));
    }
    let post = repositories::posts::unpublish(&mut *tx, blog, id).await?;
    tx.commit().await?;
    Ok(post)
}

/// 글을 지운다. 초안과 비공개 글만 지운다. 지운 글의 번호는 다시 쓰지 않는다.
///
/// - 이 블로그에 없으면 `not_found`
/// - 공개 글이면 `post_is_public`(먼저 비공개로 바꿔야 한다)
///
/// 트랜잭션 하나에서 글을 잠그고 판정한다. 판정하는 동안 다른 요청이 이 글을 발행하지 못한다.
///
/// 이 글(지금 본문과 발행본)이 쓰던 그림 가운데 다른 카드나 글이 쓰지 않는 그림도 함께 지운다.
/// 그림의 행은 이 트랜잭션에서, 파일은 커밋한 뒤에 지운다(커밋이 실패해도 파일이 남게).
pub async fn delete(
    pool: &PgPool,
    storage: &Storage,
    blog: BlogId,
    id: Uuid,
) -> Result<(), ApiError> {
    let mut tx = pool.begin().await?;
    let post = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if post.state == PostState::Public {
        return Err(ApiError::new(
            ErrorCode::PostIsPublic,
            "공개 글은 비공개로 바꾼 뒤에 지운다",
        ));
    }
    // 글 행을 지우면 사용 기록도 함께 지워지므로(어느 그림을 썼는지 모르게 되므로), 그림을 먼저 정리한다.
    let released = services::images::release(
        &mut tx,
        blog,
        &[ImageUser::PostBody(id), ImageUser::PostPublished(id)],
    )
    .await?;
    repositories::posts::delete(&mut *tx, blog, id).await?;
    tx.commit().await?;
    released.remove_files(pool, storage).await;
    Ok(())
}
