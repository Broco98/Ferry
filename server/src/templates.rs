use askama::Template;
use chrono::{Datelike, NaiveDate};

pub const PUBLIC_CSS: &str = include_str!("../static/public.css");

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

const PUBLIC_CSS_HASH: u64 = {
    let bytes = PUBLIC_CSS.as_bytes();
    let mut hash = FNV1A_OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
};

pub fn stylesheet_href() -> String {
    format!("/assets/public.css?v={PUBLIC_CSS_HASH:016x}")
}

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    pub blog_name: &'a str,
    pub blog_description: &'a str,
    pub posts: Vec<PostListItem>,
    pub newer_page: Option<String>,
    pub older_page: Option<String>,
    pub categories: Vec<CategoryNavItem>,
}

pub struct PostListItem {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub category_name: String,
    pub category_number: i64,
}

#[derive(Template)]
#[template(path = "post.html")]
pub struct PostPage<'a> {
    pub blog_name: &'a str,
    pub title: &'a str,
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub category_name: &'a str,
    pub category_number: i64,
    pub safe_body_html: &'a str,
    pub categories: Vec<CategoryNavItem>,
}

#[derive(Template)]
#[template(path = "category.html")]
pub struct CategoryPage<'a> {
    pub blog_name: &'a str,
    pub category_name: &'a str,
    pub posts: Vec<PostListItem>,
    pub newer_page: Option<String>,
    pub older_page: Option<String>,
    pub categories: Vec<CategoryNavItem>,
}

pub struct CategoryNavItem {
    pub number: i64,
    pub name: String,
    pub post_count: i64,
    pub children: Vec<CategoryNavItem>,
}

#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundPage<'a> {
    pub blog_name: &'a str,
}

pub fn korean_date(date: NaiveDate) -> String {
    format!("{}년 {}월 {}일", date.year(), date.month(), date.day())
}

pub fn post_title(title: &str) -> &str {
    if title.trim().is_empty() {
        "제목 없음"
    } else {
        title
    }
}
