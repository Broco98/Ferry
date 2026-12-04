//! "요청의 주인" 추출기. 이 요청이 어느 주인의 것인지는 여기 한 곳에서만 판정한다
//! (쿠키 → 세션 → 주인과 블로그 ID). 나중에 가입과 패스키를 붙일 때 이곳만 바꾼다.
//!
//! - 로그인(`POST /api/session`)을 뺀 모든 `/api`는 `routes::router`에서 이 추출기를 먼저 거친다.
//!   로그인하지 않았으면 핸들러에 닿기 전에 401 `unauthorized`다.
//! - 핸들러는 `owner: Owner` 인자로 받아 `owner.blog`를 저장소에 넘긴다. 같은 요청에서 두 번 찾지 않도록
//!   찾은 주인을 요청 확장에 넣어 둔다.

use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::cookie::CookieJar;

use crate::{
    error::ApiError,
    models::Owner,
    routes::{AppState, session::SESSION_COOKIE},
    services,
};

impl FromRequestParts<AppState> for Owner {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        if let Some(owner) = parts.extensions.get::<Owner>() {
            return Ok(owner.clone());
        }
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(SESSION_COOKIE)
            .ok_or_else(ApiError::unauthorized)?
            .value();
        let owner = services::sessions::owner(&state.pool, token)
            .await?
            .ok_or_else(ApiError::unauthorized)?;
        parts.extensions.insert(owner.clone());
        Ok(owner)
    }
}
