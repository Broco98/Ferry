//! 티스토리에 나르기 전 글 본문 검사: 지원하지 않는 블록. `preview`와 `carry`가 같이 쓴다.

use super::Problem;
use crate::notion::{Converted, Unsupported};

/// 본문에서 걸린 것을 모두 모은다. 첫 번째에서 멈추지 않는다.
pub(super) fn body_problems(body: &Converted) -> Vec<Problem> {
    body.unsupported
        .iter()
        .cloned()
        .map(Problem::from)
        .collect()
}

impl From<Unsupported> for Problem {
    fn from(u: Unsupported) -> Self {
        Problem::UnsupportedBlock {
            block_type: u.kind,
            text: u.text,
            after: u.after,
            inside: u.inside,
        }
    }
}
