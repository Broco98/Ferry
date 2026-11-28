//! 본체. 도구(`preview` 등)와 연결 로직(`connect_*`)을 갖는다.
//! 도구 하나, 연결 하나마다 파일 하나에 `impl Ferry`를 두고 아래에 `mod` 한 줄로 등록한다.
//!
//! 바깥과 닿는 것은 모두 [`Outside`]로 밖에서 받는다. 테스트는 이것을 가짜로 바꾼다.

mod error;
mod problem;

// 나르기 전 검사(`preview`와 `carry`가 같이 쓴다): 검사 모으기, 본문, 글과 글 DB, 소개 문구
mod body_check;
mod check;
mod intro;
mod post;

// 나르기(`carry`): 나르기 순서는 `carry`에, 도착지에 나르는 일은 도착지마다 파일 하나에 둔다
mod carry;
mod carry_images;
mod carry_threads;
mod carry_tistory;

// 규격과 글 DB 찾기(도구와 연결이 같이 쓴다)
mod posts_db;
mod spec;

// 도구
mod guide;
mod prepare;
mod preview;
mod status;

// '지금 상태 → 다음 할 일' 판단(`status`, `guide`, `ferry setup`, 도구의 안내가 같이 쓴다)
mod setup;
mod step;

// 연결
mod connect_notion;
mod connect_threads;
mod connect_tistory;
mod threads_token;
mod tistory_connection;

use std::{sync::Arc, time::Duration};

use url::Url;

pub use carry::{Carried, Outcome};
pub use connect_notion::{ChosenFerryPage, FerryPageLookup, NotionConnection, PostsDbLookup};
pub use connect_threads::{ThreadsApp, ThreadsConnection, ThreadsConsent};
pub use error::Error;
pub use guide::Guide;
pub use intro::INTRO_LIMIT;
pub use post::{TISTORY_LINK_PLACEHOLDER, ThreadsPreview};
pub use prepare::Prepared;
pub use preview::Preview;
pub use problem::Problem;
pub use setup::OpenedPage;
pub use spec::SpecMismatch;
pub use status::{NotionStatus, PreparedStatus, Status, ThreadsStatus, TistoryStatus};
pub use step::{HandWork, Step, Todo};
pub use threads_token::ThreadsToken;
pub use tistory_connection::TistoryConnection;

use crate::{
    browser::{Browser, SystemBrowser},
    clock::{Clock, SystemClock},
    config::{ConfigError, ConfigFile, ConfigStore},
    notion::{self, Notion},
    oauth::{RandomState, StateSource},
    secrets::{Keychain, SecretKey, SecretStore},
    threads::{self, Threads},
    tistory::{self, ChromeLoginWindow, LoginWindow},
};

/// 본체가 밖에서 받는 것.
pub struct Outside {
    /// Notion API 기본 주소(`/`로 끝난다)
    pub notion: Url,
    pub threads: ThreadsOutside,
    pub tistory: TistoryOutside,
    pub secrets: Arc<dyn SecretStore>,
    pub config: Arc<dyn ConfigStore>,
    pub clock: Arc<dyn Clock>,
    /// 주소를 여는 브라우저. Threads 인증 주소와 `ferry setup`의 단계별 페이지를 연다
    pub browser: Arc<dyn Browser>,
}

impl Outside {
    /// 이 Mac의 실제 바깥: 실제 서비스 주소, 로그인 키체인, 기본 위치의 설정 파일, 시스템 시계.
    pub fn on_this_mac() -> Result<Self, ConfigError> {
        Ok(Self {
            notion: Url::parse(notion::API_BASE).expect("Notion API 주소"),
            threads: ThreadsOutside::on_this_mac(),
            tistory: TistoryOutside::on_this_mac()?,
            secrets: Arc::new(Keychain),
            config: Arc::new(ConfigFile::default_location()?),
            clock: Arc::new(SystemClock),
            browser: Arc::new(SystemBrowser),
        })
    }
}

/// Threads 연결이 닿는 바깥.
pub struct ThreadsOutside {
    /// Threads Graph API 기본 주소(`/`로 끝난다)
    pub api: Url,
    /// 인증 요청마다 새 OAuth `state`를 만드는 곳
    pub state: Arc<dyn StateSource>,
}

impl ThreadsOutside {
    pub fn on_this_mac() -> Self {
        Self {
            api: Url::parse(threads::GRAPH_BASE).expect("Threads API 주소"),
            state: Arc::new(RandomState),
        }
    }
}

/// 티스토리 연결이 닿는 바깥.
pub struct TistoryOutside {
    /// 티스토리 주소(`www.tistory.com`과 블로그 주소)
    pub hosts: tistory::Hosts,
    /// Ferry 전용 Chrome 창 띄우기
    pub login_window: Arc<dyn LoginWindow>,
    /// 티스토리 요청 하나를 기다리는 가장 긴 시간. 지나도 다시 보내지 않는다
    pub timeout: Duration,
}

impl TistoryOutside {
    /// 실제 티스토리 주소, 이 Mac의 `~/Library/Application Support/ferry/chrome-profile`에 둔 Ferry 전용 Chrome 프로필,
    /// 요청마다 30초.
    pub fn on_this_mac() -> Result<Self, ConfigError> {
        Ok(Self {
            hosts: tistory::Hosts::tistory(),
            login_window: Arc::new(
                ChromeLoginWindow::default_location().ok_or(ConfigError::NoConfigDir)?,
            ),
            timeout: Duration::from_secs(30),
        })
    }
}

pub struct Ferry {
    out: Outside,
    http: reqwest::Client,
    /// 티스토리 전용: 리다이렉트를 따라가지 않는다
    tistory_http: reqwest::Client,
}

impl Ferry {
    pub fn new(out: Outside) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(5))
            .user_agent(concat!("ferry/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("HTTP 클라이언트");
        Self {
            tistory_http: tistory::http_client(out.tistory.timeout),
            out,
            http,
        }
    }

    fn notion_with(&self, token: &str) -> Notion {
        Notion::new(self.http.clone(), self.out.notion.clone(), token)
    }

    fn threads(&self) -> Threads {
        Threads::new(self.http.clone(), self.out.threads.api.clone())
    }

    /// 키체인에 넣어 둔 연동 토큰으로 Notion에 닿는다.
    fn notion(&self) -> Result<Notion, Error> {
        match self.out.secrets.get(SecretKey::NotionToken)? {
            Some(token) => Ok(self.notion_with(&token)),
            None => Err(Error::NotionNotConnected),
        }
    }
}
