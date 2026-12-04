//! 글.

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::PostState;

pub struct PostRow {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    /// ProseMirror JSON
    pub body: Value,
    pub category_id: Option<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 초안을 만든다.
pub async fn insert_draft(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    title: &str,
    body: &Value,
    now: DateTime<Utc>,
) -> sqlx::Result<PostRow> {
    sqlx::query_as!(
        PostRow,
        r#"INSERT INTO posts (id, blog_id, state, title, body, version, created_at, updated_at)
           VALUES ($1, $2, 'draft', $3, $4, 1, $5, $5)
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at"#,
        Uuid::now_v7(),
        blog.as_uuid(),
        title,
        body,
        now,
    )
    .fetch_one(db)
    .await
}

/// 글 목록의 한 줄.
pub struct PostSummaryRow {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub updated_at: DateTime<Utc>,
}

/// 블로그의 글을 최근 고친 순으로. `state`가 있으면 그 상태의 글만.
pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    state: Option<PostState>,
) -> sqlx::Result<Vec<PostSummaryRow>> {
    sqlx::query_as!(
        PostSummaryRow,
        r#"SELECT id, state AS "state: PostState", title, updated_at
           FROM posts
           WHERE blog_id = $1 AND ($2::post_state IS NULL OR state = $2)
           ORDER BY updated_at DESC, id DESC"#,
        blog.as_uuid(),
        state as Option<PostState>,
    )
    .fetch_all(db)
    .await
}

/// 블로그의 글 하나.
pub async fn of_blog(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"SELECT id, state AS "state: PostState", title, body, category_id, version,
                  created_at, updated_at
           FROM posts WHERE blog_id = $1 AND id = $2"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

/// 글을 지운다. 지웠으면 `true`, 없었으면 `false`.
pub async fn delete(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM posts WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// 글의 제목, 본문, 카테고리를 바꾸고 `version`을 올린다. 글이 없으면 `None`.
/// 카테고리가 이 블로그에 없으면 오류다([`is_unknown_category`]).
pub async fn update(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
    title: &str,
    body: &Value,
    category_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"UPDATE posts
           SET title = $3, body = $4, category_id = $5, version = version + 1, updated_at = $6
           WHERE blog_id = $1 AND id = $2
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at"#,
        blog.as_uuid(),
        id,
        title,
        body,
        category_id,
        now,
    )
    .fetch_optional(db)
    .await
}

/// 이 카테고리를 가리키던 글의 카테고리를 비운다(카테고리를 지울 때).
///
/// 글의 내용이 바뀌었으므로 `version`을 올린다. 주인이 글을 고친 것은 아니므로 고친 때는 그대로 둔다.
pub async fn clear_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE posts SET category_id = NULL, version = version + 1
         WHERE blog_id = $1 AND category_id = $2",
        blog.as_uuid(),
        category_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 글의 카테고리가 이 블로그에 없어서(다른 블로그의 것이거나 지웠거나) 저장하지 못했는가.
pub fn is_unknown_category(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .is_some_and(|c| c == "posts_category")
}
