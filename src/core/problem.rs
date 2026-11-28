//! 나르기 전 검사에서 걸린 것. 첫 번째에서 멈추지 않고 모두 모아 돌려준다.

use rmcp::schemars;
use serde::Serialize;

use super::SpecMismatch;

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// 글이 글 DB에 없다. 글 DB 밖의 페이지는 나르지 않는다
    NotInPostsDb,
    /// 글 DB가 규격과 다르다. broco가 Notion에서 고친다(`prepare`는 고치지 않는다)
    PostsDbMismatch { mismatch: SpecMismatch },
    /// 소개 문구가 비어 있다. Threads 본문이 된다
    IntroEmpty,
    /// 소개 문구가 Threads 한도를 넘는다. 글자(grapheme) 단위로 센다
    IntroTooLong { length: usize, limit: usize },

    /// 규격이 지원하지 않는 블록
    UnsupportedBlock {
        /// Notion 블록 종류(예: `to_do`)
        block_type: String,
    },
}
