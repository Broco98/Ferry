//! 주인.

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;

pub struct OwnerRow {
    pub id: Uuid,
    /// Argon2id PHC 문자열
    pub password_hash: String,
}

pub async fn insert(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    password_hash: &str,
    now: DateTime<Utc>,
) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO owners (id, blog_id, password_hash, created_at) VALUES ($1, $2, $3, $4)",
        id,
        blog.as_uuid(),
        password_hash,
        now,
    )
    .execute(db)
    .await?;
    Ok(id)
}

/// 블로그 주인의 비밀번호 해시를 바꾼다.
pub async fn set_password_hash(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE owners SET password_hash = $2 WHERE blog_id = $1",
        blog.as_uuid(),
        password_hash,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 블로그의 주인.
pub async fn of_blog(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<Option<OwnerRow>> {
    sqlx::query_as!(
        OwnerRow,
        "SELECT id, password_hash FROM owners WHERE blog_id = $1",
        blog.as_uuid(),
    )
    .fetch_optional(db)
    .await
}
