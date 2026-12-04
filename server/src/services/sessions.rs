//! 로그인 세션.
//!
//! 세션 토큰은 무작위 256비트이고, 쿠키에는 16진수 64자로 넣는다. DB에는 토큰의 SHA-256만 둔다.

use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{
    clock::Clock,
    error::ApiError,
    models::Owner,
    repositories::{self, BlogId},
    services::password,
};

/// 이 블로그의 주인 비밀번호로 로그인한다. 맞으면 새 세션 토큰을, 틀리면 `unauthorized`를 돌려준다.
pub async fn log_in(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    password: &str,
) -> Result<String, ApiError> {
    let owner = repositories::owners::of_blog(pool, blog)
        .await?
        .ok_or_else(ApiError::unauthorized)?;
    if !password::matches(password, &owner.password_hash).await? {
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
    repositories::sessions::insert(pool, blog, owner_id, &token_hash(&token), clock.now()).await?;
    Ok(token)
}

/// 세션 토큰(쿠키 값)으로 요청의 주인을 찾는다. 없거나 끝난 세션이면 `None`이다.
pub async fn owner(pool: &PgPool, token: &str) -> Result<Option<Owner>, ApiError> {
    Ok(repositories::sessions::owner_by_token(pool, &token_hash(token)).await?)
}

/// 이 요청을 보낸 기기를 로그아웃한다.
pub async fn log_out(pool: &PgPool, owner: &Owner) -> Result<(), ApiError> {
    repositories::sessions::delete(pool, owner.blog, owner.session_id).await?;
    Ok(())
}

/// 쿠키 값(토큰)의 해시. DB에서 세션을 찾는 열쇠다.
pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
