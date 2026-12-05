//! 서버 HTTP 테스트 도우미(이음매 ①).
//!
//! 서버 입구 `ferry::app(Config)`로 서버를 통째로 띄우고, 요청을 보내 응답만 본다.
//! 바깥은 이렇게 갈아 끼운다.
//!
//! - DB: `#[sqlx::test]`가 테스트마다 만드는 새 PostgreSQL
//! - 그림 보관 폴더: 임시 폴더
//! - 관리 화면: 가짜 `index.html`과 `assets/app.js`만 든 임시 폴더
//! - 시계: 테스트가 움직이는 [`FixedClock`]
//!
//! ```ignore
//! #[sqlx::test]
//! async fn 이름(pool: PgPool) {
//!     let h = Harness::new(pool).await;
//!     let owner = h.log_in().await;
//!     let reply = h.get("/api/me").session(&owner).await;
//!     assert_eq!(reply.status, StatusCode::OK);
//! }
//! ```

// 테스트 파일마다 이 모듈을 따로 컴파일하므로, 한 파일에서 안 쓰는 도우미가 생긴다.
#![allow(dead_code)]

pub mod clock;
pub mod page;
pub mod prepare;

use std::{
    future::{Future, IntoFuture},
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::ConnectInfo,
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode, header},
};
use ferry::Config;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tempfile::TempDir;
use tower::ServiceExt;

pub use clock::FixedClock;
pub use page::Page;
// 테스트 파일마다 이 모듈을 따로 컴파일하므로, 준비 도우미를 하나도 쓰지 않는 파일이 있다.
#[allow(unused_imports)]
pub use prepare::*;

/// 테스트 서버의 주인 비밀번호. 테스트 전용 값이다.
pub const PASSWORD: &str = "test-owner-password";
pub const BLOG_NAME: &str = "broco의 블로그";
pub const BLOG_DESCRIPTION: &str = "생각을 모으고 글을 씁니다";
/// 세션 쿠키 이름.
pub const SESSION_COOKIE: &str = "ferry_session";
/// 가짜 관리 화면 `index.html`에 든 글자. `/admin` 응답이 이 파일인지 볼 때 쓴다.
pub const ADMIN_INDEX_MARK: &str = "ferry-admin-test-index";
/// 시계가 처음 가리키는 시각.
pub const START: &str = "2026-12-04T10:00:00+09:00";

/// 서버를 띄울 때 바꿀 수 있는 설정. 나머지(DB, 시계, 폴더)는 [`Harness`]가 정한다.
#[derive(Clone)]
pub struct Setup {
    pub password: String,
    pub blog_name: String,
    pub blog_description: String,
    /// 서버 주소. https이면 쿠키에 Secure가 붙는다.
    pub public_url: String,
    /// 링크 미리보기가 루프백이어도 가져와도 되는 로컬 가짜 페이지 서버. 기본은 없다(실제 실행과 같다).
    pub fake_pages: Vec<SocketAddr>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            password: PASSWORD.into(),
            blog_name: BLOG_NAME.into(),
            blog_description: BLOG_DESCRIPTION.into(),
            public_url: "http://localhost:3000".into(),
            fake_pages: Vec::new(),
        }
    }
}

impl Setup {
    /// 기본 설정에 더해, 링크 미리보기가 이 로컬 가짜 페이지 서버들에서는 가져오게 한다.
    pub fn with_fake_pages(pages: &[&wiremock::MockServer]) -> Self {
        Self {
            fake_pages: pages.iter().map(|page| *page.address()).collect(),
            ..Self::default()
        }
    }
}

/// 테스트 안에서 띄운 서버 하나와, 그 서버가 쓰는 바깥.
pub struct Harness {
    pub app: Router,
    /// 테스트 준비에서 API가 없는 일을 할 때만 쓴다. 결과 확인에는 쓰지 않는다.
    pub pool: PgPool,
    pub clock: Arc<FixedClock>,
    /// 그림 보관 폴더. 들고 있어야 폴더가 지워지지 않는다.
    pub media: TempDir,
    /// 가짜 관리 화면 빌드 폴더.
    pub admin: TempDir,
    pub setup: Setup,
}

impl Harness {
    /// 기본 설정으로 서버를 띄운다. 블로그 하나와 주인 하나가 생긴다.
    pub async fn new(pool: PgPool) -> Self {
        Self::with(pool, Setup::default()).await
    }

