//! 티스토리 클라이언트. 주소와 세션 쿠키를 밖에서 받는다.

use std::time::Duration;

use reqwest::{
    Method, RequestBuilder,
    header::{ACCEPT, CONTENT_TYPE, COOKIE, LOCATION, REFERER},
};
use serde::de::DeserializeOwned;
use url::Url;

use super::SESSION_COOKIE;

/// 티스토리 주소. 블로그 하나에 속한 요청은 블로그마다 주소가 다르다.
#[derive(Debug, Clone)]
pub struct Hosts {
    /// 블로그 하나에 속하지 않는 요청(내 블로그 목록)의 기본 주소. `/`로 끝난다.
    pub www: Url,
    /// 블로그 기본 주소의 틀. `{blog}` 자리에 블로그 이름이 들어간다. `/`로 끝난다.
    pub blog: String,
}

impl Hosts {
    /// 실제 티스토리 주소.
    pub fn tistory() -> Self {
        Self {
            www: Url::parse("https://www.tistory.com/").expect("티스토리 주소"),
            blog: "https://{blog}.tistory.com/".into(),
        }
    }

    fn blog(&self, name: &str) -> Result<Url, TistoryError> {
        if !is_blog_name(name) {
            return Err(TistoryError::BadBlogName(name.to_owned()));
        }
        Url::parse(&self.blog.replace("{blog}", name))
            .map_err(|_| TistoryError::BadBlogName(name.to_owned()))
    }
}

/// 블로그 이름은 주소(`{이름}.tistory.com`)에 그대로 들어가므로 영문·숫자·`-`만 받는다.
pub(super) fn is_blog_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// 티스토리에 쓰는 HTTP 클라이언트. 요청 하나를 `timeout`까지 기다린다.
///
/// 리다이렉트를 따라가지 않는다. 세션이 끊기면 티스토리가 로그인 화면으로 302를 보내는데,
/// 그것을 세션 끊김으로 읽어야 하기 때문이다. 자동으로 다시 보내지도 않는다.
pub fn http_client(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(5))
        .user_agent(concat!("ferry/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("HTTP 클라이언트")
}

#[derive(Debug, thiserror::Error)]
pub enum TistoryError {
    /// 로그인 화면으로 가는 302, 401, 또는 200인데 본문이 로그인 화면 HTML
    #[error("티스토리 세션이 끊겼다")]
    SessionExpired,
    /// 한도, 세션, 추가 인증 가운데 무엇 때문인지 알 수 없다. 끊김으로 보지 않는다
    #[error(
        "티스토리가 403을 돌려줬다. 원인은 알 수 없다(올리기 한도, 세션, 추가 인증 가운데 하나일 수 있다)"
    )]
    Forbidden,
    #[error("티스토리가 {status}을(를) 돌려줬다")]
    Api { status: u16 },
    #[error("티스토리가 응답하지 않았다(시간 초과)")]
    Timeout,
    #[error("티스토리에 닿지 못했다: {0}")]
    Network(String),
    #[error("티스토리 응답을 읽지 못했다: {0}")]
    Decode(String),
    #[error("블로그 이름 `{0}`은(는) 티스토리 주소로 쓸 수 없다")]
    BadBlogName(String),
    /// 글을 만들었다는 응답에 그 블로그의 글 주소가 없다
    #[error("티스토리가 돌려준 글 주소가 이 블로그의 주소가 아니다({0})")]
    BadEntryUrl(String),
}

impl From<reqwest::Error> for TistoryError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            Self::Timeout
        } else {
            Self::Network(e.to_string())
        }
    }
}

pub struct Tistory {
    http: reqwest::Client,
    hosts: Hosts,
    session: String,
}

impl Tistory {
    /// `http`는 [`http_client`]로 만든 것이어야 한다. `session`은 `TSSESSION` 쿠키 값이다.
    pub fn new(http: reqwest::Client, hosts: Hosts, session: impl Into<String>) -> Self {
        Self {
            http,
            hosts,
            session: session.into(),
        }
    }

    /// `www.tistory.com`에 보내는 요청. `path`는 앞에 `/`가 없다.
    pub(super) fn www(&self, method: Method, path: &str) -> RequestBuilder {
        let base = &self.hosts.www;
        self.with_session(method, base.join(path).expect("티스토리 경로"), base)
    }

    /// 블로그 기본 주소(`https://{blog}.tistory.com/`).
    pub(super) fn blog_base(&self, blog: &str) -> Result<Url, TistoryError> {
        self.hosts.blog(blog)
    }

    /// 블로그 하나(`{blog}.tistory.com`)에 보내는 요청. `path`는 앞에 `/`가 없다.
    pub(super) fn blog(
        &self,
        method: Method,
        blog: &str,
        path: &str,
    ) -> Result<RequestBuilder, TistoryError> {
        let base = self.hosts.blog(blog)?;
        let url = base.join(path).expect("티스토리 경로");
        Ok(self.with_session(method, url, &base))
    }

    /// 세션 쿠키와, 에디터가 보내는 것과 같은 `Accept`·`Referer`(그 호스트의 관리 화면)를 붙인다.
    fn with_session(&self, method: Method, url: Url, base: &Url) -> RequestBuilder {
        let referer = base.join("manage").expect("관리 화면 주소");
        self.http
            .request(method, url)
            .header(COOKIE, format!("{SESSION_COOKIE}={}", self.session))
            .header(ACCEPT, "application/json, text/plain, */*")
            .header(REFERER, referer.as_str())
    }

    /// 요청을 한 번 보내고 성공 본문(JSON)을 읽는다. 다시 보내지 않는다.
    pub(super) async fn send<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, TistoryError> {
        let response = request.send().await?;
        let status = response.status();
        if status.is_redirection() {
            let to_login = response
                .headers()
                .get(LOCATION)
                .and_then(|l| l.to_str().ok())
                .is_some_and(is_login_page);
            return Err(if to_login {
                TistoryError::SessionExpired
            } else {
                TistoryError::Api {
                    status: status.as_u16(),
                }
            });
        }
        match status.as_u16() {
            401 => return Err(TistoryError::SessionExpired),
            403 => return Err(TistoryError::Forbidden),
            _ if !status.is_success() => {
                return Err(TistoryError::Api {
                    status: status.as_u16(),
                });
            }
            _ => {}
        }
        let is_html = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|t| t.to_str().ok())
            .is_some_and(|t| t.contains("text/html"));
        if is_html {
            // JSON을 물었는데 HTML이 오면 로그인 화면이다.
            return Err(TistoryError::SessionExpired);
        }
        let body = response.bytes().await?;
        serde_json::from_slice(&body).map_err(|e| TistoryError::Decode(e.to_string()))
    }
}

/// 티스토리·카카오 로그인 화면(또는 로그인 도중 거치는 주소)인가.
pub(super) fn is_login_page(url: &str) -> bool {
    url.contains("/auth/login") || url.contains("/auth/kakao") || url.contains("accounts.kakao.com")
}
