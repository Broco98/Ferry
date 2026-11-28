//! `status()`: Notion·티스토리·Threads 연결 상태, Threads 토큰 만료일, 준비 상태를 모으고,
//! 남은 할 일을 판단([`step::todo`](super::step))에 맡긴다.
//!
//! 상태는 이미 있는 확인을 그대로 쓴다: Threads는 [`Ferry::threads_token`](토큰이 필요하면 이때 갱신한다),
//! 티스토리는 [`Ferry::tistory_connection`], Notion과 준비는 키체인의 연동 토큰, 설정 파일, 글 DB 찾기(`posts_db`)다.
//! 어느 서비스에 닿지 못하면 그 서비스만 '알 수 없음'으로 두고 나머지는 계속 본다.

use chrono::{DateTime, Utc};
use rmcp::schemars;
use serde::Serialize;

use super::{
    Error, Ferry, SpecMismatch, TistoryConnection, posts_db,
    spec::{Lookup, find_spec_properties, mismatch},
    step::{self, Todo},
};
use crate::{
    config::Config,
    notion::{Notion, NotionError},
    secrets::SecretKey,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Status {
    pub notion: NotionStatus,
    /// 준비(글 DB) 상태
    pub prepared: PreparedStatus,
    pub threads: ThreadsStatus,
    pub tistory: TistoryStatus,
    /// 남은 할 일(순서대로). 비어 있으면 할 일이 없다. 끊긴 연결은 터미널(`ferry setup`)에서 할 일로 나온다
    pub todo: Vec<Todo>,
}

/// Notion 연결 상태.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum NotionStatus {
    /// 이 컴퓨터의 키체인에 Notion 연동 토큰이 없다
    NotConnected,
    /// Notion이 저장된 연동 토큰을 받지 않는다(바뀌었거나 폐기됐다)
    TokenRejected,
    /// 연동 토큰은 맞지만 Ferry 페이지가 정해지지 않았다
    FerryPageNotSet,
    /// Ferry 페이지를 Notion에서 찾지 못했다(지워졌거나 연동에 연결되지 않았다)
    FerryPageNotFound,
    /// 연결됐고 Ferry 페이지도 있다
    Connected {
        /// Ferry 페이지 제목
        ferry_page: String,
    },
    /// Notion에 닿지 못해 알 수 없다
    Unknown { reason: String },
}

/// 준비(글 DB) 상태.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PreparedStatus {
    /// Notion을 연결하고 Ferry 페이지를 정해야 볼 수 있다
    NotionFirst,
    /// Ferry 페이지 안에 글 DB가 아직 없다
    NotPrepared,
    /// 글 DB가 규격과 다르다. broco가 Notion에서 고친다
    Mismatched { mismatches: Vec<SpecMismatch> },
    /// 글 DB가 규격대로 있다
    Ready,
    /// Notion에 닿지 못해 알 수 없다
    Unknown { reason: String },
}

/// Threads 연결 상태.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ThreadsStatus {
    /// 이 컴퓨터의 키체인에 Threads 토큰이 없다
    NotConnected,
    /// 토큰이 살아 있다. 만료 전에 Ferry가 돌면 알아서 갱신한다
    Connected {
        /// 토큰 만료 시각(UTC)
        expires_at: DateTime<Utc>,
    },
    /// 토큰이 만료됐다. 갱신할 수 없어 다시 연결해야 한다
    Expired {
        /// 만료된 시각(UTC)
        expired_at: DateTime<Utc>,
    },
    /// Threads가 저장된 토큰을 받지 않는다(권한을 거뒀거나 폐기됐다)
    TokenRejected,
    /// 키체인의 Threads 값을 읽지 못한다
    Unreadable,
    /// Threads에 닿지 못해 알 수 없다(토큰을 갱신하려다 실패했다)
    Unknown { reason: String },
}

/// 티스토리 연결 상태.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TistoryStatus {
    /// 이 컴퓨터에서 티스토리에 로그인하고 나를 블로그를 고르지 않았다
    NotConnected,
    /// 로그인이 끊겼다. 세션 쿠키가 없거나 티스토리가 받지 않는다
    Disconnected {
        /// 나를 블로그 이름(`{이름}.tistory.com`)
        blog_name: String,
    },
    /// 세션이 살아 있다
    Connected { blog_name: String },
    /// 티스토리가 이상하게 답해 끊겼는지 알 수 없다
    Unknown { blog_name: String, reason: String },
}

