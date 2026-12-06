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
