//! HTTP 계층. axum은 여기에서만 쓴다. 핸들러는 요청을 읽고 `services`를 부르고 응답을 만든다.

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

/// 핸들러가 `State<AppState>`로 받는 서버 상태.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    /// "요청의 블로그". 핸들러는 [`blog::RequestBlog`]로 읽는다.
    pub(crate) blog: BlogId,
    /// 서버 주소가 https이면 쿠키에 Secure를 붙인다.
    pub secure_cookies: bool,
    /// IP마다 로그인 실패 기록(서버 메모리).
    pub login_attempts: Arc<LoginAttempts>,
    /// 그림 보관(`storage` 경계)
    pub storage: Storage,
    /// 링크 미리보기를 가져오는 HTTP 클라이언트
    pub link_previews: Arc<crate::services::link_previews::LinkPreviewer>,
}

/// 서버의 모든 라우트.
///
/// - `/api`: 관리 화면이 부르는 API(JSON)
/// - `/admin`: 빌드한 관리 화면(SPA). 모르는 하위 경로는 `index.html`
/// - 그 밖: 독자가 읽는 공개 페이지(HTML). 모르는 주소는 404 페이지
pub fn router(state: AppState, admin_dir: &Path) -> Router {
    // 로그인한 주인만 부르는 API. 새 API는 여기에 더한다.
    // route_layer가 모든 라우트 앞에서 "요청의 주인"을 판정한다.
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

    // 로그인하지 않아도 부르는 API는 로그인 하나뿐이다.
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

/// 관리 화면 SPA. 파일이 있으면 그 파일을, 없으면 `index.html`을 200으로 낸다.
/// 화면 경로는 관리 화면의 라우터(TanStack Router)가 맡는다.
fn admin(dir: &Path) -> ServeDir<ServeFile> {
    ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html")))
}
