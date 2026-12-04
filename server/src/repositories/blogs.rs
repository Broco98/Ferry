//! 블로그.

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;

pub struct BlogProfile {
    pub name: String,
    pub description: String,
}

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
    name: &str,
    description: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE blogs SET name = $2, description = $3 WHERE id = $1",
        blog.as_uuid(),
        name,
        description,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 블로그를 만든다.
pub async fn insert(
    db: impl PgExecutor<'_>,
    name: &str,
    description: &str,
    now: DateTime<Utc>,
) -> sqlx::Result<BlogId> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO blogs (id, name, description, created_at) VALUES ($1, $2, $3, $4)",
        id,
        name,
        description,
        now,
    )
    .execute(db)
    .await?;
    Ok(BlogId(id))
}
