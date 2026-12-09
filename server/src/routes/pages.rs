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
    content::ir::HeadingLevel,
    error::{ApiError, ErrorCode},
    fonts,
    models::BlogProfile,
    repositories::{BlogId, posts::PublishedSummaryRow},
    routes::{AppState, blog::RequestBlog},
    services::{
        self,
        reading::{Order, PageRange, PostCard, PostCardPage, ReaderCategory},
    },
    templates::{
        self, AllPostsPage, CategoryLink, CategoryNavItem, CategoryPage, Crumb, DateText, Frame,
        HomePage, NotFoundPage, OtherPosts, PostCardView, PostLink, PostListView, PostPage,
        RecentPost, SubCategory, TocItem, WritingRecordView,
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/posts", get(all_posts))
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
    loaded: Option<String>,
    sort: Option<String>,
    view: Option<String>,
}

struct ListParams {
    page: u32,
    loaded: Option<u32>,
    order: Order,
    as_list: bool,
}

fn list_params(query: Result<Query<ListQuery>, QueryRejection>) -> Option<ListParams> {
    let query = query.ok()?.0;
    let page = match query.page {
        None => 1,
        Some(raw) => positive_number(&raw).and_then(|n| u32::try_from(n).ok())?,
    };
    let loaded = query
        .loaded
        .and_then(|raw| positive_number(&raw))
        .and_then(|n| u32::try_from(n).ok());
    Some(ListParams {
        page,
        loaded,
        order: if query.sort.as_deref() == Some("old") {
            Order::Oldest
        } else {
            Order::Newest
        },
        as_list: query.view.as_deref() == Some("list"),
    })
}

fn list_href(base: &str, page: u32, order: Order, as_list: bool) -> String {
    let mut pairs = Vec::new();
    if page > 1 {
        pairs.push(format!("page={page}"));
    }
    if order == Order::Oldest {
        pairs.push("sort=old".to_owned());
    }
    if as_list {
        pairs.push("view=list".to_owned());
    }
    if pairs.is_empty() {
        base.to_owned()
    } else {
        format!("{base}?{}", pairs.join("&"))
    }
}

fn card_view(card: PostCard, today: chrono::NaiveDate) -> PostCardView {
    PostCardView {
        number: card.number,
        title: templates::post_title(&card.title).to_owned(),
        excerpt: card.excerpt,
        category_name: card.category_name,
        published_on: card.published_on,
        published_on_text: templates::list_date(card.published_on, today),
        reading_minutes: card.reading_minutes,
        cover_image_url: card.cover.image_url,
        cover_color: card.cover.color,
    }
}

fn list_view(
    base: &str,
    params: &ListParams,
    range: &PageRange,
    page: PostCardPage,
    total: i64,
    today: chrono::NaiveDate,
) -> PostListView {
    PostListView {
        items: page
            .cards
            .into_iter()
            .map(|c| card_view(c, today))
            .collect(),
        as_list: params.as_list,
        oldest_first: params.order == Order::Oldest,
        total,
        loaded_pages: range.last,
        more_href: page
            .has_more
            .then(|| list_href(base, range.last + 1, params.order, params.as_list)),
        show_end: !page.has_more && range.last > 1,
        sort_href: list_href(base, 1, flipped(params.order), params.as_list),
        view_href: list_href(base, 1, params.order, !params.as_list),
    }
}

fn flipped(order: Order) -> Order {
    match order {
        Order::Newest => Order::Oldest,
        Order::Oldest => Order::Newest,
    }
}

enum Place<'a> {
    Home,
    AllPosts,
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
    frame_with_profile(state, blog, profile, categories, place).await
}

