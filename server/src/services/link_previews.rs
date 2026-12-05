mod address;

use std::time::Duration;

use scraper::{Html, Selector};
use url::Url;

use std::sync::Arc;

use self::address::{Addresses, PublicOnly};
use crate::{config::LinkPreviewConfig, error::ApiError};

const TOTAL_FETCH_TIMEOUT: Duration = Duration::from_secs(5);

const HTML_HEAD_READ_LIMIT: usize = 1024 * 1024;

const MAX_REDIRECTS: usize = 3;

const META_CHARSET_PRESCAN_BYTES: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkPreview {
    pub url: String,
    pub title: Option<String>,
    pub image_url: Option<String>,
    pub site_name: Option<String>,
}

pub struct LinkPreviewer {
    client: reqwest::Client,
    addresses: Addresses,
}

impl LinkPreviewer {
    pub fn new(config: &LinkPreviewConfig) -> anyhow::Result<Self> {
        let addresses = Addresses::new(config.allowed_private_literal_addrs.clone());
        let rules = addresses.clone();
        let redirect = reqwest::redirect::Policy::custom(move |attempt| {
            let nth_redirect = attempt.previous().len();
            if nth_redirect > MAX_REDIRECTS {
                attempt.error("리다이렉트가 너무 많다")
            } else if !rules.may_request_before_dns(attempt.url()) {
                attempt.error("요청하지 않는 주소로 옮겨 간다")
            } else {
                attempt.follow()
            }
        });
        let client = reqwest::Client::builder()
            .timeout(TOTAL_FETCH_TIMEOUT)
            .redirect(redirect)
            .user_agent(concat!("ferry/", env!("CARGO_PKG_VERSION")))
            .no_proxy()
            .dns_resolver(Arc::new(PublicOnly))
            .build()?;
        Ok(Self { client, addresses })
    }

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

    async fn page(&self, url: Url) -> Option<(Url, String)> {
        if !self.addresses.may_request_before_dns(&url) {
            return None;
        }
        let mut response = self.client.get(url).send().await.ok()?;
        if !response.status().is_success() || !is_html(&response) {
            return None;
        }
        let url_after_redirects = response.url().clone();
        let charset = header_charset(&response);
        let mut html = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            let room = HTML_HEAD_READ_LIMIT - html.len();
            html.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if html.len() == HTML_HEAD_READ_LIMIT {
                break;
            }
        }
        Some((url_after_redirects, decode(&html, charset.as_deref())))
    }
}

fn header_charset(response: &reqwest::Response) -> Option<String> {
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)?
        .to_str()
        .ok()?;
    charset_after(&content_type.to_ascii_lowercase())
}

fn decode(html: &[u8], header_charset: Option<&str>) -> String {
    let charset = header_charset.map(str::to_owned).or_else(|| {
        let head = String::from_utf8_lossy(&html[..html.len().min(META_CHARSET_PRESCAN_BYTES)])
            .to_ascii_lowercase();
        charset_after(&head)
    });
    let encoding = charset
        .and_then(|label| encoding_rs::Encoding::for_label(label.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    encoding.decode(html).0.into_owned()
}

fn charset_after(lowercase_text: &str) -> Option<String> {
    let rest = &lowercase_text[lowercase_text.find("charset=")? + "charset=".len()..];
    let name: String = rest
        .trim_start_matches(['"', '\''])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
        .collect();
    (!name.is_empty()).then_some(name)
}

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

#[derive(Debug, Default)]
struct Found {
    title: Option<String>,
    image_url: Option<String>,
    site_name: Option<String>,
}

fn read_page(html: &str, page_url: &Url) -> Found {
    let doc = Html::parse_document(html);
    Found {
        title: meta(&doc, "og:title").or_else(|| title(&doc)),
        image_url: meta(&doc, "og:image")
            .and_then(|image| page_url.join(&image).ok())
            .filter(is_web)
            .map(String::from),
        site_name: meta(&doc, "og:site_name"),
    }
}

fn is_web(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

fn title(doc: &Html) -> Option<String> {
    let selector = Selector::parse("title").ok()?;
    let el = doc.select(&selector).next()?;
    let text = el.text().collect::<String>();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

fn meta(doc: &Html, property: &str) -> Option<String> {
    let selector = Selector::parse(&format!(r#"meta[property="{property}"]"#)).ok()?;
    doc.select(&selector)
        .filter_map(|el| el.value().attr("content"))
        .map(str::trim)
        .find(|content| !content.is_empty())
        .map(str::to_owned)
}
