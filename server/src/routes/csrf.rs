//! CSRF 막기: 상태를 바꾸는 `/api` 요청은 `X-Ferry: 1` 헤더가 있어야 받는다.
//!
//! 다른 출처의 페이지는 CORS를 열지 않은 서버에 커스텀 헤더를 붙여 보낼 수 없다(preflight에서 막힌다).
//! 그래서 이 헤더가 있으면 관리 화면이 보낸 요청이다. CORS 레이어는 붙이지 않는다.

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::{
    error::{ApiError, ErrorCode},
    routes::error::error_response,
};

pub const HEADER: &str = "x-ferry";

pub async fn require_ferry_header(req: Request, next: Next) -> Response {
    let reads = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let has_header = req.headers().get(HEADER).is_some_and(|v| v == "1");
    if reads || has_header {
        return next.run(req).await;
    }
    error_response(
        StatusCode::FORBIDDEN,
        ApiError::new(
            ErrorCode::Unauthorized,
            "상태를 바꾸는 요청에는 X-Ferry: 1 헤더가 있어야 한다",
        ),
    )
}
