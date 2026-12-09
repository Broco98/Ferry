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
    services::{self, writing_records::PostText},
    storage::Storage,
};

fn tiptap_empty_doc() -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph" }] })
}

pub async fn create(pool: &PgPool, clock: &dyn Clock, blog: BlogId) -> Result<PostRow, ApiError> {
    Ok(repositories::posts::insert_draft(pool, blog, "", &tiptap_empty_doc(), clock.now()).await?)
}

pub async fn list(
    pool: &PgPool,
    blog: BlogId,
    state: Option<PostState>,
) -> Result<Vec<PostSummaryRow>, ApiError> {
    Ok(repositories::posts::list(pool, blog, state).await?)
}

pub async fn get(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<PostRow, ApiError> {
    repositories::posts::of_blog(pool, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)
}

pub struct PostEdit {
    pub title: String,
    pub body: Value,
    pub category_id: Option<Uuid>,
}

pub async fn update(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    seen_version: i64,
    edit: PostEdit,
) -> Result<Edited<PostRow>, ApiError> {
    let blocks = content::from_prosemirror(&edit.body)
        .map_err(|e| ApiError::validation(format!("본문: {e}")))?;
    let mut tx = pool.begin().await?;
    let current = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if current.version != seen_version {
        return Ok(Edited::Conflict(current));
    }
    let blocks_before = content::from_prosemirror(&current.body)
        .map_err(|e| ApiError::internal(format!("글 {id}의 본문: {e}")))?;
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
    services::writing_records::record_edit(
        &mut tx,
        clock,
        blog,
        PostText {
            title: &current.title,
            body: &blocks_before,
        },
        PostText {
            title: &edit.title,
            body: &blocks,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Edited::Saved(post))
}

pub async fn publish(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    seen_version: i64,
) -> Result<Edited<PostRow>, ApiError> {
    let mut tx = pool.begin().await?;
    let post = repositories::posts::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if post.version != seen_version {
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
    services::writing_records::record_publish(&mut tx, clock, blog).await?;
    tx.commit().await?;
    Ok(Edited::Saved(post))
}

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
    let released = services::images::release_before_delete(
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
