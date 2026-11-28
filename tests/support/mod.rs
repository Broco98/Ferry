//! 테스트 틀. 본체(`Ferry`)를 직접 부르고, 바깥은 이렇게 갈아 끼운다.
//!
//! - Notion: 테스트 안에서 띄우는 가짜 HTTP 서버(wiremock). 본체에 그 주소를 넘긴다.
//! - Threads: 가짜 HTTP 서버, 연 주소를 기록만 하는 브라우저, 고정 OAuth `state`(`threads.rs`)
//! - 티스토리: 가짜 HTTP 서버, 띄웠다는 기록만 남기는 Ferry 전용 Chrome 창(`tistory.rs`)
//! - 키체인: 메모리 비밀값 저장소
//! - 설정 파일: 메모리 설정 저장소
//! - 시계: 고정 시계
//!
//! 테스트는 도구가 돌려준 결과와 가짜 서버가 받은 요청만 본다.

// 테스트 파일마다 이 모듈을 따로 컴파일하므로, 한 파일에서 안 쓰는 도우미가 생긴다.
#![allow(dead_code)]

pub mod notion;
pub mod threads;
pub mod tistory;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use chrono::{DateTime, TimeDelta, Utc};
use ferry::{
    Ferry, Outside,
    clock::Clock,
    config::{Config, ConfigError, ConfigStore},
    secrets::{SecretError, SecretKey, SecretStore},
};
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
        }
    }

    /// `ferry connect notion`을 마친 컴퓨터.
    pub async fn with_notion_connected() -> Self {
        let h = Self::new().await;
        h.secrets.put(SecretKey::NotionToken, NOTION_TOKEN);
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
        })
    }

    /// 가짜 Notion이 받은 요청 전부(매치되지 않은 것도 포함).
    pub async fn notion_requests(&self) -> Vec<wiremock::Request> {
        self.notion.received_requests().await.unwrap_or_default()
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

/// 멈춰 있는 시계. `advance`로만 흐른다.
pub struct FixedClock(Mutex<DateTime<Utc>>);

impl FixedClock {
    pub fn at(rfc3339: &str) -> Self {
        let t = DateTime::parse_from_rfc3339(rfc3339).expect("RFC 3339 시각");
        Self(Mutex::new(t.to_utc()))
    }

    pub fn advance(&self, by: TimeDelta) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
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
