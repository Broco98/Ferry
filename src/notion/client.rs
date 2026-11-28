//! Notion API 클라이언트. 기본 주소와 토큰을 밖에서 받는다.

use reqwest::{Method, RequestBuilder};
use serde::{Deserialize, de::DeserializeOwned};
use url::Url;

/// 실제 Notion API 기본 주소.
pub const API_BASE: &str = "https://api.notion.com/";

/// 고정한 API 버전. 이 버전에는 `archived`가 없고 `in_trash`만 있다.
pub const NOTION_VERSION: &str = "2026-03-11";

#[derive(Debug, thiserror::Error)]
pub enum NotionError {
    #[error("Notion이 연동 토큰을 받지 않았다(401)")]
    Unauthorized,
    #[error("Notion에서 찾지 못했다(404). 없거나, Ferry 연동에 연결되지 않았다")]
    NotFound,
    #[error("Notion이 {status} {code}을(를) 돌려줬다: {message}")]
    Api {
        status: u16,
        code: String,
        message: String,
    },
    #[error("Notion이 응답하지 않았다(시간 초과)")]
    Timeout,
    #[error("Notion에 닿지 못했다: {0}")]
    Network(String),
    #[error("Notion 응답을 읽지 못했다: {0}")]
    Decode(String),
}

impl From<reqwest::Error> for NotionError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            Self::Timeout
        } else if e.is_decode() {
            Self::Decode(e.to_string())
        } else {
            Self::Network(e.to_string())
        }
    }
}

/// 에러 응답 본문. 판단은 `code`로 한다(`message` 문구는 예고 없이 바뀐다).
#[derive(Deserialize, Default)]
struct ErrorBody {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
}

pub struct Notion {
    http: reqwest::Client,
    base: Url,
    token: String,
}

impl Notion {
    /// `base`는 `/`로 끝나야 한다(예: [`API_BASE`]).
    pub fn new(http: reqwest::Client, base: Url, token: impl Into<String>) -> Self {
        Self {
            http,
            base,
            token: token.into(),
        }
    }

    /// 인증 헤더와 버전 헤더를 붙인 요청. `path`는 `v1/...`처럼 앞에 `/`가 없다.
    pub(super) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = self.base.join(path).expect("Notion API 경로");
        self.http
            .request(method, url)
            .bearer_auth(&self.token)
            .header("Notion-Version", NOTION_VERSION)
    }

    /// 요청을 한 번 보내고 성공 본문을 읽는다. 다시 보내지 않는다.
    pub(super) async fn send<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, NotionError> {
        let response = request.send().await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response.json().await?);
        }
        let body: ErrorBody = response.json().await.unwrap_or_default();
        Err(match status.as_u16() {
            401 => NotionError::Unauthorized,
            404 => NotionError::NotFound,
            status => NotionError::Api {
                status,
                code: body.code,
                message: body.message,
            },
        })
    }
}
