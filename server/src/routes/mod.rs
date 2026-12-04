//! HTTP 계층. axum은 여기에서만 쓴다. 핸들러는 요청을 읽고 `services`를 부르고 응답을 만든다.

pub mod blog;
pub mod error;
pub mod json;
pub mod owner;
pub mod session;

use std::sync::Arc;

use axum::{
    Router,
    middleware::from_extractor_with_state,
    routing::{delete, get, post},
};
use sqlx::PgPool;

use crate::{clock::Clock, models::Owner, repositories::BlogId};

/// 핸들러가 `State<AppState>`로 받는 서버 상태.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    /// "요청의 블로그". 핸들러는 [`blog::RequestBlog`]로 읽는다.
    pub(crate) blog: BlogId,
    /// 서버 주소가 https이면 쿠키에 Secure를 붙인다.
    pub secure_cookies: bool,
}

pub fn router(state: AppState) -> Router {
    // 로그인한 주인만 부르는 API. 새 API는 여기에 더한다.
    // route_layer가 모든 라우트 앞에서 "요청의 주인"을 판정한다.
    let owner_api = Router::new()
        .route("/me", get(session::me))
        .route("/session", delete(session::log_out))
        .route_layer(from_extractor_with_state::<Owner, _>(state.clone()));

    // 로그인하지 않아도 부르는 API는 로그인 하나뿐이다.
    let open_api = Router::new().route("/session", post(session::log_in));

    let api = open_api.merge(owner_api);

    Router::new().nest("/api", api).with_state(state)
}
