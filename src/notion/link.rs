//! 글 링크 → 페이지 ID.
//!
//! 받는 것: 페이지 ID만(32자 hex 또는 하이픈 있는 UUID), 그리고 Notion 링크
//! (`www.notion.so`, `notion.so`, `app.notion.com`, `www.notion.com`, `notion.com`, `*.notion.site`,
//! 데스크톱 앱의 `notion://`). 링크의 페이지 ID는 `p=` query에 있거나, 경로 마지막 조각 끝에 있다.

use url::Url;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LinkError {
    #[error("Notion 링크가 아니다: {0}. Notion에서 글의 링크를 복사해 달라.")]
    NotNotion(String),
    #[error("글 DB 링크다: {0}. 글 DB에서 글 하나를 열어 그 링크를 달라.")]
    DatabaseLink(String),
    #[error("링크에서 글 ID를 찾지 못했다: {0}. Notion에서 글의 링크를 다시 복사해 달라.")]
    NoId(String),
}

/// 글 링크(또는 페이지 ID)를 하이픈 있는 소문자 페이지 ID로 바꾼다.
pub fn page_id(link: &str) -> Result<String, LinkError> {
    let input = link
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if let Some(id) = whole_id(input) {
        return Ok(id);
    }

    let url = Url::parse(input).map_err(|_| LinkError::NotNotion(input.to_owned()))?;
    if !is_notion(&url) {
        return Err(LinkError::NotNotion(input.to_owned()));
    }

    // 글 DB에서 '옆에서 보기'로 연 글: …/<글 DB>?v=<보기>&p=<글>
    let query = |key: &str| {
        url.query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned())
    };
    if let Some(p) = query("p") {
        return whole_id(&p).ok_or_else(|| LinkError::NoId(input.to_owned()));
    }
    if query("v").is_some() {
        return Err(LinkError::DatabaseLink(input.to_owned()));
    }

    let last = url
        .path_segments()
        .and_then(|segments| segments.filter(|s| !s.is_empty()).next_back())
        .unwrap_or_default();
    trailing_id(last).ok_or_else(|| LinkError::NoId(input.to_owned()))
}

fn is_notion(url: &Url) -> bool {
    if !matches!(url.scheme(), "https" | "http" | "notion") {
        return false;
    }
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    matches!(
        host.as_str(),
        "www.notion.so" | "notion.so" | "app.notion.com" | "www.notion.com" | "notion.com"
    ) || host.ends_with(".notion.site")
}

/// 입력 전체가 페이지 ID(32자 hex 또는 `8-4-4-4-12`)일 때.
fn whole_id(s: &str) -> Option<String> {
    let hex: String = if s.len() == 36 && hyphens_at_uuid_positions(s) {
        s.chars().filter(|&c| c != '-').collect()
    } else {
        s.to_owned()
    };
    (hex.len() == 32 && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hyphenate(&hex.to_ascii_lowercase()))
}

fn hyphens_at_uuid_positions(s: &str) -> bool {
    s.char_indices()
        .all(|(i, c)| matches!(i, 8 | 13 | 18 | 23) == (c == '-'))
}

/// 경로 조각 끝의 페이지 ID. `제목-<32hex>`, `<32hex>`, `<UUID>` 꼴을 받는다.
fn trailing_id(segment: &str) -> Option<String> {
    if let Some(tail) = segment.get(segment.len().saturating_sub(36)..)
        && let Some(id) = whole_id(tail)
    {
        return Some(id);
    }
    whole_id(segment.get(segment.len().checked_sub(32)?..)?)
}

fn hyphenate(hex32: &str) -> String {
    format!(
        "{}-{}-{}-{}-{}",
        &hex32[0..8],
        &hex32[8..12],
        &hex32[12..16],
        &hex32[16..20],
        &hex32[20..32]
    )
}
