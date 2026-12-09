pub mod blog;
pub mod cards;
pub mod categories;
pub mod csrf;
pub mod error;
pub mod images;
pub mod json;
pub mod link_previews;
pub mod owner;
pub mod pages;
pub mod path;
pub mod posts;
pub mod query;
pub mod session;

use std::{path::Path, sync::Arc};

use axum::{
    Router, middleware,
    routing::{delete, get, post},
};
use sqlx::PgPool;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{
    clock::Clock, error::ApiError, repositories::BlogId, services::login_attempts::LoginAttempts,
    storage::Storage,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    pub(crate) blog: BlogId,
    pub secure_cookies: bool,
    pub public_url: url::Url,
    pub login_attempts: Arc<LoginAttempts>,
    pub storage: Storage,
    pub link_previews: Arc<crate::services::link_previews::LinkPreviewer>,
}

pub fn router(state: AppState, admin_dir: &Path) -> Router {
    let owner_api = Router::new()
        .route("/me", get(session::me))
        .route("/session", delete(session::log_out))
        .route("/sessions", delete(session::log_out_everywhere))
        .merge(posts::router())
        .merge(images::router())
        .merge(categories::router())
        .merge(cards::router())
        .merge(link_previews::router())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            owner::require_owner,
        ));

    let open_api = Router::new().route("/session", post(session::log_in));

    let api = open_api
        .merge(owner_api)
        .fallback(async || ApiError::not_found())
        .layer(middleware::from_fn(csrf::require_ferry_header));

    Router::new()
        .nest("/api", api)
        .nest_service("/admin", admin(admin_dir))
        .merge(images::media_router())
        .merge(pages::router())
        .fallback(pages::not_found)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn admin(dir: &Path) -> ServeDir<ServeFile> {
    ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html")))
}
