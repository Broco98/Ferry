//! 로그인(`POST /api/session`).

use axum::{extract::State, http::StatusCode};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    error::ApiError,
    models::Owner,
    repositories,
    routes::{AppState, blog::RequestBlog, json::Json},
    services,
};

/// 세션 쿠키 이름.
pub const SESSION_COOKIE: &str = "ferry_session";

/// 세션 쿠키. 세션과 같이 [`services::sessions::LIFETIME`] 동안 남는다(Max-Age).
pub fn session_cookie(token: String, secure: bool) -> Cookie<'static> {
    let lifetime = time::Duration::seconds(services::sessions::LIFETIME.num_seconds());
    Cookie::build((SESSION_COOKIE, token))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(secure)
        .max_age(lifetime)
        .build()
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct LoginRequest {
    pub password: String,
}

/// 로그인한 주인이 보는 자기 블로그.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Me {
    pub blog_name: String,
    pub blog_description: String,
}

/// `GET /api/me`: 로그인했으면 자기 블로그의 이름과 소개를 준다.
pub async fn me(State(state): State<AppState>, owner: Owner) -> Result<Json<Me>, ApiError> {
    let profile = repositories::blogs::profile(&state.pool, owner.blog).await?;
    Ok(Json(Me {
        blog_name: profile.name,
        blog_description: profile.description,
    }))
}

/// `DELETE /api/session`: 이 기기를 로그아웃하고 쿠키를 지운다.
pub async fn log_out(
    State(state): State<AppState>,
    owner: Owner,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    services::sessions::log_out(&state.pool, &owner).await?;
    Ok((
        jar.remove(Cookie::build(SESSION_COOKIE).path("/")),
        StatusCode::NO_CONTENT,
    ))
}

/// `DELETE /api/sessions`: 이 블로그에 로그인한 모든 기기를 로그아웃하고, 이 기기의 쿠키를 지운다.
pub async fn log_out_everywhere(
    State(state): State<AppState>,
    owner: Owner,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    services::sessions::log_out_everywhere(&state.pool, &owner).await?;
    Ok((
        jar.remove(Cookie::build(SESSION_COOKIE).path("/")),
        StatusCode::NO_CONTENT,
    ))
}

/// `POST /api/session {password}`: 맞으면 세션 쿠키와 [`Me`]를 준다.
pub async fn log_in(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<Me>), ApiError> {
    let token =
        services::sessions::log_in(&state.pool, state.clock.as_ref(), blog, &req.password).await?;
    let profile = repositories::blogs::profile(&state.pool, blog).await?;
    Ok((
        jar.add(session_cookie(token, state.secure_cookies)),
        Json(Me {
            blog_name: profile.name,
            blog_description: profile.description,
        }),
    ))
}
