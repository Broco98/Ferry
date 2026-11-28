//! 가짜 Threads: 가짜 Graph API 서버와 고정 `state`. 인증 주소를 연 기록은 [`Harness::browser`]에 남는다.
//! 응답 본문은 `tests/fixtures/threads/`의 예시를 쓴다.

use std::sync::Arc;

use ferry::{core::ThreadsOutside, oauth::StateSource};
use serde_json::Value;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

use super::{Harness, fixture};

/// 가짜 Threads 앱 ID와 secret. 실제 값이 아니다.
pub const APP_ID: &str = "1000000000000001";
pub const APP_SECRET: &str = "test-threads-app-secret";

/// broco가 Meta 앱에 등록했다고 치는 redirect 주소.
pub const REDIRECT_URI: &str = "https://example-blog.tistory.com/";

/// 가짜 `state`. 본체가 인증 주소를 만들 때마다 이 값을 받는다.
pub const STATE: &str = "test-state-0001";

/// fixture 안의 가짜 값들.
pub const SHORT_LIVED_TOKEN: &str = "test-short-lived-token";
pub const LONG_LIVED_TOKEN: &str = "test-long-lived-token";
pub const REFRESHED_TOKEN: &str = "test-refreshed-token";
pub const USER_ID: &str = "2000000000000001";
/// fixture의 `expires_in`(초). 60일보다 조금 짧다.
pub const EXPIRES_IN: i64 = 5_183_944;

/// 가짜 Threads 한 벌.
pub struct FakeThreads {
    pub server: MockServer,
}

impl FakeThreads {
    pub async fn start() -> Self {
        Self {
            server: MockServer::start().await,
        }
    }

    pub fn outside(&self) -> ThreadsOutside {
        ThreadsOutside {
            api: super::base_url(&self.server),
            state: Arc::new(FixedState),
        }
    }

    /// 가짜 Threads가 받은 요청 전부(매치되지 않은 것도 포함).
    pub async fn requests(&self) -> Vec<wiremock::Request> {
        self.server.received_requests().await.unwrap_or_default()
    }
}

/// 언제나 [`STATE`]를 내주는 `state` 만들기.
pub struct FixedState;

impl StateSource for FixedState {
    fn new_state(&self) -> String {
        STATE.to_owned()
    }
}

/// `POST /oauth/access_token`: code → 단기 토큰.
pub async fn short_lived_token(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("POST"))
        .and(path("/oauth/access_token"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /access_token`: 단기 토큰 → 장기 토큰.
pub async fn long_lived_token(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path("/access_token"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /refresh_access_token`: 장기 토큰 갱신.
pub async fn refresh_token(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path("/refresh_access_token"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// fixture의 가짜 컨테이너 ID, 올린 글의 미디어 ID, 그 글의 permalink.
pub const CONTAINER_ID: &str = "3000000000000001";
pub const MEDIA_ID: &str = "4000000000000001";
pub const PERMALINK: &str = "https://www.threads.com/@example_user/post/AbCdEf12345";

/// `POST /v1.0/{user-id}/threads`: 올릴 컨테이너 만들기.
pub async fn create_container(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("POST"))
        .and(path(format!("/v1.0/{USER_ID}/threads")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `POST /v1.0/{user-id}/threads_publish`: 컨테이너 게시.
pub async fn publish(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("POST"))
        .and(path(format!("/v1.0/{USER_ID}/threads_publish")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1.0/{media-id}`: 올린 글 읽기(permalink).
pub async fn media(server: &MockServer, media_id: &str, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1.0/{media_id}")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1.0/me`: 토큰이 살아 있는지 보는 해 없는 확인 요청.
pub async fn me(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path("/v1.0/me"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// 토큰 확인 요청에 저장된 토큰을 받지 않는다고 답한다(code 190). [`accepts_posts`]나 [`connect`]보다 먼저 답한다.
pub async fn rejects_the_token(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/v1.0/me"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(fixture("threads/error_token_invalid.json")),
        )
        .with_priority(1)
        .mount(server)
        .await;
}

/// 가짜 Threads가 받은 토큰 확인 요청.
pub async fn token_checks(h: &Harness) -> Vec<wiremock::Request> {
    h.threads
        .requests()
        .await
        .into_iter()
        .filter(|r| r.method.as_str() == "GET" && r.url.path() == "/v1.0/me")
        .collect()
}

/// 토큰 확인, 컨테이너 만들기, 컨테이너 게시, permalink 읽기가 모두 fixture대로 되는 Threads.
pub async fn accepts_posts(server: &MockServer) {
    me(server, 200, fixture("threads/me.json")).await;
    create_container(server, 200, fixture("threads/container.json")).await;
    publish(server, 200, fixture("threads/published.json")).await;
    media(
        server,
        MEDIA_ID,
        200,
        fixture("threads/media_permalink.json"),
    )
    .await;
}

/// 가짜 Threads가 받은 토큰 갱신 요청.
pub async fn refreshes(h: &Harness) -> Vec<wiremock::Request> {
    h.threads
        .requests()
        .await
        .into_iter()
        .filter(|r| r.url.path() == "/refresh_access_token")
        .collect()
}

/// 키체인에 들어 있는 Threads 장기 토큰.
pub fn kept_access_token(h: &Harness) -> String {
    let kept: Value = serde_json::from_str(
        &h.secrets
            .value(ferry::secrets::SecretKey::Threads)
            .expect("키체인의 Threads 값"),
    )
    .unwrap();
    kept["access_token"].as_str().unwrap().to_owned()
}

/// 토큰 갱신이 되는 경우와 Threads가 답하지 않아 실패하는 경우: (갱신 응답 상태, 본문, 갱신되는지).
pub fn renewal_cases() -> [(u16, Value, bool); 2] {
    [
        (200, fixture("threads/refreshed_token.json"), true),
        (500, fixture("threads/error_unavailable.json"), false),
    ]
}

/// broco가 동의한 뒤 브라우저 주소창에 뜨는 주소. Threads는 끝에 `#_`를 붙인다.
pub fn returned_url(code: &str, state: &str) -> String {
    format!("{REDIRECT_URI}?code={code}&state={state}#_")
}

/// `ferry connect threads`를 [`Harness`]의 지금 시각에 마친다. 그 토큰은 Threads에서 살아 있다(토큰 확인 요청에 답한다).
pub async fn connect(h: &Harness) {
    me(&h.threads.server, 200, fixture("threads/me.json")).await;
    short_lived_token(
        &h.threads.server,
        200,
        fixture("threads/short_lived_token.json"),
    )
    .await;
    long_lived_token(
        &h.threads.server,
        200,
        fixture("threads/long_lived_token.json"),
    )
    .await;
    let ferry = h.ferry();
    let consent = ferry.ask_threads_consent(app()).unwrap();
    ferry
        .connect_threads(&consent, &returned_url("test-code", STATE))
        .await
        .unwrap();
}

/// broco가 터미널에 넣는 앱 정보.
pub fn app() -> ferry::core::ThreadsApp {
    ferry::core::ThreadsApp {
        app_id: APP_ID.into(),
        app_secret: APP_SECRET.into(),
        redirect_uri: REDIRECT_URI.into(),
    }
}
