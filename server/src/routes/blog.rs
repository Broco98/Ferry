//! "요청의 블로그" 추출기. 로그인과 공개 페이지가 어느 블로그를 볼지 여기 한 곳에서 정한다.
//!
//! 지금은 서버가 뜰 때 정한 블로그 하나다. 나중에 클라우드에서는 요청의 도메인으로 정한다.

use std::convert::Infallible;

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{repositories::BlogId, routes::AppState};

pub struct RequestBlog(pub BlogId);

impl FromRequestParts<AppState> for RequestBlog {
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        Ok(RequestBlog(state.blog))
    }
}
