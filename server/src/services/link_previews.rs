//! 링크 미리보기: 주소가 가리키는 페이지의 Open Graph 태그와 `<title>`에서 제목, 대표 그림 주소, 사이트 이름을 읽는다.
//!
//! 가져오지 못하면 주소만 돌려준다(오류로 답하지 않는다).
//!
//! 막는 것: http와 https만, 시간 5초, HTML 1MB, 리다이렉트 3번까지. 공개되지 않은 IP(루프백, 사설망 등)로는
//! 요청하지 않는다([`address`]).

mod address;

use std::time::Duration;

use scraper::{Html, Selector};
use url::Url;

use std::sync::Arc;

use self::address::{Addresses, PublicOnly};
use crate::{config::LinkPreviewConfig, error::ApiError};

/// 페이지 하나를 가져오는 데 쓰는 시간(연결, 리다이렉트, 본문 읽기를 모두 더해서).
const TIMEOUT: Duration = Duration::from_secs(5);

/// 페이지에서 읽는 HTML의 한도. 그 뒤는 읽지 않는다(Open Graph 태그는 `<head>`에 있다).
const HTML_LIMIT: usize = 1024 * 1024;

/// 따라가는 리다이렉트 수의 한도.
const MAX_REDIRECTS: usize = 3;

/// 가져온 링크 미리보기. 가져오지 못한 것은 `None`이다.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkPreview {
    pub url: String,
    pub title: Option<String>,
    pub image_url: Option<String>,
    pub site_name: Option<String>,
}

/// 링크 미리보기를 가져오는 HTTP 클라이언트.
pub struct LinkPreviewer {
    client: reqwest::Client,
    addresses: Addresses,
}

impl LinkPreviewer {
    pub fn new(config: &LinkPreviewConfig) -> anyhow::Result<Self> {
        let addresses = Addresses::new(config.allowed_private.clone());
        let rules = addresses.clone();
        let redirect = reqwest::redirect::Policy::custom(move |attempt| {
            // previous()에는 처음 주소도 들어 있다.
            if attempt.previous().len() > MAX_REDIRECTS {
                attempt.error("리다이렉트가 너무 많다")
            } else if !rules.may_request(attempt.url()) {
                attempt.error("요청하지 않는 주소로 옮겨 간다")
            } else {
                attempt.follow()
            }
        });
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(redirect)
            .user_agent(concat!("ferry/", env!("CARGO_PKG_VERSION")))
            // 프록시를 거치면 연결할 IP를 이 서버가 고르지 못해 IP 검사가 쓸모없어진다.
            .no_proxy()
            .dns_resolver(Arc::new(PublicOnly))
            .build()?;
        Ok(Self { client, addresses })
    }

    /// 이 주소의 링크 미리보기. http·https 주소가 아니면 `validation`이고, 가져오지 못하면 주소만 준다.
    pub async fn fetch(&self, url: &str) -> Result<LinkPreview, ApiError> {
        let target = Url::parse(url)
            .ok()
            .filter(is_web)
            .ok_or_else(|| ApiError::validation("링크 미리보기는 http나 https 주소만 가져온다"))?;
        let mut preview = LinkPreview {
            url: url.to_owned(),
            ..LinkPreview::default()
        };
        if let Some((page_url, html)) = self.page(target).await {
            let found = read_page(&html, &page_url);
            preview.title = found.title;
            preview.image_url = found.image_url;
            preview.site_name = found.site_name;
        }
        Ok(preview)
    }

    /// 페이지의 HTML과 그 주소(리다이렉트를 따라갔으면 마지막 주소). 가져오지 못하면 없음.
    async fn page(&self, url: Url) -> Option<(Url, String)> {
        if !self.addresses.may_request(&url) {
            return None;
        }
        let mut response = self.client.get(url).send().await.ok()?;
        if !response.status().is_success() || !is_html(&response) {
            return None;
        }
        let page_url = response.url().clone();
        let charset = header_charset(&response);
        let mut html = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            let room = HTML_LIMIT - html.len();
            html.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if html.len() == HTML_LIMIT {
                break;
            }
        }
        Some((page_url, decode(&html, charset.as_deref())))
    }
}

/// Content-Type의 charset(`text/html; charset=EUC-KR`).
fn header_charset(response: &reqwest::Response) -> Option<String> {
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)?
        .to_str()
        .ok()?;
    charset_after(&content_type.to_ascii_lowercase())
}

/// HTML 바이트를 글자로. 문자 집합은 Content-Type, 없으면 앞 1024바이트의 `<meta … charset=…>`, 그것도 없으면 UTF-8.
/// 앞의 BOM이 있으면 그것이 먼저다. 읽지 못하는 바이트는 U+FFFD가 된다.
fn decode(html: &[u8], header_charset: Option<&str>) -> String {
    let charset = header_charset.map(str::to_owned).or_else(|| {
        let head = String::from_utf8_lossy(&html[..html.len().min(1024)]).to_ascii_lowercase();
        charset_after(&head)
    });
    let encoding = charset
        .and_then(|label| encoding_rs::Encoding::for_label(label.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    encoding.decode(html).0.into_owned()
}

/// 소문자 글자에서 `charset=` 뒤의 이름(따옴표는 뺀다).
fn charset_after(text: &str) -> Option<String> {
    let rest = &text[text.find("charset=")? + "charset=".len()..];
    let name: String = rest
        .trim_start_matches(['"', '\''])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
        .collect();
    (!name.is_empty()).then_some(name)
}

/// HTML 응답인가. Content-Type이 없으면 HTML로 보고 읽어 본다.
fn is_html(response: &reqwest::Response) -> bool {
    let Some(content_type) = response.headers().get(reqwest::header::CONTENT_TYPE) else {
        return true;
    };
    let essence = content_type
        .to_str()
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    matches!(essence.as_str(), "text/html" | "application/xhtml+xml")
}

/// 페이지에서 읽은 것.
#[derive(Debug, Default)]
struct Found {
    title: Option<String>,
    image_url: Option<String>,
    site_name: Option<String>,
}

/// HTML에서 Open Graph 태그를 읽는다. `scraper::Html`은 `Send`가 아니므로 `.await` 없이 여기서 끝낸다.
fn read_page(html: &str, page_url: &Url) -> Found {
    let doc = Html::parse_document(html);
    Found {
        title: meta(&doc, "og:title").or_else(|| title(&doc)),
        // 상대 주소는 페이지 주소에 붙인다. http·https가 아니면(data: 등) 버린다.
        image_url: meta(&doc, "og:image")
            .and_then(|image| page_url.join(&image).ok())
            .filter(is_web)
            .map(String::from),
        site_name: meta(&doc, "og:site_name"),
    }
}

/// http나 https 주소인가.
fn is_web(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

/// `<title>`의 글자. 줄바꿈과 겹친 공백은 한 칸으로 줄인다. 비었으면 없음.
fn title(doc: &Html) -> Option<String> {
    let selector = Selector::parse("title").ok()?;
    let el = doc.select(&selector).next()?;
    let text = el.text().collect::<String>();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

/// `<meta property="…" content="…">`의 content. 비었으면 없음.
fn meta(doc: &Html, property: &str) -> Option<String> {
    let selector = Selector::parse(&format!(r#"meta[property="{property}"]"#)).ok()?;
    doc.select(&selector)
        .filter_map(|el| el.value().attr("content"))
        .map(str::trim)
        .find(|content| !content.is_empty())
        .map(str::to_owned)
}
