//! 소개 문구 검사: 비어 있지 않고 Threads 한도 안인지 본다. `preview`와 `carry`가 이 함수 하나를 쓴다.
//!
//! 글자 수는 Threads가 한글·이모지를 실제로 어떻게 세는지 확인할 때까지(#6) 글자(grapheme) 단위로 센다.
//! 확인한 뒤에는 [`intro_length`]만 고친다.

use unicode_segmentation::UnicodeSegmentation;

use super::Problem;

/// Threads 본문 한도
pub const INTRO_LIMIT: usize = 500;

/// 소개 문구에 걸린 것. 걸린 것이 없으면 `None`이다.
pub(crate) fn intro_problem(intro: &str) -> Option<Problem> {
    if intro.trim().is_empty() {
        return Some(Problem::IntroEmpty);
    }
    let length = intro_length(intro);
    (length > INTRO_LIMIT).then_some(Problem::IntroTooLong {
        length,
        limit: INTRO_LIMIT,
    })
}

fn intro_length(intro: &str) -> usize {
    intro.graphemes(true).count()
}
