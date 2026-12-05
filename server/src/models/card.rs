//! 영감 카드 목록.

use serde::Deserialize;
use ts_rs::TS;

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
