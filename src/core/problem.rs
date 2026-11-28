//! 나르기 전 검사에서 걸린 것. 첫 번째에서 멈추지 않고 모두 모아 돌려준다.

use rmcp::schemars;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// 규격이 지원하지 않는 블록
    UnsupportedBlock {
        /// Notion 블록 종류(예: `to_do`)
        block_type: String,
    },
}
