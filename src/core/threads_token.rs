//! Threads 장기 토큰: 키체인에 넣는 모양과 갱신 규칙.
//!
//! 갱신 판단은 [`Ferry::threads_token`] 한 곳에만 둔다. 갱신은 도구가 돌 때 한다(명세 모듈 6):
//! Threads에 닿는 도구(Threads를 나를 때의 검사, 상태)는 이것을 불러 토큰을 얻고, Threads가 필요 없는 도구
//! (`prepare`, Threads에 이미 나른 글의 `carry`·`preview`)는 [`Ferry::renew_threads_token_if_due`]로 갱신 규칙만 돈다.

use std::fmt;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use super::{Error, Ferry};
use crate::secrets::SecretKey;

/// 발급(또는 마지막 갱신) 뒤 이만큼 지나야 갱신할 수 있다.
const RENEW_AFTER: TimeDelta = TimeDelta::hours(24);

/// 키체인의 [`SecretKey::Threads`] 항목 하나에 JSON으로 묶어 넣는 값.
#[derive(Serialize, Deserialize)]
pub(super) struct ThreadsKeys {
    pub app_id: String,
    pub app_secret: String,
    /// 장기 토큰
    pub access_token: String,
    pub user_id: String,
    /// 장기 토큰을 받은(또는 마지막으로 갱신한) 시각. 24시간 규칙의 기준이다.
    pub issued_at: DateTime<Utc>,
    /// 장기 토큰이 만료되는 시각. 받을 때 Threads가 알려 준 남은 시간으로 정한다.
    pub expires_at: DateTime<Utc>,
}

/// 살아 있는 Threads 토큰.
pub struct ThreadsToken {
    /// 만료 시각. 그 전에 Ferry가 돌면 알아서 갱신한다.
    pub expires_at: DateTime<Utc>,
    /// 이번에 갱신했는지
    pub renewed: bool,
    /// Threads 사용자 ID
    pub user_id: String,
    /// 장기 토큰. Threads에 올릴 때 쓴다
    pub(crate) access_token: String,
}

/// 토큰이 찍히지 않게 손으로 쓴다.
impl fmt::Debug for ThreadsToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThreadsToken")
            .field("expires_at", &self.expires_at)
            .field("renewed", &self.renewed)
            .field("user_id", &self.user_id)
            .finish_non_exhaustive()
    }
}

impl Ferry {
    /// 키체인의 Threads 토큰을 확인하고, 발급(또는 마지막 갱신) 뒤 24시간이 지났으면 갱신한다.
    ///
    /// - 24시간이 안 됐으면 그대로 돌려준다.
    /// - 24시간이 지났고 만료 전이면 갱신하고, 갱신한 시각을 새 발급 시각으로 키체인에 넣는다.
    /// - 만료됐으면 [`Error::ThreadsTokenExpired`]로 만료 시각과 다시 연결하라는 안내를 돌려준다.
    /// - 연결하지 않았으면 [`Error::ThreadsNotConnected`]다.
    pub async fn threads_token(&self) -> Result<ThreadsToken, Error> {
        let mut keys = self.threads_keys()?.ok_or(Error::ThreadsNotConnected)?;
        let now = self.out.clock.now();
        if now >= keys.expires_at {
            return Err(Error::ThreadsTokenExpired {
                expired_at: keys.expires_at,
            });
        }
        let renewed = now - keys.issued_at >= RENEW_AFTER;
        if renewed {
            let fresh = self
                .threads()
                .refresh_token(&keys.access_token)
                .await
                .map_err(|e| {
                    if e.is_invalid_token() {
                        Error::ThreadsTokenRejected
                    } else {
                        e.into()
                    }
                })?;
            keys.access_token = fresh.access_token;
            keys.issued_at = now;
            keys.expires_at = now + TimeDelta::seconds(fresh.expires_in);
            self.keep_threads_keys(&keys)?;
        }
        Ok(ThreadsToken {
            expires_at: keys.expires_at,
            renewed,
            user_id: keys.user_id,
            access_token: keys.access_token,
        })
    }

    /// 갱신 규칙만 돈다. Threads가 필요 없는 도구가 부르므로, 갱신하지 못해도(연결하지 않음, 만료, Threads에 닿지 못함 등)
    /// 그 도구를 막지 않는다. 그런 상태는 Threads를 나를 때의 검사와 `status`가 알린다.
    pub(super) async fn renew_threads_token_if_due(&self) {
        let _ = self.threads_token().await;
    }

    fn threads_keys(&self) -> Result<Option<ThreadsKeys>, Error> {
        match self.out.secrets.get(SecretKey::Threads)? {
            Some(json) => serde_json::from_str(&json)
                .map(Some)
                .map_err(|_| Error::ThreadsKeysUnreadable),
            None => Ok(None),
        }
    }

    pub(super) fn keep_threads_keys(&self, keys: &ThreadsKeys) -> Result<(), Error> {
        let json = serde_json::to_string(keys).expect("Threads 값을 JSON으로");
        self.out.secrets.set(SecretKey::Threads, &json)?;
        Ok(())
    }
}
