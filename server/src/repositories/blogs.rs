use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::BlogProfile;

pub async fn first(db: impl PgExecutor<'_>) -> sqlx::Result<Option<BlogId>> {
    let id = sqlx::query_scalar!("SELECT id FROM blogs ORDER BY created_at, id LIMIT 1")
        .fetch_optional(db)
        .await?;
    Ok(id.map(BlogId))
}

pub async fn profile(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<BlogProfile> {
    sqlx::query_as!(
        BlogProfile,
        "SELECT name, description, tagline, threads_url, github_url FROM blogs WHERE id = $1",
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
        "UPDATE blogs
         SET name = $2, description = $3, tagline = $4, threads_url = $5, github_url = $6
         WHERE id = $1",
        blog.as_uuid(),
        profile.name,
        profile.description,
        profile.tagline,
        profile.threads_url,
        profile.github_url,
    )
    .execute(db)
    .await?;
    Ok(())
}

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

pub async fn insert(
    db: impl PgExecutor<'_>,
    profile: &BlogProfile,
    now: DateTime<Utc>,
) -> sqlx::Result<BlogId> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO blogs (id, name, description, tagline, threads_url, github_url, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        profile.name,
        profile.description,
        profile.tagline,
        profile.threads_url,
        profile.github_url,
        now,
    )
    .execute(db)
    .await?;
    Ok(BlogId(id))
}
