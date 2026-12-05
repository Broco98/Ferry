//! 로그인 세션. 토큰은 두지 않고 토큰의 해시만 둔다.

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::Owner;

/// 세션 쿠키가 가리키는 주인과, 그 세션이 끝나는 때.
pub struct SessionOwner {
    pub owner: Owner,
    pub expires_at: DateTime<Utc>,
}

/// 토큰 해시로, `now`에 끝나지 않은 세션의 주인과 블로그를 찾는다. "요청의 주인" 판정에서만 부른다.
/// 이것이 블로그를 정하는 판정이라, 블로그 ID를 받지 않는다.
pub async fn owner_by_token(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
    now: DateTime<Utc>,
) -> sqlx::Result<Option<SessionOwner>> {
    let row = sqlx::query!(
        "SELECT id, blog_id, expires_at FROM sessions WHERE token_hash = $1 AND expires_at > $2",
        token_hash,
        now,
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| SessionOwner {
        owner: Owner {
            blog: BlogId(r.blog_id),
            session_id: r.id,
        },
        expires_at: r.expires_at,
    }))
}

/// 세션이 끝나는 시각을 바꾼다.
pub async fn extend(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    session_id: Uuid,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE sessions SET expires_at = $3 WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        session_id,
        expires_at,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 세션 하나를 지운다.
pub async fn delete(db: impl PgExecutor<'_>, blog: BlogId, session_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM sessions WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        session_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 블로그의 세션을 모두 지운다.
pub async fn delete_all(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE blog_id = $1", blog.as_uuid())
        .execute(db)
        .await?;
    Ok(())
}

pub async fn insert(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    owner_id: Uuid,
    token_hash: &[u8],
    now: DateTime<Utc>,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO sessions (id, blog_id, owner_id, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        blog.as_uuid(),
        owner_id,
        token_hash,
        now,
        expires_at,
    )
    .execute(db)
    .await?;
    Ok(id)
}