async fn frame_with_profile(
    state: &AppState,
    blog: BlogId,
    profile: BlogProfile,
    categories: &[ReaderCategory],
    place: Place<'_>,
) -> Result<Frame, PageError> {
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
        at_all_posts: matches!(place, Place::AllPosts),
        total_posts: services::reading::total_posts(categories),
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
        Place::Home | Place::AllPosts | Place::NotFound => (None, None),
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
        Place::AllPosts => vec![here("전체 글")],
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

async fn home(State(state): State<AppState>, RequestBlog(blog): RequestBlog) -> Response {
    let page = async {
        let mut profile = services::blogs::profile(&state.pool, blog).await?;
        let blog_description = std::mem::take(&mut profile.description);
        let categories = services::reading::categories(&state.pool, blog).await?;
        let today = state.clock.today();
        let cards = services::reading::home_cards(&state.pool, blog, &categories).await?;
        let (info, record) =
            services::blog_info::with_writing_record(&state.pool, blog, today).await?;
        let list = PostListView {
            items: cards.into_iter().map(|c| card_view(c, today)).collect(),
            as_list: false,
            oldest_first: false,
            total: services::reading::total_posts(&categories),
            loaded_pages: 1,
            more_href: None,
            show_end: false,
            sort_href: String::new(),
            view_href: String::new(),
        };
        Ok(HomePage {
            frame: frame_with_profile(&state, blog, profile, &categories, Place::Home).await?,
            blog_description: &blog_description,
            blog_info: templates::blog_info_items(&info, today),
            writing_record: WritingRecordView::new(&record, today),
            list,
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

async fn all_posts(
    State(state): State<AppState>,
    RequestBlog(blog): RequestBlog,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let page = async {
        let params = list_params(query).ok_or(PageError::NotFound)?;
        let range = PageRange::new(params.page, params.loaded);
        let categories = services::reading::categories(&state.pool, blog).await?;
        let found =
            services::reading::all_posts(&state.pool, blog, &categories, params.order, &range)
                .await?;
        if found.cards.is_empty() && params.page > 1 {
            return Err(PageError::NotFound);
        }
        let total = services::reading::total_posts(&categories);
        let list = list_view("/posts", &params, &range, found, total, state.clock.today());
        Ok(AllPostsPage {
            frame: frame(&state, blog, &categories, Place::AllPosts).await?,
            list,
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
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
        let post = services::reading::post(&state.pool, blog, number, &templates::FRAME_IDS)
            .await?
            .ok_or(PageError::NotFound)?;
        let title = templates::post_title(&post.title);
        let categories = services::reading::categories(&state.pool, blog).await?;
        let category = services::reading::find_category(&categories, post.category_number)
            .ok_or(PageError::Internal)?;
        let category_path: Vec<CategoryLink> =
            services::reading::category_path(&categories, post.category_number)
                .into_iter()
                .map(category_link)
                .collect();
        let end = services::reading::post_end(&state.pool, blog, &post, category).await?;
        let today = state.clock.today();
        let place = Place::Post {
            category_number: post.category_number,
            title,
        };
        Ok(PostPage {
            frame: frame(&state, blog, &categories, place).await?,
            title,
            published_on: post.published_on,
            published_on_text: templates::korean_date(post.published_on),
            reading_minutes: post.reading_minutes,
            republished: (post.last_published_on > post.published_on).then(|| DateText {
                date: post.last_published_on,
                text: templates::list_date(post.last_published_on, today),
            }),
            safe_body_html: &post.body.html,
            sections: post
                .body
                .sections
                .iter()
                .map(|section| TocItem {
                    id: section.id.clone(),
                    title: section.title.clone(),
                    indented: section.level == HeadingLevel::Two,
                })
                .collect(),
            link_to_copy: format!(
                "{}/posts/{number}",
                state.public_url.as_str().trim_end_matches('/')
            ),
            other_posts: other_posts(category, &category_path, end.other_posts, today),
            previous: end.previous.map(|row| post_link(row, today)),
            next: end.next.map(|row| post_link(row, today)),
            category_path,
        }
        .render()?)
    }
    .await;
    respond(&state, blog, page).await
}

fn category_link(category: &ReaderCategory) -> CategoryLink {
    CategoryLink {
        number: category.number,
        name: category.name.clone(),
    }
}

fn post_link(row: PublishedSummaryRow, today: chrono::NaiveDate) -> PostLink {
    PostLink {
        number: row.number,
        title: templates::post_title(&row.title).to_owned(),
        published_on: row.published_on,
        published_on_text: templates::list_date(row.published_on, today),
    }
}

fn other_posts(
    category: &ReaderCategory,
    category_path: &[CategoryLink],
    rows: Vec<PublishedSummaryRow>,
    today: chrono::NaiveDate,
) -> Option<OtherPosts> {
    if rows.is_empty() {
        return None;
    }
    let shown = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let parents = category_path
        .split_last()
        .map(|(_, parents)| parents)
        .unwrap_or_default();
    Some(OtherPosts {
        parents: parents.to_vec(),
        category: category_link(category),
        posts: rows.into_iter().map(|row| post_link(row, today)).collect(),
        all_count: (category.post_count - 1 > shown).then_some(category.post_count),
    })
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
        let params = list_params(query).ok_or(PageError::NotFound)?;
        let range = PageRange::new(params.page, params.loaded);
        let categories = services::reading::categories(&state.pool, blog).await?;
        let category =
            services::reading::find_category(&categories, number).ok_or(PageError::NotFound)?;
        let found = services::reading::category_posts(
            &state.pool,
            blog,
            &categories,
            category.id,
            params.order,
            &range,
        )
        .await?;
        if found.cards.is_empty() {
            return Err(PageError::NotFound);
        }
        let base = format!("/categories/{number}");
        let list = list_view(
            &base,
            &params,
            &range,
            found,
            category.post_count,
            state.clock.today(),
        );
        Ok(CategoryPage {
            frame: frame(&state, blog, &categories, Place::Category { number }).await?,
            category_name: &category.name,
            sub_categories: category
                .children
                .iter()
                .map(|c| SubCategory {
                    number: c.number,
                    name: c.name.clone(),
                    post_count: c.post_count,
                })
                .collect(),
            list,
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
