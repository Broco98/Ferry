//! 가짜 티스토리와 가짜 Ferry 전용 Chrome 창.
//!
//! - 티스토리: 가짜 HTTP 서버 하나가 `www.tistory.com`과 블로그 주소(`{blog}.tistory.com`)를 함께 맡는다.
//!   호스트를 경로 앞에 붙여 나눈다. 예: `/example-blog.tistory.com/manage/category.json`
//! - Chrome 창: 실제로 띄우지 않고 '띄웠다'는 기록만 남긴다. 로그인이 어떻게 끝날지는 테스트가 정한다.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use async_trait::async_trait;
use ferry::{
    config::Config,
    core::TistoryOutside,
    secrets::SecretKey,
    tistory::{Hosts, LoginError, LoginInProgress, LoginWindow},
};
use serde_json::{Value, json};
use tokio::sync::oneshot;
use url::Url;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

use super::Harness;

/// 가짜 티스토리 세션 쿠키 값. 실제 쿠키가 아니다.
pub const SESSION: &str = "test-tistory-session";

/// 가짜 블로그 이름.
pub const BLOG: &str = "example-blog";

/// 가짜 티스토리 서버와 가짜 로그인 창.
pub struct FakeTistory {
    pub server: MockServer,
    pub window: Arc<FakeLoginWindow>,
}

impl FakeTistory {
    pub async fn start() -> Self {
        Self {
            server: MockServer::start().await,
            window: Arc::new(FakeLoginWindow::default()),
        }
    }

    /// 본체에 넘기는 티스토리 쪽 바깥.
    pub fn outside(&self) -> TistoryOutside {
        let base = self.server.uri();
        TistoryOutside {
            hosts: Hosts {
                www: Url::parse(&format!("{base}/www.tistory.com/")).expect("가짜 주소"),
                blog: format!("{base}/{{blog}}.tistory.com/"),
            },
            login_window: self.window.clone(),
        }
    }

    /// 가짜 티스토리가 받은 요청 전부(매치되지 않은 것도 포함).
    pub async fn requests(&self) -> Vec<wiremock::Request> {
        self.server.received_requests().await.unwrap_or_default()
    }

    /// `GET https://www.tistory.com/legacy/member/blog/api/myBlogs`
    pub async fn my_blogs(&self, status: u16, body: Value) {
        Mock::given(method("GET"))
            .and(path("/www.tistory.com/legacy/member/blog/api/myBlogs"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .mount(&self.server)
            .await;
    }

    /// `GET https://{blog}.tistory.com/manage/category.json`이 이 응답을 돌려준다.
    pub async fn category_json(&self, blog: &str, response: ResponseTemplate) {
        Mock::given(method("GET"))
            .and(path(format!("/{blog}.tistory.com/manage/category.json")))
            .respond_with(response)
            .mount(&self.server)
            .await;
    }

    /// 세션이 살아 있을 때의 카테고리 목록 응답.
    ///
    /// 조사 문서에 적힌 최상위 키(`rootLabel`, `viewChannels`)만 넣었다. 카테고리 트리의 키 이름은
    /// 조사 문서에 없어서 넣지 않았다. 세션 확인은 JSON으로 답하는지만 본다.
    pub fn category_list() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({
            "rootLabel": "분류 전체보기",
            "viewChannels": []
        }))
    }

    /// 세션이 끊겼을 때: 로그인 화면으로 보내는 302.
    pub fn redirect_to_login(blog: &str) -> ResponseTemplate {
        ResponseTemplate::new(302).insert_header(
            "location",
            format!(
                "https://www.tistory.com/auth/login?redirectUrl=https%3A%2F%2F{blog}.tistory.com%2Fmanage%2Fcategory.json"
            )
            .as_str(),
        )
    }

    /// 세션이 끊겼을 때: 200인데 본문이 로그인 화면 HTML.
    pub fn login_page() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_raw(
            "<!DOCTYPE html><html><head><title>티스토리</title></head><body>카카오계정으로 로그인</body></html>",
            "text/html;charset=UTF-8",
        )
    }
}

impl Harness {
    /// `ferry connect tistory`를 마친 컴퓨터: 세션은 키체인에, 블로그 이름은 설정 파일에 있다.
    pub fn mark_tistory_connected(&self) {
        self.secrets.put(SecretKey::TistorySession, SESSION);
        self.config.put(Config {
            tistory_blog_name: Some(BLOG.into()),
            ..self.config.value()
        });
    }
}

/// 띄운 기록만 남기는 Ferry 전용 Chrome 창. 로그인이 어떻게 끝날지는 테스트가 미리 정한다.
/// 정하지 않으면 broco가 로그인하지 않은 채로 창이 떠 있다(끝나지 않는다).
#[derive(Default)]
pub struct FakeLoginWindow {
    opened: AtomicUsize,
    next: Mutex<Option<oneshot::Receiver<Result<String, LoginError>>>>,
}

impl FakeLoginWindow {
    /// 띄운 횟수.
    pub fn opened(&self) -> usize {
        self.opened.load(Ordering::SeqCst)
    }

    /// 다음에 띄운 창에서 broco가 곧바로 로그인한다.
    pub fn will_log_in(&self, session: &str) {
        self.will_end(Ok(session.to_owned()));
    }

    /// 다음에 띄운 창을 broco가 로그인하지 않고 닫는다.
    pub fn will_be_closed(&self) {
        self.will_end(Err(LoginError::WindowClosed));
    }

    /// 다음에 띄운 창에서 broco가 나중에 로그인한다. 돌려준 것을 부르면 그때 로그인이 끝난다.
    pub fn will_log_in_later(&self) -> LaterLogin {
        let (tx, rx) = oneshot::channel();
        *self.next.lock().unwrap() = Some(rx);
        LaterLogin(tx)
    }

    fn will_end(&self, result: Result<String, LoginError>) {
        let (tx, rx) = oneshot::channel();
        tx.send(result).unwrap();
        *self.next.lock().unwrap() = Some(rx);
    }
}

#[async_trait]
impl LoginWindow for FakeLoginWindow {
    async fn open(&self) -> Result<LoginInProgress, LoginError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let next = self.next.lock().unwrap().take();
        Ok(Box::pin(async move {
            match next {
                Some(rx) => rx.await.unwrap_or(Err(LoginError::WindowClosed)),
                None => std::future::pending().await,
            }
        }))
    }
}

/// 나중에 끝날 로그인.
pub struct LaterLogin(oneshot::Sender<Result<String, LoginError>>);

impl LaterLogin {
    pub fn log_in(self, session: &str) {
        self.0.send(Ok(session.to_owned())).unwrap();
    }
}
