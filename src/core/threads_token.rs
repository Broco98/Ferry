//! Threads 장기 토큰: 키체인에 넣는 모양과 갱신 규칙.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{Error, Ferry};
use crate::secrets::SecretKey;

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

impl Ferry {
    pub(super) fn keep_threads_keys(&self, keys: &ThreadsKeys) -> Result<(), Error> {
        let json = serde_json::to_string(keys).expect("Threads 값을 JSON으로");
        self.out.secrets.set(SecretKey::Threads, &json)?;
        Ok(())
    }
}
