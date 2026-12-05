use std::net::IpAddr;

use chrono::TimeDelta;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{
    clock::Clock,
    error::ApiError,
    models::Owner,
    repositories::{self, BlogId},
    services::{login_attempts::LoginAttempts, password},
};

pub const LIFETIME: TimeDelta = TimeDelta::days(30);
const EXTEND_AT_MOST_EVERY: TimeDelta = TimeDelta::days(1);

pub async fn log_in(
    pool: &PgPool,
    clock: &dyn Clock,
    attempts: &LoginAttempts,
    ip: IpAddr,
    blog: BlogId,
    password: &str,
) -> Result<String, ApiError> {
    let attempt = attempts.begin(ip, clock.now())?;
    let owner = repositories::owners::of_blog(pool, blog)
        .await?
        .ok_or_else(ApiError::unauthorized)?;
    if !password::matches(password, &owner.password_hash).await? {
        attempt.failed(clock.now());
        return Err(ApiError::new(
            crate::error::ErrorCode::Unauthorized,
            "비밀번호가 맞지 않는다",
        ));
    }
    start(pool, clock, blog, owner.id).await
}

pub async fn start(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    owner_id: uuid::Uuid,
) -> Result<String, ApiError> {
    let token = hex::encode(rand::random::<[u8; 32]>());
    let now = clock.now();
    repositories::sessions::insert(
        pool,
        blog,
        owner_id,
        &token_hash(&token),
        now,
        now + LIFETIME,
    )
    .await?;
    Ok(token)
}

pub struct OwnerSession {
    pub owner: Owner,
    pub extended: bool,
}

pub async fn owner(
    pool: &PgPool,
    clock: &dyn Clock,
    token: &str,
) -> Result<Option<OwnerSession>, ApiError> {
    let now = clock.now();
    let Some(found) = repositories::sessions::owner_by_token(pool, &token_hash(token), now).await?
    else {
        return Ok(None);
    };
    let expires_at = now + LIFETIME;
    let extended = expires_at - found.expires_at >= EXTEND_AT_MOST_EVERY;
    if extended {
        let owner = &found.owner;
        repositories::sessions::extend(pool, owner.blog, owner.session_id, expires_at).await?;
    }
    Ok(Some(OwnerSession {
        owner: found.owner,
        extended,
    }))
}

pub async fn log_out(pool: &PgPool, owner: &Owner) -> Result<(), ApiError> {
    repositories::sessions::delete(pool, owner.blog, owner.session_id).await?;
    Ok(())
}

pub async fn log_out_everywhere(pool: &PgPool, owner: &Owner) -> Result<(), ApiError> {
    repositories::sessions::delete_all(pool, owner.blog).await?;
    Ok(())
}

pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
