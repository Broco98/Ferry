//! 가짜 티스토리와 가짜 Ferry 전용 Chrome 창.
//!
//! - 티스토리: 가짜 HTTP 서버 하나가 `www.tistory.com`과 블로그 주소(`{blog}.tistory.com`)를 함께 맡는다.
//!   호스트를 경로 앞에 붙여 나눈다. 예: `/example-blog.tistory.com/manage/category.json`
//! - Chrome 창: 실제로 띄우지 않고 '띄웠다'는 기록만 남긴다. 로그인이 어떻게 끝날지는 테스트가 정한다.
//! - 응답 본문은 `tests/fixtures/tistory/`의 예시를 쓴다.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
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
    matchers::{method, path, query_param},
};

use super::{Harness, fixture};

/// 가짜 티스토리 세션 쿠키 값. 실제 쿠키가 아니다.
pub const SESSION: &str = "test-tistory-session";

/// 가짜 블로그 이름.
pub const BLOG: &str = "example-blog";

/// 가짜 티스토리가 새로 만든 글의 번호.
pub const CREATED_POST_NUMBER: u32 = 21;

/// 가짜 티스토리 서버와 가짜 로그인 창.
pub struct FakeTistory {
    pub server: MockServer,
    pub window: Arc<FakeLoginWindow>,
    /// 본체가 티스토리 요청 하나를 기다리는 가장 긴 시간
    pub timeout: Duration,
}

impl FakeTistory {
    pub async fn start() -> Self {
        Self {
            server: MockServer::start().await,
            window: Arc::new(FakeLoginWindow::default()),
            timeout: Duration::from_secs(5),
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
            timeout: self.timeout,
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

    /// 세션이 살아 있을 때의 카테고리 목록 응답(`tistory/category.json`). 카테고리는 `공부`(하위 `Rust`)와 `일상`이다.
    ///
    /// 트리의 키(`categories`, 노드마다 `id`·`name`·`label`·`children` 등)는 kim-se-hee/tistory-mcp의
    /// 실측 문서 `docs/api.md` §3.3·§3.6.1과 같다.
    pub fn category_list() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(fixture("tistory/category.json"))
    }

    /// `GET https://{blog}.tistory.com/manage/posts.json`: 글 목록. 어떤 검색어에든 이 응답을 돌려준다.
    /// 나중에 건 [`FakeTistory::posts_titled`]가 먼저 답한다.
    pub async fn posts_json(&self, response: ResponseTemplate) {
        Mock::given(method("GET"))
            .and(path(format!("/{BLOG}.tistory.com/manage/posts.json")))
            .respond_with(response)
            .with_priority(10)
            .mount(&self.server)
            .await;
    }

    /// 제목 `title`로 검색한 글 목록의 `page`쪽이 이 응답이다.
    pub async fn posts_titled(&self, title: &str, page: u32, body: Value) {
        Mock::given(method("GET"))
            .and(path(format!("/{BLOG}.tistory.com/manage/posts.json")))
            .and(query_param("searchKeyword", title))
            .and(query_param("page", page.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&self.server)
            .await;
    }

    /// 아무 글도 없는 글 목록.
    pub fn no_posts() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({ "items": [] }))
    }

    /// `POST https://{blog}.tistory.com/manage/post.json`: 글 만들기가 이 응답을 돌려준다.
    pub async fn post_json(&self, response: ResponseTemplate) {
        Mock::given(method("POST"))
            .and(path(format!("/{BLOG}.tistory.com/manage/post.json")))
            .respond_with(response)
            .mount(&self.server)
            .await;
    }

    /// 새로 만든 글의 주소. 가짜 서버가 블로그 주소를 맡으므로 그 아래 주소다.
    pub fn created_post_url(&self) -> String {
        format!(
            "{}/{BLOG}.tistory.com/{CREATED_POST_NUMBER}",
            self.server.uri()
        )
    }

    /// 글을 만들었을 때의 응답: `{ "entryUrl": ... }`
    pub fn created(&self) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({ "entryUrl": self.created_post_url() }))
    }

    /// 가짜 티스토리가 받은 글 만들기 요청.
    pub async fn post_creations(&self) -> Vec<wiremock::Request> {
        self.requests()
            .await
            .into_iter()
            .filter(|r| {
                r.method.as_str() == "POST"
                    && r.url.path() == format!("/{BLOG}.tistory.com/manage/post.json")
            })
            .collect()
    }

    /// 가짜 티스토리가 받은 글 목록(제목 검색) 요청.
    pub async fn post_searches(&self) -> Vec<wiremock::Request> {
        self.requests()
            .await
            .into_iter()
            .filter(|r| {
                r.method.as_str() == "GET"
                    && r.url.path() == format!("/{BLOG}.tistory.com/manage/posts.json")
            })
            .collect()
    }

    /// `POST https://{blog}.tistory.com/manage/post/attach.json`: 그림 올리기가 차례대로 이 응답들을 돌려준다.
    /// 마지막 응답은 그 뒤의 요청에도 돌려준다.
    pub async fn attach_json(&self, responses: Vec<ResponseTemplate>) {
        let last = responses.len().saturating_sub(1);
        for (i, response) in responses.into_iter().enumerate() {
            let mock = Mock::given(method("POST"))
                .and(path(format!("/{BLOG}.tistory.com/manage/post/attach.json")))
                .respond_with(response)
                .with_priority(u8::try_from(i + 1).expect("응답 수"));
            let mock = if i < last {
                mock.up_to_n_times(1)
            } else {
                mock
            };
            mock.mount(&self.server).await;
        }
    }

    /// 그림을 올렸을 때의 응답(`tistory/attach_*.json`). 모양은 kim-se-hee/tistory-mcp의 실측 문서
    /// `docs/api.md` §5.2와 `docs/samples/publish-with-image-body.json`의 `attachResponse`와 같다. 값은 가짜다.
    pub fn attached(fixture_name: &str) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(fixture(&format!("tistory/{fixture_name}.json")))
    }

    /// 가짜 티스토리가 받은 그림 올리기 요청.
    pub async fn image_uploads(&self) -> Vec<wiremock::Request> {
        self.requests()
            .await
            .into_iter()
            .filter(|r| {
                r.method.as_str() == "POST"
                    && r.url.path() == format!("/{BLOG}.tistory.com/manage/post/attach.json")
            })
            .collect()
    }

    /// 세션이 살아 있고, 같은 제목의 글이 없고, 글을 만들어 주는 티스토리.
    pub async fn accepts_posts(&self) {
        self.category_json(BLOG, Self::category_list()).await;
        self.posts_json(Self::no_posts()).await;
        self.post_json(self.created()).await;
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
