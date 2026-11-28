//! 글 링크 → 페이지 ID.

use url::Url;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LinkError {
    #[error("Notion 글 링크에서 글 ID를 찾지 못했다: {0}")]
    NoId(String),
}

/// 글 링크(또는 페이지 ID)를 하이픈 있는 소문자 페이지 ID로 바꾼다.
pub fn page_id(link: &str) -> Result<String, LinkError> {
    let input = link.trim();
    let url = Url::parse(input).map_err(|_| LinkError::NoId(input.to_owned()))?;
    let last = url
        .path_segments()
        .and_then(|mut s| s.next_back())
        .unwrap_or_default();
    trailing_id(last).ok_or_else(|| LinkError::NoId(input.to_owned()))
}

/// 끝의 32자 hex를 하이픈 있는 소문자 UUID로.
fn trailing_id(segment: &str) -> Option<String> {
    let tail = segment.get(segment.len().checked_sub(32)?..)?;
    tail.chars()
        .all(|c| c.is_ascii_hexdigit())
        .then(|| hyphenate(&tail.to_ascii_lowercase()))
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
