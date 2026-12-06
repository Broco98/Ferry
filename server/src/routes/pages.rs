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
    fonts,
    repositories::{BlogId, posts::PublishedSummaryRow},
    routes::{AppState, blog::RequestBlog},
    services::{self, reading::ReaderCategory},
    templates::{
        self, CategoryNavItem, CategoryPage, Crumb, Frame, HomePage, NotFoundPage, PostListItem,
        PostPage, RecentPost,
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/posts/{number}", get(post))
        .route("/categories/{number}", get(category))
        .route("/assets/public.css", get(stylesheet))
        .route("/assets/public.js", get(script))
        .route("/fonts/{*path}", get(font))
}

const CACHE_FOR_A_YEAR: &str = "public, max-age=31536000, immutable";

fn cached_for_a_year(content_type: &'static str, body: impl IntoResponse) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, CACHE_FOR_A_YEAR),
        ],
        body,
    )
        .into_response()
}

async fn stylesheet() -> Response {
    cached_for_a_year("text/css; charset=utf-8", templates::PUBLIC_CSS)
}

async fn script() -> Response {
    cached_for_a_year("text/javascript; charset=utf-8", templates::PUBLIC_JS)
}

async fn font(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    match path.ok().and_then(|Path(path)| fonts::find(&path)) {
        Some(file) => cached_for_a_year(file.content_type, file.bytes),
        None => not_found_page(&state, blog).await,
    }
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

enum Place<'a> {
    Home,
    Category {
        number: i64,
    },
    Post {
        category_number: i64,
        title: &'a str,
    },
    NotFound,
}

async fn frame(
    state: &AppState,
    blog: BlogId,
    categories: &[ReaderCategory],
    place: Place<'_>,
) -> Result<Frame, PageError> {
    let profile = services::blogs::profile(&state.pool, blog).await?;
    let today = state.clock.today();
    let recent_posts = services::reading::recent_posts(&state.pool, blog)
        .await?
        .into_iter()
        .map(|row| RecentPost {
            number: row.number,
            title: templates::post_title(&row.title).to_owned(),
            published_on: row.published_on,
            published_on_text: templates::list_date(row.published_on, today),
        })
        .collect();
    Ok(Frame {
        blog_name: profile.name,
        tagline: profile.tagline,
        threads_url: profile.threads_url,
        github_url: profile.github_url,
        at_home: matches!(place, Place::Home),
        categories: category_nav(categories, &place),
        recent_posts,
        crumbs: crumbs(categories, &place),
    })
}

fn category_nav(categories: &[ReaderCategory], place: &Place<'_>) -> Vec<CategoryNavItem> {
    let (current, holding_current_post) = match *place {
        Place::Category { number } => (Some(number), None),
        Place::Post {
            category_number, ..
        } => (None, Some(category_number)),
        Place::Home | Place::NotFound => (None, None),
    };
    let open: Vec<i64> = current
        .or(holding_current_post)
        .map(|number| {
            services::reading::category_path(categories, number)
                .iter()
                .map(|c| c.number)
                .collect()
        })
        .unwrap_or_default();
    category_nav_items(categories, current, holding_current_post, &open)
}

fn category_nav_items(
    categories: &[ReaderCategory],
    current: Option<i64>,
    holding_current_post: Option<i64>,
    open: &[i64],
) -> Vec<CategoryNavItem> {
    categories
        .iter()
        .map(|c| CategoryNavItem {
            number: c.number,
            name: c.name.clone(),
            post_count: c.post_count,
            current: current == Some(c.number),
            holds_current_post: holding_current_post == Some(c.number),
            open: open.contains(&c.number),
            children: category_nav_items(&c.children, current, holding_current_post, open),
        })
        .collect()
}

fn crumbs(categories: &[ReaderCategory], place: &Place<'_>) -> Vec<Crumb> {
    let category_link = |c: &&ReaderCategory| Crumb {
        name: c.name.clone(),
        href: Some(format!("/categories/{}", c.number)),
    };
    let here = |name: &str| Crumb {
        name: name.to_owned(),
        href: None,
    };
    match *place {
        Place::Home => Vec::new(),
        Place::Category { number } => {
            let path = services::reading::category_path(categories, number);
            let Some((current, parents)) = path.split_last() else {
                return Vec::new();
            };
            parents
                .iter()
                .map(category_link)
                .chain([here(&current.name)])
                .collect()
        }
        Place::Post {
            category_number,
            title,
        } => services::reading::category_path(categories, category_number)
            .iter()
            .map(category_link)
            .chain([here(title)])
            .collect(),
        Place::NotFound => vec![here("없는 페이지")],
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
        let categories = services::reading::categories(&state.pool, blog).await?;
        Ok(HomePage {
            frame: frame(&state, blog, &categories, Place::Home).await?,
            blog_description: &profile.description,
            posts: list.posts.into_iter().map(list_item).collect(),
            newer_page: (number > 1).then(|| page_href("/", number - 1)),
            older_page: list.has_older.then(|| page_href("/", number + 1)),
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
        let title = templates::post_title(&post.title);
        let categories = services::reading::categories(&state.pool, blog).await?;
        let place = Place::Post {
            category_number: post.category_number,
            title,
        };
        Ok(PostPage {
            frame: frame(&state, blog, &categories, place).await?,
            title,
            published_on: post.published_on,
            published_on_text: templates::korean_date(post.published_on),
            category_name: &post.category_name,
            category_number: post.category_number,
            safe_body_html: &post.safe_body_html,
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
        let base = format!("/categories/{number}");
        Ok(CategoryPage {
            frame: frame(&state, blog, &categories, Place::Category { number }).await?,
            category_name: &category.name,
            posts: list.posts.into_iter().map(list_item).collect(),
            newer_page: (page_no > 1).then(|| page_href(&base, page_no - 1)),
            older_page: list.has_older.then(|| page_href(&base, page_no + 1)),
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
        let categories = services::reading::categories(&state.pool, blog).await?;
        Ok::<_, PageError>(
            NotFoundPage {
                frame: frame(state, blog, &categories, Place::NotFound).await?,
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
