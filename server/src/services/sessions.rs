//! 로그인 세션.
//!
//! 세션 토큰은 무작위 256비트이고, 쿠키에는 16진수 64자로 넣는다. DB에는 토큰의 SHA-256만 둔다.
//! 세션은 [`LIFETIME`] 뒤 끝난다.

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

/// 세션이 유지되는 기간.
pub const LIFETIME: TimeDelta = TimeDelta::days(30);
/// 로그인된 요청이 와도 세션을 이보다 자주 미루지 않는다.
const EXTEND_EVERY: TimeDelta = TimeDelta::days(1);

/// 이 블로그의 주인 비밀번호로 로그인한다. 맞으면 새 세션 토큰을, 틀리면 `unauthorized`를 돌려준다.
/// 이 IP가 비밀번호를 너무 많이 틀렸으면 맞는 비밀번호여도 `too_many_attempts`다([`LoginAttempts`]).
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

/// 주인의 세션을 새로 만들고 토큰을 돌려준다.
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

/// 세션 토큰으로 찾은 요청의 주인.
pub struct OwnerSession {
    pub owner: Owner,
    /// 이번에 세션이 끝나는 때를 미뤘는가. 그러면 세션 쿠키도 다시 내보낸다.
    pub extended: bool,
}

/// 세션 토큰(쿠키 값)으로 요청의 주인을 찾는다. 없거나 끝난 세션이면 `None`이다.
///
/// 찾으면 세션이 끝나는 때를 지금부터 [`LIFETIME`] 뒤로 미룬다. 쓰기를 줄이려고
/// 마지막으로 미룬 지 [`EXTEND_EVERY`]가 지났을 때만 미룬다.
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
    let extended = expires_at - found.expires_at >= EXTEND_EVERY;
    if extended {
        let owner = &found.owner;
        repositories::sessions::extend(pool, owner.blog, owner.session_id, expires_at).await?;
    }
    Ok(Some(OwnerSession {
        owner: found.owner,
        extended,
    }))
}

/// 이 요청을 보낸 기기를 로그아웃한다.
pub async fn log_out(pool: &PgPool, owner: &Owner) -> Result<(), ApiError> {
    repositories::sessions::delete(pool, owner.blog, owner.session_id).await?;
    Ok(())
}

/// 주인의 블로그에 로그인한 모든 기기를 로그아웃한다.
pub async fn log_out_everywhere(pool: &PgPool, owner: &Owner) -> Result<(), ApiError> {
    repositories::sessions::delete_all(pool, owner.blog).await?;
    Ok(())
}

/// 쿠키 값(토큰)의 해시. DB에서 세션을 찾는 열쇠다.
pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
