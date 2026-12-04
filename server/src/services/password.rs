//! 주인 비밀번호. DB에는 Argon2id 해시(PHC 문자열)로만 둔다.
//!
//! 해시와 검증은 CPU를 오래 쓰므로 `spawn_blocking`에서 돌린다.

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::error::ApiError;

/// 비밀번호를 Argon2id로 해시한다. 솔트는 매번 새로 만든다.
pub async fn hash(password: &str) -> Result<String, ApiError> {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
            .map_err(ApiError::internal)
    })
    .await
    .map_err(ApiError::internal)?
}

/// 비밀번호가 해시와 맞는지 본다. 해시를 읽을 수 없으면 맞지 않는 것으로 본다.
pub async fn matches(password: &str, phc: &str) -> Result<bool, ApiError> {
    let password = password.to_owned();
    let phc = phc.to_owned();
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&phc) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .map_err(ApiError::internal)
}
