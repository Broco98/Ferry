//! 테스트 틀. 본체(`Ferry`)를 직접 부르고, 바깥은 이렇게 갈아 끼운다.
//!
//! - Notion: 테스트 안에서 띄우는 가짜 HTTP 서버(wiremock). 본체에 그 주소를 넘긴다.
//! - Threads: 가짜 HTTP 서버, 고정 OAuth `state`(`threads.rs`)
//! - 티스토리: 가짜 HTTP 서버, 띄웠다는 기록만 남기는 Ferry 전용 Chrome 창(`tistory.rs`)
//! - 글의 그림 파일: 가짜 HTTP 서버. Notion 글의 그림 주소가 이 서버를 가리키게 한다(`files.rs`)
//! - 키체인: 메모리 비밀값 저장소
//! - 설정 파일: 메모리 설정 저장소
//! - 시계: 고정 시계
//! - 브라우저: 연 주소를 기록만 하는 가짜
//!
//! 테스트는 도구가 돌려준 결과와 가짜 서버가 받은 요청만 본다.

// 테스트 파일마다 이 모듈을 따로 컴파일하므로, 한 파일에서 안 쓰는 도우미가 생긴다.
#![allow(dead_code)]

pub mod files;
pub mod notion;
pub mod threads;
pub mod tistory;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use chrono::{DateTime, FixedOffset, NaiveDate, TimeDelta, Utc};
use ferry::{
    Ferry, Outside,
    browser::Browser,
    clock::Clock,
    config::{Config, ConfigError, ConfigStore, PostPropertyIds, PostsDbConfig},
    core::Outcome,
    secrets::{SecretError, SecretKey, SecretStore},
};
use serde_json::Value;
use url::Url;
use wiremock::MockServer;

/// 가짜 Notion 연동 토큰. 실제 토큰이 아니다.
pub const NOTION_TOKEN: &str = "test-notion-token";

/// 바깥을 모두 가짜로 바꾼 본체 하나와, 그 가짜들.
pub struct Harness {
    pub notion: MockServer,
    pub threads: threads::FakeThreads,
    pub tistory: tistory::FakeTistory,
    pub secrets: Arc<MemorySecrets>,
    pub config: Arc<MemoryConfig>,
    pub clock: Arc<FixedClock>,
    pub browser: Arc<RecordingBrowser>,
}

impl Harness {
    /// 아무것도 연결하지 않은 컴퓨터.
    pub async fn new() -> Self {
        Self {
            notion: MockServer::start().await,
            threads: threads::FakeThreads::start().await,
            tistory: tistory::FakeTistory::start().await,
            secrets: Arc::new(MemorySecrets::default()),
            config: Arc::new(MemoryConfig::default()),
            clock: Arc::new(FixedClock::at("2026-11-28T10:00:00+09:00")),
            browser: Arc::new(RecordingBrowser::default()),
        }
    }

    /// `ferry connect notion`을 마친 컴퓨터.
    pub async fn with_notion_connected() -> Self {
        let h = Self::new().await;
        h.secrets.put(SecretKey::NotionToken, NOTION_TOKEN);
        h
    }

    /// `ferry connect notion`과 `prepare`를 마친 컴퓨터. 가짜 Notion은 fixture 글을 글 DB의 글로 돌려준다
    /// (`notion/page_post.json`). 다른 글을 돌려주려면 [`notion::page`]로 덮어 건다.
    pub async fn prepared() -> Self {
        let h = Self::with_notion_connected().await;
        h.config.put(prepared_config());
        notion::default_page(&h.notion, notion::POST_ID, fixture("notion/page_post.json")).await;
        h
    }

    /// 준비와 연결을 모두 마친 컴퓨터: Threads 토큰과 티스토리 세션이 살아 있다. 가짜 Notion은 fixture 글을 돌려준다.
    pub async fn ready_to_carry() -> Self {
        let h = Self::prepared().await;
        threads::connect(&h).await;
        h.mark_tistory_connected();
        h.tistory
            .category_json(tistory::BLOG, tistory::FakeTistory::category_list())
            .await;
        h
    }

    /// 준비와 Threads 연결을 마친 컴퓨터. 가짜 Notion은 이 글을 돌려준다. 티스토리는 연결하지 않았다.
    pub async fn with_post(post: Value) -> Self {
        let h = Self::prepared().await;
        threads::connect(&h).await;
        notion::page(&h.notion, notion::POST_ID, post).await;
        h
    }

    /// [`Harness::with_post`]에 더해 가짜 Notion이 그 글의 속성 쓰기(나르기 기록)를 받는다.
    pub async fn recording_post(post: Value) -> Self {
        let h = Self::with_post(post.clone()).await;
        notion::update_page(&h.notion, notion::POST_ID, 200, post).await;
        h
    }

    /// 준비, Threads 연결, 티스토리 연결을 마친 컴퓨터. 가짜 Notion은 이 글과 그 본문을 돌려주고 속성 쓰기를 받는다.
    /// 가짜 티스토리와 Threads의 응답은 테스트가 건다.
    pub async fn with_post_and_body(post: Value, body: Value) -> Self {
        let h = Self::recording_post(post).await;
        h.mark_tistory_connected();
        notion::children(&h.notion, notion::POST_ID, body).await;
        h
    }

    pub fn ferry(&self) -> Ferry {
        Ferry::new(Outside {
            notion: base_url(&self.notion),
            threads: self.threads.outside(),
            tistory: self.tistory.outside(),
            secrets: self.secrets.clone(),
            config: self.config.clone(),
            clock: self.clock.clone(),
            browser: self.browser.clone(),
        })
    }