    /// 설정을 바꿔 서버를 띄운다.
    pub async fn with(pool: PgPool, setup: Setup) -> Self {
        let clock = Arc::new(FixedClock::at(START));
        let media = TempDir::new().expect("그림 폴더");
        let admin = fake_admin_build();
        let app = start(&pool, &clock, &media, &admin, &setup).await;
        Self {
            app,
            pool,
            clock,
            media,
            admin,
            setup,
        }
    }

    /// 같은 DB, 시계, 폴더로 서버를 다시 띄운다. 설정은 바꿀 수 있다.
    pub async fn restart(&mut self, setup: Setup) {
        self.app = start(&self.pool, &self.clock, &self.media, &self.admin, &setup).await;
        self.setup = setup;
    }

    pub fn get(&self, path: &str) -> Call {
        self.call(Method::GET, path)
    }

    pub fn post(&self, path: &str) -> Call {
        self.call(Method::POST, path)
    }

    pub fn put(&self, path: &str) -> Call {
        self.call(Method::PUT, path)
    }

    pub fn patch(&self, path: &str) -> Call {
        self.call(Method::PATCH, path)
    }

    pub fn delete(&self, path: &str) -> Call {
        self.call(Method::DELETE, path)
    }

    pub fn call(&self, method: Method, path: &str) -> Call {
        Call {
            app: self.app.clone(),
            method,
            path: path.to_owned(),
            headers: HeaderMap::new(),
            body: Vec::new(),
            ferry_header: true,
            ip: SocketAddr::from(([10, 0, 0, 1], 50000)),
        }
    }

    /// 지금 설정의 비밀번호로 로그인하고 그 세션을 돌려준다.
    pub async fn log_in(&self) -> Session {
        let reply = self
            .post("/api/session")
            .json(serde_json::json!({ "password": self.setup.password }))
            .await;
        assert_eq!(reply.status, StatusCode::OK, "로그인: {}", reply.text());
        reply.session().expect("로그인 응답에 세션 쿠키가 있다")
    }

    /// 블로그를 하나 더 만들고, 그 블로그 주인의 세션을 돌려준다.
    ///
    /// 로그인 API는 "요청의 블로그"(서버가 뜰 때 정한 블로그)만 보므로, 둘째 블로그의 주인은 API로
    /// 로그인할 수 없다. 그래서 테스트 준비로 DB에 직접 만든다.
    pub async fn another_blog(&self) -> OtherBlog {
        let profile = ferry::BlogProfile {
            name: "다른 블로그".to_owned(),
            description: "다른 주인의 블로그".to_owned(),
        };
        let token = ferry::test_support::another_blog(&self.pool, self.clock.as_ref(), &profile)
            .await
            .expect("블로그를 하나 더 만든다");
        OtherBlog {
            name: profile.name,
            description: profile.description,
            owner: Session {
                cookie: format!("{SESSION_COOKIE}={token}"),
            },
        }
    }
}

/// 둘째 블로그와 그 주인의 세션.
pub struct OtherBlog {
    pub name: String,
    pub description: String,
    pub owner: Session,
}

/// 로그인한 기기 하나. 요청에 `.session(&s)`로 붙인다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// `ferry_session=<값>`
    pub cookie: String,
}

/// 보낼 요청 하나. `.await`하면 보낸다.
///
/// 쓰기 요청(GET·HEAD·OPTIONS가 아닌 것)에는 관리 화면처럼 `X-Ferry: 1`을 붙인다.
/// 빼려면 [`Call::without_ferry_header`]. 요청은 기본으로 IP 10.0.0.1에서 온다([`Call::ip`]로 바꾼다).
pub struct Call {
    app: Router,
    method: Method,
    path: String,
    headers: HeaderMap,
    body: Vec<u8>,
    ferry_header: bool,
    ip: SocketAddr,
}

impl Call {
    pub fn json(self, value: Value) -> Self {
        self.body("application/json", serde_json::to_vec(&value).unwrap())
    }

