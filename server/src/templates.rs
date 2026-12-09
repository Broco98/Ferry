use askama::Template;
use chrono::{Datelike, NaiveDate};

pub const PUBLIC_CSS: &str = include_str!("../static/public.css");
pub const PUBLIC_JS: &str = include_str!("../../frontend/src/public.js");
pub const FONT_STYLESHEET: &str = "/fonts/pretendard-1.3.9/pretendardvariable-dynamic-subset.css";
pub const FERRY_REPOSITORY: &str = "https://github.com/Broco98/Ferry";

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

const fn content_hash(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let mut hash = FNV1A_OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
}

const PUBLIC_CSS_HASH: u64 = content_hash(PUBLIC_CSS);
const PUBLIC_JS_HASH: u64 = content_hash(PUBLIC_JS);

pub fn stylesheet_href() -> String {
    format!("/assets/public.css?v={PUBLIC_CSS_HASH:016x}")
}

pub fn script_href() -> String {
    format!("/assets/public.js?v={PUBLIC_JS_HASH:016x}")
}

pub struct Frame {
    pub blog_name: String,
    pub tagline: String,
    pub threads_url: String,
    pub github_url: String,
    pub at_home: bool,
    pub at_all_posts: bool,
    pub total_posts: i64,
    pub categories: Vec<CategoryNavItem>,
    pub recent_posts: Vec<RecentPost>,
    pub crumbs: Vec<Crumb>,
}

impl Frame {
    pub fn blog_initial(&self) -> String {
        self.blog_name.chars().take(1).collect()
    }

    pub fn has_links(&self) -> bool {
        !self.threads_url.is_empty() || !self.github_url.is_empty()
    }
}

pub struct CategoryNavItem {
    pub number: i64,
    pub name: String,
    pub post_count: i64,
    pub current: bool,
    pub holds_current_post: bool,
    pub open: bool,
    pub children: Vec<CategoryNavItem>,
}

pub struct RecentPost {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
}

pub struct Crumb {
    pub name: String,
    pub href: Option<String>,
}

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    pub frame: Frame,
    pub blog_description: &'a str,
    pub list: PostListView,
}

pub struct PostCardView {
    pub number: i64,
    pub title: String,
    pub excerpt: String,
    pub category_name: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub reading_minutes: u32,
    pub cover_image_url: Option<String>,
    pub cover_color: usize,
}

pub struct PostListView {
    pub items: Vec<PostCardView>,
    pub as_list: bool,
    pub oldest_first: bool,
    pub total: i64,
    pub loaded_pages: u32,
    pub more_href: Option<String>,
    pub show_end: bool,
    pub sort_href: String,
    pub view_href: String,
}

impl PostListView {
    pub fn view_name(&self) -> &'static str {
        if self.as_list { "list" } else { "card" }
    }

    pub fn sort_name(&self) -> &'static str {
        if self.oldest_first { "old" } else { "new" }
    }
}

pub struct SubCategory {
    pub number: i64,
    pub name: String,
    pub post_count: i64,
}

#[derive(Template)]
#[template(path = "all_posts.html")]
pub struct AllPostsPage {
    pub frame: Frame,
    pub list: PostListView,
}

#[derive(Template)]
#[template(path = "post.html")]
pub struct PostPage<'a> {
    pub frame: Frame,
    pub title: &'a str,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub category_name: &'a str,
    pub category_number: i64,
    pub safe_body_html: &'a str,
}

#[derive(Template)]
#[template(path = "category.html")]
pub struct CategoryPage<'a> {
    pub frame: Frame,
    pub category_name: &'a str,
    pub sub_categories: Vec<SubCategory>,
    pub list: PostListView,
}

#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundPage {
    pub frame: Frame,
}

pub fn korean_date(date: NaiveDate) -> String {
    format!("{}년 {}월 {}일", date.year(), date.month(), date.day())
}

pub fn list_date(date: NaiveDate, today: NaiveDate) -> String {
    if date.year() == today.year() {
        format!("{}월 {}일", date.month(), date.day())
    } else {
        korean_date(date)
    }
}

pub fn post_title(title: &str) -> &str {
    if title.trim().is_empty() {
        "제목 없음"
    } else {
        title
    }
}
