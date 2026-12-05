//! 공개 페이지(독자가 읽는 곳). HTML을 askama 템플릿(`crate::templates`)으로 만든다. 자바스크립트 없이 읽힌다.
//!
//! - 독자는 로그인하지 않는다. 블로그는 "요청의 블로그"([`RequestBlog`])다.
//! - 없는 것은 모두 같은 404 페이지다([`not_found`]). 로그인한 주인이 열어도 같다.

use askama::Template;
use axum::{
    Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;

use crate::{
    error::{ApiError, ErrorCode},
    repositories::{BlogId, posts::PublishedSummaryRow},
    routes::{AppState, blog::RequestBlog},
    services::{self, reading::ReaderCategory},
    templates::{
        self, CategoryNavItem, CategoryPage, HomePage, NotFoundPage, PostListItem, PostPage,
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/posts/{number}", get(post))
        .route("/categories/{number}", get(category))
        .route("/assets/public.css", get(stylesheet))
}

/// `GET /assets/public.css?v=<해시>`: 공개 페이지의 CSS.
/// 페이지는 CSS 내용의 해시를 붙인 주소로 걸므로([`templates::stylesheet_href`]) 브라우저가 오래 들고 있어도 된다.
async fn stylesheet() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        templates::PUBLIC_CSS,
    )
        .into_response()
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
    /// 서버 안 오류다. 다른 서버 안 오류처럼 [`ApiError::internal`]이 원인을 로그에 남긴다.
    fn from(e: askama::Error) -> Self {
        ApiError::internal(format!("템플릿: {e}")).into()
    }
}

/// 페이지를 만들고, 만들지 못하면 404나 500 페이지로 답한다.
async fn respond(state: &AppState, blog: BlogId, page: Result<String, PageError>) -> Response {
    match page {
        Ok(html) => Html(html).into_response(),
        Err(PageError::NotFound) => not_found_page(state, blog).await,
        Err(PageError::Internal) => server_error_page(),
    }
}

/// 공개 글 목록의 쿼리 `?page=`(1부터). 없으면 1이다.
#[derive(Deserialize)]
struct ListQuery {
    page: Option<String>,
}

/// 목록의 페이지 번호. 없거나 읽지 못하면 `None`(404 페이지)이다.
fn page_number(query: Result<Query<ListQuery>, QueryRejection>) -> Option<u32> {
    match query.ok()?.0.page {
        None => Some(1),
        Some(raw) => positive_number(&raw).and_then(|n| u32::try_from(n).ok()),
    }
}

/// 목록 페이지 `page`의 주소. 첫 페이지는 `?page=` 없이 `base`다.
fn page_href(base: &str, page: u32) -> String {
    if page == 1 {
        base.to_owned()
    } else {
        format!("{base}?page={page}")
    }
}

/// `GET /?page=`: 홈. 블로그 이름과 블로그 소개, 공개 글 목록(발행일 최신순, 한 페이지 20개).
/// 글이 없는 둘째 페이지부터는 404 페이지다.
async fn home(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let page = async {
        let number = page_number(query).ok_or(PageError::NotFound)?;
        let list = services::reading::home(&state.pool, blog, number).await?;
        if list.posts.is_empty() && number > 1 {
            return Err(PageError::NotFound);
        }
        let profile = services::blogs::profile(&state.pool, blog).await?;
        Ok(HomePage {
            blog_name: &profile.name,
            blog_description: &profile.description,
            posts: list.posts.into_iter().map(list_item).collect(),
            newer_page: (number > 1).then(|| page_href("/", number - 1)),
            older_page: list.has_older.then(|| page_href("/", number + 1)),
            categories: category_nav(&services::reading::categories(&state.pool, blog).await?),
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

fn list_item(row: PublishedSummaryRow) -> PostListItem {
    PostListItem {
        number: row.number,
        title: templates::post_title(&row.title).to_owned(),
        published_on: row.published_on,
        published_on_text: templates::korean_date(row.published_on),
        category_name: row.category_name,
        category_number: row.category_number,
    }
}

/// 독자의 카테고리 목록(사이드바).
fn category_nav(categories: &[ReaderCategory]) -> Vec<CategoryNavItem> {
    categories
        .iter()
        .map(|c| CategoryNavItem {
            number: c.number,
            name: c.name.clone(),
            post_count: c.post_count,
            children: category_nav(&c.children),
        })
        .collect()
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
            .and_then(|Path(raw)| positive_number(&raw))
            .ok_or(PageError::NotFound)?;
        let post = services::reading::post(&state.pool, blog, number)
            .await?
            .ok_or(PageError::NotFound)?;
        let profile = services::blogs::profile(&state.pool, blog).await?;
        Ok(PostPage {
            blog_name: &profile.name,
            title: templates::post_title(&post.title),
            published_on: post.published_on,
            published_on_text: templates::korean_date(post.published_on),
            category_name: &post.category_name,
            category_number: post.category_number,
            body_html: &post.body_html,
            categories: category_nav(&services::reading::categories(&state.pool, blog).await?),
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

/// `GET /categories/{카테고리 번호}?page=`: 카테고리 글 목록. 그 카테고리와 하위 카테고리의 공개 글
/// (발행본의 카테고리 기준, 발행일 최신순, 한 페이지 20개). 목록에 글이 없으면 404 페이지다.
async fn category(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    number: Result<Path<String>, PathRejection>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let page = async {
        let number = number
            .ok()
            .and_then(|Path(raw)| positive_number(&raw))
            .ok_or(PageError::NotFound)?;
        let page_no = page_number(query).ok_or(PageError::NotFound)?;
        let categories = services::reading::categories(&state.pool, blog).await?;
        let category =
            services::reading::find_category(&categories, number).ok_or(PageError::NotFound)?;
        let list =
            services::reading::category_posts(&state.pool, blog, category.id, page_no).await?;
        if list.posts.is_empty() {
            return Err(PageError::NotFound);
        }
        let profile = services::blogs::profile(&state.pool, blog).await?;
        let base = format!("/categories/{number}");
        Ok(CategoryPage {
            blog_name: &profile.name,
            category_name: &category.name,
            posts: list.posts.into_iter().map(list_item).collect(),
            newer_page: (page_no > 1).then(|| page_href(&base, page_no - 1)),
            older_page: list.has_older.then(|| page_href(&base, page_no + 1)),
            categories: category_nav(&categories),
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

/// 주소 안의 번호(글 번호, 페이지 번호, 카테고리 번호): 0으로 시작하지 않는 숫자만 받는다.
/// 그래서 `/posts/01`, `/posts/+1`, `?page=0`은 없는 주소다.
fn positive_number(raw: &str) -> Option<i64> {
    let canonical =
        !raw.is_empty() && !raw.starts_with('0') && raw.bytes().all(|b| b.is_ascii_digit());
    canonical.then(|| raw.parse().ok()).flatten()
}

/// 모르는 주소. 라우터 전체의 fallback이다.
pub async fn not_found(State(state): State<AppState>, RequestBlog(blog): RequestBlog) -> Response {
    not_found_page(&state, blog).await
}

/// 404 페이지. 없는 것은 모두 이 한 페이지다.
async fn not_found_page(state: &AppState, blog: BlogId) -> Response {
    let page = async {
        let profile = services::blogs::profile(&state.pool, blog).await?;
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
