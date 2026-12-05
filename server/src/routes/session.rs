use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    error::ApiError,
    models::Owner,
    routes::{AppState, blog::RequestBlog, json::Json},
    services,
};

pub const SESSION_COOKIE: &str = "ferry_session";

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

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Me {
    pub blog_name: String,
    pub blog_description: String,
}

pub async fn me(State(state): State<AppState>, owner: Owner) -> Result<Json<Me>, ApiError> {
    let profile = services::blogs::profile(&state.pool, owner.blog).await?;
    Ok(Json(Me {
        blog_name: profile.name,
        blog_description: profile.description,
    }))
}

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

pub async fn log_in(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    RequestBlog(blog): RequestBlog,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<Me>), ApiError> {
    let token = services::sessions::log_in(
        &state.pool,
        state.clock.as_ref(),
        &state.login_attempts,
        peer.ip(),
        blog,
        &req.password,
    )
    .await?;
    let profile = services::blogs::profile(&state.pool, blog).await?;
    Ok((
        jar.add(session_cookie(token, state.secure_cookies)),
        Json(Me {
            blog_name: profile.name,
            blog_description: profile.description,
        }),
    ))
}
