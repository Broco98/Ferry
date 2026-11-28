//! Threads Graph API 클라이언트. 기본 주소를 밖에서 받는다.
//! 토큰은 요청마다 파라미터로 붙인다(토큰 받기·바꾸기는 토큰이 바뀌는 요청이다).

use reqwest::{Method, RequestBuilder};
use serde::{Deserialize, de::DeserializeOwned};
use url::Url;

/// 실제 Threads Graph API 기본 주소.
pub const GRAPH_BASE: &str = "https://graph.threads.com/";

#[derive(Debug, thiserror::Error)]
pub enum ThreadsError {
    #[error("Threads가 {status} 에러(code {code})를 돌려줬다: {message}")]
    Api {
        status: u16,
        /// Graph API 에러 코드. 190은 토큰이 잘못됐거나 만료된 것이다.
        code: i64,
        message: String,
    },
    #[error("Threads가 응답하지 않았다(시간 초과)")]
    Timeout,
    #[error("Threads에 닿지 못했다: {0}")]
    Network(String),
    #[error("Threads 응답을 읽지 못했다: {0}")]
    Decode(String),
}

impl ThreadsError {
    /// 토큰이 잘못됐거나, 만료됐거나, 폐기된 경우(Graph API 에러 코드 190).
    pub fn is_invalid_token(&self) -> bool {
        matches!(self, Self::Api { code: 190, .. })
    }
}

impl From<reqwest::Error> for ThreadsError {
    fn from(e: reqwest::Error) -> Self {
        // reqwest 에러 문구에는 요청 주소(토큰 파라미터 포함)가 들어가므로 뗀다.
        let e = e.without_url();
        if e.is_timeout() {
            Self::Timeout
        } else if e.is_decode() {
            Self::Decode(e.to_string())
        } else {
            Self::Network(e.to_string())
        }
    }
}

/// 에러 응답 본문 `{"error": {"message", "type", "code", "fbtrace_id"}}`.
#[derive(Deserialize, Default)]
struct ErrorBody {
    #[serde(default)]
    error: ErrorDetail,
}

#[derive(Deserialize, Default)]
struct ErrorDetail {
    #[serde(default)]
    message: String,
    #[serde(default)]
    code: i64,
}

pub struct Threads {
    http: reqwest::Client,
    base: Url,
}

impl Threads {
    /// `base`는 `/`로 끝나야 한다(예: [`GRAPH_BASE`]).
    pub fn new(http: reqwest::Client, base: Url) -> Self {
        Self { http, base }
    }

    /// `path`는 `oauth/access_token`처럼 앞에 `/`가 없다.
    pub(super) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = self.base.join(path).expect("Threads API 경로");
        self.http.request(method, url)
    }

    /// 요청을 한 번 보내고 성공 본문을 읽는다. 다시 보내지 않는다.
    pub(super) async fn send<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, ThreadsError> {
        let response = request.send().await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response.json().await?);
        }
        let body: ErrorBody = response.json().await.unwrap_or_default();
        Err(ThreadsError::Api {
            status: status.as_u16(),
            code: body.error.code,
            message: body.error.message,
        })
    }
}
