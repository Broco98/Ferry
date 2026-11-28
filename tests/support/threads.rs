//! 가짜 Threads: 가짜 Graph API 서버, 연 주소를 기록만 하는 브라우저, 고정 `state`.
//! 응답 본문은 `tests/fixtures/threads/`의 예시를 쓴다.

use std::sync::{Arc, Mutex};

use ferry::{browser::Browser, core::ThreadsOutside, oauth::StateSource};
use serde_json::Value;
use url::Url;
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
    pub browser: Arc<RecordingBrowser>,
}

impl FakeThreads {
    pub async fn start() -> Self {
        Self {
            server: MockServer::start().await,
            browser: Arc::new(RecordingBrowser::default()),
        }
    }

    pub fn outside(&self) -> ThreadsOutside {
        ThreadsOutside {
            api: super::base_url(&self.server),
            browser: self.browser.clone(),
            state: Arc::new(FixedState),
        }
    }

    /// 가짜 Threads가 받은 요청 전부(매치되지 않은 것도 포함).
    pub async fn requests(&self) -> Vec<wiremock::Request> {
        self.server.received_requests().await.unwrap_or_default()
    }
}

/// 주소를 열지 않고 기록만 하는 브라우저.
#[derive(Default)]
pub struct RecordingBrowser(Mutex<Vec<Url>>);

impl RecordingBrowser {
    pub fn opened(&self) -> Vec<Url> {
        self.0.lock().unwrap().clone()
    }
}

impl Browser for RecordingBrowser {
    fn open(&self, url: &Url) -> std::io::Result<()> {
        self.0.lock().unwrap().push(url.clone());
        Ok(())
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

/// fixture의 가짜 컨테이너 ID, 게시한 글의 미디어 ID, 그 글의 permalink.
pub const CONTAINER_ID: &str = "3000000000000001";
pub const MEDIA_ID: &str = "4000000000000001";
pub const PERMALINK: &str = "https://www.threads.com/@example_user/post/AbCdEf12345";

/// `POST /v1.0/{user-id}/threads`: 게시할 컨테이너 만들기.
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

/// `GET /v1.0/{media-id}`: 게시한 글 읽기(permalink).
pub async fn media(server: &MockServer, media_id: &str, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1.0/{media_id}")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// 컨테이너 만들기, 게시, permalink 읽기가 모두 fixture대로 되는 Threads.
pub async fn accepts_posts(server: &MockServer) {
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

/// broco가 동의한 뒤 브라우저 주소창에 뜨는 주소. Threads는 끝에 `#_`를 붙인다.
pub fn returned_url(code: &str, state: &str) -> String {
    format!("{REDIRECT_URI}?code={code}&state={state}#_")
}

/// `ferry connect threads`를 [`Harness`]의 지금 시각에 마친다.
pub async fn connect(h: &Harness) {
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