    pub fn body(mut self, content_type: &str, bytes: impl Into<Vec<u8>>) -> Self {
        self.headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str(content_type).unwrap(),
        );
        self.body = bytes.into();
        self
    }

    pub fn header(mut self, name: &'static str, value: &str) -> Self {
        self.headers
            .insert(name, HeaderValue::from_str(value).unwrap());
        self
    }

    /// 이 세션으로 로그인한 기기에서 보낸다.
    pub fn session(self, session: &Session) -> Self {
        let cookie = session.cookie.clone();
        self.header("cookie", &cookie)
    }

    /// `X-Ferry: 1` 헤더를 붙이지 않는다.
    pub fn without_ferry_header(mut self) -> Self {
        self.ferry_header = false;
        self
    }

    /// 이 IP에서 보낸다. `.ip([10, 0, 0, 2])`
    pub fn ip(mut self, ip: [u8; 4]) -> Self {
        self.ip = SocketAddr::from((ip, 50000));
        self
    }

    pub async fn send(self) -> Reply {
        let writes = !matches!(self.method, Method::GET | Method::HEAD | Method::OPTIONS);
        let mut req = Request::builder()
            .method(self.method)
            .uri(self.path)
            .body(Body::from(self.body))
            .unwrap();
        *req.headers_mut() = self.headers;
        if writes && self.ferry_header {
            req.headers_mut()
                .insert("x-ferry", HeaderValue::from_static("1"));
        }
        req.extensions_mut().insert(ConnectInfo(self.ip));

        let res = self
            .app
            .oneshot(req)
            .await
            .expect("Router는 실패하지 않는다");
        let status = res.status();
        let headers = res.headers().clone();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            headers,
            body,
        }
    }
}

impl IntoFuture for Call {
    type Output = Reply;
    type IntoFuture = Pin<Box<dyn Future<Output = Reply> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// 받은 응답.
#[derive(Debug)]
pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|e| panic!("JSON 응답이 아니다({e}): {}", self.text()))
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// 오류 응답 `{ "error": { "code", "message" } }`의 code.
    pub fn error_code(&self) -> String {
        let body = self.json();
        let error = &body["error"];
        assert!(
            error["message"].is_string(),
            "오류 응답에 message가 있다: {body}"
        );
        error["code"]
            .as_str()
            .unwrap_or_else(|| panic!("오류 응답이 아니다: {body}"))
            .to_owned()
    }

    /// HTML 응답(공개 페이지)을 읽는다. `Content-Type`이 HTML인지도 본다.
    pub fn page(&self) -> Page {
        let content_type = self
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        assert!(
            content_type.starts_with("text/html"),
            "HTML 응답이 아니다({content_type}): {}",
            self.text()
        );
        Page::parse(self.text())
    }

    /// 이 이름의 `Set-Cookie`.
    pub fn cookie(&self, name: &str) -> Option<cookie::Cookie<'static>> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .filter_map(|v| cookie::Cookie::parse(v.to_owned()).ok())
            .find(|c| c.name() == name)
    }

    /// 응답이 준 세션 쿠키.
    pub fn session(&self) -> Option<Session> {
        self.cookie(SESSION_COOKIE).map(|c| Session {
            cookie: format!("{}={}", c.name(), c.value()),
        })
    }
}

async fn start(
    pool: &PgPool,
    clock: &Arc<FixedClock>,
    media: &TempDir,
    admin: &TempDir,
    setup: &Setup,
) -> Router {
    ferry::app(Config {
        pool: pool.clone(),
        clock: clock.clone(),
        owner_password: setup.password.clone(),
        blog_name: setup.blog_name.clone(),
        blog_description: setup.blog_description.clone(),
        public_url: setup.public_url.parse().expect("서버 주소"),
        media_dir: media.path().to_owned(),
        admin_dir: admin.path().to_owned(),
        link_preview: ferry::config::LinkPreviewConfig {
            allowed_private: setup.fake_pages.clone(),
        },
    })
    .await
    .expect("서버를 띄운다")
}

fn fake_admin_build() -> TempDir {
    let dir = TempDir::new().expect("관리 화면 폴더");
    std::fs::write(
        dir.path().join("index.html"),
        format!("<!doctype html><title>{ADMIN_INDEX_MARK}</title>"),
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    std::fs::write(dir.path().join("assets/app.js"), "console.log('ferry')").unwrap();
    dir
}

/// `server/tests/fixtures/<name>`의 JSON을 읽는다.
///
/// - `all-blocks.json`: 글쓰기 화면이 지원하는 모든 블록과 글자 서식이 든 글 본문(Tiptap이 내놓는 모양 그대로).
///   발행(#27)의 HTML 렌더 테스트와 그림(#25)이 다시 쓴다. 블록을 더하면 이 문서에도 더한다.
pub fn fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
}
