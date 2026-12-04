//! 공개 페이지 템플릿(askama). 템플릿 파일은 `server/templates/`에 있다.
//!
//! - `layout.html`: 모든 공개 페이지의 틀. 페이지 템플릿은 이것을 넓히고, 필드 `blog_name`을 가진다.
//! - 글자는 askama가 이스케이프한다. 본문 HTML(`body_html`)만 `content::html`이 이미 이스케이프한 것을 그대로 넣는다.
//!
//! HTTP 응답으로 바꾸는 일은 `routes::pages`가 한다.

use askama::Template;
use chrono::{Datelike, NaiveDate};

/// 공개 페이지의 CSS. `frontend/src/public.css`를 Tailwind로 빌드한 것이다(`scripts/public-css.sh`).
/// 서버에 넣어 두어 관리 화면 빌드 없이도 공개 페이지가 모양을 갖춘다.
pub const PUBLIC_CSS: &str = include_str!("../static/public.css");

/// CSS 내용의 해시(FNV-1a). CSS가 바뀌면 주소가 바뀌므로 브라우저가 오래 들고 있어도 된다.
const PUBLIC_CSS_HASH: u64 = {
    let bytes = PUBLIC_CSS.as_bytes();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
};

/// 템플릿이 거는 CSS 주소: `/assets/public.css?v=<해시>`.
pub fn stylesheet_href() -> String {
    format!("/assets/public.css?v={PUBLIC_CSS_HASH:016x}")
}

/// 홈: `GET /`. 블로그 이름과 블로그 소개, 공개 글 목록.
#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    pub blog_name: &'a str,
    pub blog_description: &'a str,
    /// `post_list.html` 조각이 쓴다.
    pub posts: Vec<PostListItem>,
    pub newer_page: Option<String>,
    pub older_page: Option<String>,
}

/// 공개 글 목록(`post_list.html`)의 한 줄. 카테고리 글 목록(#29)도 같은 것을 쓴다.
pub struct PostListItem {
    pub number: i64,
    pub title: String,
    /// `YYYY-MM-DD`
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub category_name: String,
}

/// 공개 글 하나: `GET /posts/{글 번호}`.
#[derive(Template)]
#[template(path = "post.html")]
pub struct PostPage<'a> {
    pub blog_name: &'a str,
    pub title: &'a str,
    /// `YYYY-MM-DD`
    pub published_on: NaiveDate,
    pub published_on_text: String,
    pub category_name: &'a str,
    pub body_html: &'a str,
}

/// 없는 페이지. 초안, 비공개 글, 지운 글, 없는 번호, 모르는 주소가 모두 이것이다.
#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundPage<'a> {
    pub blog_name: &'a str,
}

/// 독자에게 보이는 날짜: `2026년 12월 4일`.
pub fn korean_date(date: NaiveDate) -> String {
    format!("{}년 {}월 {}일", date.year(), date.month(), date.day())
}

/// 독자에게 보이는 글 제목. 제목 없이 발행한 글은 "제목 없음"이다.
pub fn post_title(title: &str) -> &str {
    if title.trim().is_empty() {
        "제목 없음"
    } else {
        title
    }
}
