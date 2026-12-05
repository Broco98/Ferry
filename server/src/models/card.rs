//! 영감 카드 목록.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::error::ApiError;

/// 카드 목록의 차례(`GET /api/cards?sort=`). 같은 때의 카드는 id로 가른다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardSort {
    /// 최근 만든 순(만든 때, id 내림차순). 기본
    #[default]
    CreatedDesc,
    /// 최근 고친 순(고친 때, id 내림차순)
    UpdatedDesc,
    /// 오래된 순(만든 때, id 오름차순)
    CreatedAsc,
}

/// 카드 목록의 커서: 앞 쪽의 마지막 카드. 그 카드 다음부터 받는다.
///
/// 글자로는 `<정렬 열의 시각(유닉스 마이크로초)>_<카드 id>`다(주소에 그대로 넣을 수 있다).
/// 관리 화면은 이 글자를 읽지 않고 받은 그대로 돌려보낸다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardCursor {
    /// 정렬 열의 값: 최근 고친 순이면 고친 때, 아니면 만든 때.
    pub at: DateTime<Utc>,
    pub id: Uuid,
}

impl fmt::Display for CardCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.at.timestamp_micros(), self.id)
    }
}

impl FromStr for CardCursor {
    type Err = ApiError;

    /// 읽지 못하면 `validation`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ApiError::validation(format!("읽지 못하는 커서: {s}"));
        let (micros, id) = s.split_once('_').ok_or_else(invalid)?;
        let at = micros
            .parse()
            .ok()
            .and_then(DateTime::from_timestamp_micros)
            .ok_or_else(invalid)?;
        let id = id.parse().map_err(|_| invalid())?;
        Ok(Self { at, id })
    }
}