    /// 가짜 Notion이 받은 요청 전부(매치되지 않은 것도 포함).
    pub async fn notion_requests(&self) -> Vec<wiremock::Request> {
        self.notion.received_requests().await.unwrap_or_default()
    }

    /// 가짜 Notion이 받은 요청 가운데 이 메서드와 경로로 온 것.
    pub async fn notion_requests_to(&self, method: &str, path: &str) -> Vec<wiremock::Request> {
        self.notion_requests()
            .await
            .into_iter()
            .filter(|r| r.method.as_str() == method && r.url.path() == path)
            .collect()
    }

    /// 가짜 Notion이 받은 블록 읽기 요청(`GET /v1/blocks/{id}/children`).
    pub async fn notion_block_reads(&self) -> Vec<wiremock::Request> {
        self.notion_requests()
            .await
            .into_iter()
            .filter(|r| r.method.as_str() == "GET" && r.url.path().ends_with("/children"))
            .collect()
    }

    /// 가짜 Notion이 받은 쓰기 요청(GET이 아닌 것). 검색(`POST /v1/search`)은 읽기라서 뺀다.
    pub async fn notion_writes(&self) -> Vec<wiremock::Request> {
        self.notion_requests()
            .await
            .into_iter()
            .filter(|r| r.method.as_str() != "GET" && r.url.path() != "/v1/search")
            .collect()
    }
}

fn base_url(server: &MockServer) -> Url {
    Url::parse(&format!("{}/", server.uri())).expect("가짜 서버 주소")
}

/// 키체인 대신 쓰는 메모리 저장소.
#[derive(Default)]
pub struct MemorySecrets(Mutex<HashMap<SecretKey, String>>);

impl MemorySecrets {
    pub fn put(&self, key: SecretKey, value: &str) {
        self.0.lock().unwrap().insert(key, value.to_owned());
    }

    pub fn value(&self, key: SecretKey) -> Option<String> {
        self.0.lock().unwrap().get(&key).cloned()
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, key: SecretKey) -> Result<Option<String>, SecretError> {
        Ok(self.value(key))
    }

    fn set(&self, key: SecretKey, value: &str) -> Result<(), SecretError> {
        self.put(key, value);
        Ok(())
    }
}

/// 설정 파일 대신 쓰는 메모리 저장소.
#[derive(Default)]
pub struct MemoryConfig(Mutex<Config>);

impl MemoryConfig {
    pub fn put(&self, config: Config) {
        *self.0.lock().unwrap() = config;
    }

    pub fn value(&self) -> Config {
        self.0.lock().unwrap().clone()
    }
}

impl ConfigStore for MemoryConfig {
    fn load(&self) -> Result<Config, ConfigError> {
        Ok(self.value())
    }

    fn save(&self, config: &Config) -> Result<(), ConfigError> {
        self.put(config.clone());
        Ok(())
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

/// 멈춰 있는 시계. `advance`로만 흐른다.
/// 오늘 날짜는 테스트를 돌리는 컴퓨터의 시간대가 아니라, 만들 때 준 시각의 시간대로 본다.
pub struct FixedClock(Mutex<DateTime<FixedOffset>>);

impl FixedClock {
    pub fn at(rfc3339: &str) -> Self {
        Self(Mutex::new(
            DateTime::parse_from_rfc3339(rfc3339).expect("RFC 3339 시각"),
        ))
    }

    pub fn advance(&self, by: TimeDelta) {
        *self.0.lock().unwrap() += by;
    }

    /// 시각을 바꾼다.
    pub fn set(&self, rfc3339: &str) {
        *self.0.lock().unwrap() = DateTime::parse_from_rfc3339(rfc3339).expect("RFC 3339 시각");
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0.lock().unwrap().to_utc()
    }

    fn today(&self) -> NaiveDate {
        self.0.lock().unwrap().date_naive()
    }
}

/// fixture 글 DB(`notion/data_source.json`)의 규격 속성 ID 대응표.
pub fn fixture_property_ids() -> PostPropertyIds {
    PostPropertyIds {
        title: Some("title".into()),
        intro: Some("In%3Ft".into()),
        category: Some("Ca%3Bt".into()),
        tags: Some("Tg%40s".into()),
        tistory: Some("Ts%7Bt".into()),
        threads: Some("Th%7Dr".into()),
        carried_on: Some("Dt%3Ad".into()),
    }
}

/// Ferry 페이지만 정한 컴퓨터의 설정(`ferry connect notion` 뒤, `prepare` 전).
pub fn ferry_page_config() -> Config {
    Config {
        ferry_page_id: Some(notion::FERRY_PAGE_ID.into()),
        ..Config::default()
    }
}

/// `prepare`를 마친 컴퓨터의 설정. 글 DB는 fixture의 글 DB다.
pub fn prepared_config() -> Config {
    Config {
        posts_db: PostsDbConfig {
            database_id: Some(notion::DATABASE_ID.into()),
            data_source_id: Some(notion::DATA_SOURCE_ID.into()),
            property_ids: Some(fixture_property_ids()),
        },
        ..ferry_page_config()
    }
}

/// 요청 본문(JSON).
pub fn json_body(request: &wiremock::Request) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

/// 도착지 결과가 실패이면 그 이유.
pub fn failure_reason(outcome: Option<Outcome>) -> String {
    match outcome {
        Some(Outcome::Failed { reason }) => reason,
        other => panic!("실패가 아니다: {other:?}"),
    }
}

/// `tests/fixtures/` 아래 JSON 파일을 읽는다.
pub fn fixture(relative: &str) -> serde_json::Value {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", relative]
        .iter()
        .collect();
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
}
