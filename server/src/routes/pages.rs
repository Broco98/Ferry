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

enum PageError {
    NotFound,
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
        ApiError::internal(format!("템플릿: {e}")).into()
    }
}

async fn respond(state: &AppState, blog: BlogId, page: Result<String, PageError>) -> Response {
    match page {
        Ok(html) => Html(html).into_response(),
        Err(PageError::NotFound) => not_found_page(state, blog).await,
        Err(PageError::Internal) => server_error_page(),
    }
}

#[derive(Deserialize)]
struct ListQuery {
    page: Option<String>,
}

fn page_number(query: Result<Query<ListQuery>, QueryRejection>) -> Option<u32> {
    match query.ok()?.0.page {
        None => Some(1),
        Some(raw) => positive_number(&raw).and_then(|n| u32::try_from(n).ok()),
    }
}

fn page_href(base: &str, page: u32) -> String {
    if page == 1 {
        base.to_owned()
    } else {
        format!("{base}?page={page}")
    }
}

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
            safe_body_html: &post.safe_body_html,
            categories: category_nav(&services::reading::categories(&state.pool, blog).await?),
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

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

fn positive_number(raw: &str) -> Option<i64> {
    let canonical =
        !raw.is_empty() && !raw.starts_with('0') && raw.bytes().all(|b| b.is_ascii_digit());
    canonical.then(|| raw.parse().ok()).flatten()
}

pub async fn not_found(State(state): State<AppState>, RequestBlog(blog): RequestBlog) -> Response {
    not_found_page(&state, blog).await
}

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
