//! 공개 페이지(독자가 읽는 곳). HTML을 askama 템플릿(`crate::templates`)으로 만든다. 자바스크립트 없이 읽힌다.
//!
//! - 독자는 로그인하지 않는다. 블로그는 "요청의 블로그"([`RequestBlog`])다.
//! - 없는 것은 모두 같은 404 페이지다([`not_found`]). 로그인한 주인이 열어도 같다.

use askama::Template;
use axum::{
    Router,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
};

use crate::{
    error::{ApiError, ErrorCode},
    repositories::BlogId,
    routes::{AppState, blog::RequestBlog},
    services,
    templates::{self, NotFoundPage, PostPage},
};

pub fn router() -> Router<AppState> {
    Router::new().route("/posts/{number}", get(post))
}

/// 공개 페이지를 만들지 못한 까닭.
enum PageError {
    /// 없는 페이지: 404 페이지를 보인다.
    NotFound,
    /// 서버 안 오류(로그에 남겼다).
    Internal,
}

impl From<ApiError> for PageError {
    fn from(e: ApiError) -> Self {
        match e.code {
            ErrorCode::NotFound => PageError::NotFound,
            _ => PageError::Internal,
        }
    }
}

impl From<askama::Error> for PageError {
    fn from(e: askama::Error) -> Self {
        ApiError::internal(format!("템플릿: {e}"));
        PageError::Internal
    }
}

/// 페이지를 만들고, 만들지 못하면 404나 500 페이지로 답한다.
async fn respond(
    state: &AppState,
    blog: BlogId,
    page: Result<String, PageError>,
) -> Response {
    match page {
        Ok(html) => Html(html).into_response(),
        Err(PageError::NotFound) => not_found_page(state, blog).await,
        Err(PageError::Internal) => server_error_page(),
    }
}

/// `GET /posts/{글 번호}`: 공개 글 하나의 발행본.
async fn post(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    number: Result<Path<String>, PathRejection>,
) -> Response {
    let page = async {
        let number = number
            .ok()
            .and_then(|Path(raw)| post_number(&raw))
            .ok_or(PageError::NotFound)?;
        let post = services::reading::post(&state.pool, blog, number)
            .await?
            .ok_or(PageError::NotFound)?;
        let profile = services::reading::blog(&state.pool, blog).await?;
        Ok(PostPage {
            blog_name: &profile.name,
            title: &post.title,
            published_on: post.published_on,
            published_on_text: templates::korean_date(post.published_on),
            category_name: &post.category_name,
            body_html: &post.body_html,
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

/// 글 주소의 글 번호: 0으로 시작하지 않는 숫자만 받는다(`/posts/01`, `/posts/+1`은 없는 주소다).
fn post_number(raw: &str) -> Option<i64> {
    let canonical = !raw.is_empty()
        && !raw.starts_with('0')
        && raw.bytes().all(|b| b.is_ascii_digit());
    canonical.then(|| raw.parse().ok()).flatten()
}

/// 모르는 주소. 라우터 전체의 fallback이다.
pub async fn not_found(State(state): State<AppState>, RequestBlog(blog): RequestBlog) -> Response {
    not_found_page(&state, blog).await
}

/// 404 페이지. 없는 것은 모두 이 한 페이지다.
async fn not_found_page(state: &AppState, blog: BlogId) -> Response {
    let page = async {
        let profile = services::reading::blog(&state.pool, blog).await?;
        Ok::<_, PageError>(
            NotFoundPage {
                blog_name: &profile.name,
            }
            .render()?,
        )
    }
    .await;
    match page {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(_) => server_error_page(),
    }
}

/// 500 페이지. DB에 닿지 못해도 보일 수 있게 템플릿 없이 만든다.
fn server_error_page() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Html(concat!(
            "<!doctype html><html lang=\"ko\"><meta charset=\"utf-8\">",
            "<title>오류</title><p>서버에서 오류가 났습니다. 잠시 뒤에 다시 열어 주세요.</p></html>"
        )),
    )
        .into_response()
}
