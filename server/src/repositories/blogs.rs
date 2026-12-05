//! 블로그.

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::BlogProfile;

/// 처음 만든 블로그. "요청의 블로그"를 정할 때(서버가 뜰 때)만 부른다.
pub async fn first(db: impl PgExecutor<'_>) -> sqlx::Result<Option<BlogId>> {
    let id = sqlx::query_scalar!("SELECT id FROM blogs ORDER BY created_at, id LIMIT 1")
        .fetch_optional(db)
        .await?;
    Ok(id.map(BlogId))
}

pub async fn profile(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<BlogProfile> {
    sqlx::query_as!(
        BlogProfile,
        "SELECT name, description FROM blogs WHERE id = $1",
        blog.as_uuid(),
    )
    .fetch_one(db)
    .await
}

pub async fn set_profile(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    profile: &BlogProfile,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE blogs SET name = $2, description = $3 WHERE id = $1",
        blog.as_uuid(),
        profile.name,
        profile.description,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 블로그의 다음 글 번호를 받고, 다음 번호를 하나 올린다(글을 처음 발행할 때).
/// 블로그 행을 잠그므로, 같은 블로그에서 동시에 처음 발행해도 번호가 겹치지 않는다.
pub async fn take_post_number(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"UPDATE blogs SET next_post_number = next_post_number + 1
           WHERE id = $1
           RETURNING next_post_number - 1 AS "number!""#,
        blog.as_uuid(),
    )
    .fetch_one(db)
    .await
}

/// 블로그를 만든다.
pub async fn insert(
    db: impl PgExecutor<'_>,
    profile: &BlogProfile,
    now: DateTime<Utc>,
) -> sqlx::Result<BlogId> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO blogs (id, name, description, created_at) VALUES ($1, $2, $3, $4)",
        id,
        profile.name,
        profile.description,
        now,
    )
    .execute(db)
    .await?;
    Ok(BlogId(id))
}
