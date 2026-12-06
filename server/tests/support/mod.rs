#![allow(
    dead_code,
    reason = "테스트 파일마다 이 모듈을 따로 컴파일하므로 한 파일에서 안 쓰는 도우미가 생긴다"
)]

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
#[allow(
    unused_imports,
    reason = "테스트 파일마다 이 모듈을 따로 컴파일하므로 준비 도우미를 하나도 쓰지 않는 파일이 있다"
)]
pub use prepare::*;

pub const PASSWORD: &str = "test-owner-password";
pub const BLOG_NAME: &str = "broco의 블로그";
pub const BLOG_DESCRIPTION: &str = "생각을 모으고 글을 씁니다";
pub const BLOG_TAGLINE: &str = "서버 개발을 공부하며 배운 것을 정리합니다";
pub const SESSION_COOKIE: &str = "ferry_session";
pub const ADMIN_INDEX_MARK: &str = "ferry-admin-test-index";
pub const CLOCK_START: &str = "2026-12-04T10:00:00+09:00";

#[derive(Clone)]
pub struct Setup {
    pub password: String,
    pub blog_name: String,
    pub blog_description: String,
    pub blog_tagline: String,
    pub threads_url: String,
    pub github_url: String,
    pub public_url: String,
    pub fake_pages: Vec<SocketAddr>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            password: PASSWORD.into(),
            blog_name: BLOG_NAME.into(),
            blog_description: BLOG_DESCRIPTION.into(),
            blog_tagline: BLOG_TAGLINE.into(),
            threads_url: String::new(),
            github_url: String::new(),
            public_url: "http://localhost:3000".into(),
            fake_pages: Vec::new(),
        }
    }
}

impl Setup {
    pub fn with_fake_pages(pages: &[&wiremock::MockServer]) -> Self {
        Self {
            fake_pages: pages.iter().map(|page| *page.address()).collect(),
            ..Self::default()
        }
    }
}

pub struct Harness {
    pub app: Router,
    pub pool: PgPool,
    pub clock: Arc<FixedClock>,
    pub media: TempDir,
    pub admin: TempDir,
    pub setup: Setup,
}

impl Harness {
    pub async fn new(pool: PgPool) -> Self {
        Self::with(pool, Setup::default()).await
    }

    pub async fn with(pool: PgPool, setup: Setup) -> Self {
        let clock = Arc::new(FixedClock::at(CLOCK_START));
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

    pub async fn log_in(&self) -> Session {
        let reply = self
            .post("/api/session")
            .json(serde_json::json!({ "password": self.setup.password }))
            .await;
        assert_eq!(reply.status, StatusCode::OK, "로그인: {}", reply.text());
        reply.session().expect("로그인 응답에 세션 쿠키가 있다")
    }

    pub async fn another_blog(&self) -> OtherBlog {
        let profile = ferry::BlogProfile {
            name: "다른 블로그".to_owned(),
            description: "다른 주인의 블로그".to_owned(),
            ..ferry::BlogProfile::default()
        };
        let token = ferry::test_support::another_blog_owner_session(
            &self.pool,
            self.clock.as_ref(),
            &profile,
        )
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

pub struct OtherBlog {
    pub name: String,
    pub description: String,
    pub owner: Session,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub cookie: String,
}

impl Session {
    pub fn token(&self) -> &str {
        self.cookie
            .strip_prefix(&format!("{SESSION_COOKIE}="))
            .expect("세션 쿠키는 이름=토큰이다")
    }
}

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

    pub fn session(self, session: &Session) -> Self {
        let cookie = session.cookie.clone();
        self.header("cookie", &cookie)
    }

    pub fn without_ferry_header(mut self) -> Self {
        self.ferry_header = false;
        self
    }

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

    pub fn cookie(&self, name: &str) -> Option<cookie::Cookie<'static>> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .filter_map(|v| cookie::Cookie::parse(v.to_owned()).ok())
            .find(|c| c.name() == name)
    }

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
        blog_tagline: setup.blog_tagline.clone(),
        threads_url: setup.threads_url.clone(),
        github_url: setup.github_url.clone(),
        public_url: setup.public_url.parse().expect("서버 주소"),
        media_dir: media.path().to_owned(),
        admin_dir: admin.path().to_owned(),
        link_preview: ferry::config::LinkPreviewConfig {
            allowed_private_literal_addrs: setup.fake_pages.clone(),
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

pub fn fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
}