impl Ferry {
    pub async fn status(&self) -> Result<Status, Error> {
        let (notion, prepared) = self.notion_status().await?;
        let threads = self.threads_status().await?;
        let tistory = self.tistory_status().await?;
        let todo = step::todo(&notion, &prepared, &threads, &tistory);
        Ok(Status {
            notion,
            prepared,
            threads,
            tistory,
            todo,
        })
    }

    /// Notion 연결과 준비 상태. 준비 상태는 Notion이 연결되고 Ferry 페이지가 있어야 볼 수 있다.
    async fn notion_status(&self) -> Result<(NotionStatus, PreparedStatus), Error> {
        let Some(token) = self.out.secrets.get(SecretKey::NotionToken)? else {
            return Ok((NotionStatus::NotConnected, PreparedStatus::NotionFirst));
        };
        let notion = self.notion_with(&token);
        let config = self.out.config.load()?;
        let Some(ferry_page_id) = &config.ferry_page_id else {
            // 연동 토큰이 맞는지만 본다.
            let status = match notion.me().await {
                Ok(_) => NotionStatus::FerryPageNotSet,
                Err(e) => notion_failure(e),
            };
            return Ok((status, PreparedStatus::NotionFirst));
        };
        let page = match notion.page(ferry_page_id).await {
            Ok(page) if !page.in_trash => page,
            Ok(_) | Err(NotionError::NotFound) => {
                return Ok((NotionStatus::FerryPageNotFound, PreparedStatus::NotionFirst));
            }
            Err(e) => return Ok((notion_failure(e), PreparedStatus::NotionFirst)),
        };
        let prepared = prepared_status(&notion, &config).await;
        Ok((
            NotionStatus::Connected {
                ferry_page: page.title(),
            },
            prepared,
        ))
    }

    async fn threads_status(&self) -> Result<ThreadsStatus, Error> {
        Ok(match self.threads_token().await {
            Ok(token) => ThreadsStatus::Connected {
                expires_at: token.expires_at,
            },
            Err(Error::ThreadsNotConnected) => ThreadsStatus::NotConnected,
            Err(Error::ThreadsTokenExpired { expired_at }) => ThreadsStatus::Expired { expired_at },
            Err(Error::ThreadsTokenRejected) => ThreadsStatus::TokenRejected,
            Err(Error::ThreadsKeysUnreadable) => ThreadsStatus::Unreadable,
            Err(e @ (Error::Secrets(_) | Error::Config(_))) => return Err(e),
            Err(e) => ThreadsStatus::Unknown {
                reason: e.to_string(),
            },
        })
    }

    async fn tistory_status(&self) -> Result<TistoryStatus, Error> {
        Ok(match self.tistory_connection().await {
            Ok(TistoryConnection::NotConnected) => TistoryStatus::NotConnected,
            Ok(TistoryConnection::Disconnected { blog_name }) => {
                TistoryStatus::Disconnected { blog_name }
            }
            Ok(TistoryConnection::Connected { blog_name }) => {
                TistoryStatus::Connected { blog_name }
            }
            Err(e @ (Error::Secrets(_) | Error::Config(_))) => return Err(e),
            Err(e) => TistoryStatus::Unknown {
                blog_name: self
                    .out
                    .config
                    .load()?
                    .tistory_blog_name
                    .unwrap_or_default(),
                reason: e.to_string(),
            },
        })
    }
}

fn notion_failure(e: NotionError) -> NotionStatus {
    match e {
        NotionError::Unauthorized => NotionStatus::TokenRejected,
        e => NotionStatus::Unknown {
            reason: Error::from(e).to_string(),
        },
    }
}

/// 설정에 둔 글 DB를 Notion에서 읽어 규격과 맞는지 본다. 속성은 설정의 대응표에 있는 ID로만 찾는다.
async fn prepared_status(notion: &Notion, config: &Config) -> PreparedStatus {
    let Some(ids) = &config.post_property_ids else {
        return PreparedStatus::NotPrepared;
    };
    match posts_db::stored(notion, config).await {
        Ok(None) => PreparedStatus::NotPrepared,
        Ok(Some(db)) => {
            let mismatches: Vec<_> =
                find_spec_properties(&db.data_source.properties, ids, Lookup::ById)
                    .iter()
                    .filter_map(|(spec, found)| mismatch(*spec, found))
                    .collect();
            if mismatches.is_empty() {
                PreparedStatus::Ready
            } else {
                PreparedStatus::Mismatched { mismatches }
            }
        }
        Err(e) => PreparedStatus::Unknown {
            reason: e.to_string(),
        },
    }
}
