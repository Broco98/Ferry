//! 나르기 전 검사: 아직 나르지 않은 도착지에 필요한 검사를 모두 하고 걸린 것을 모은다. 나르기 규칙의 하나다(ADR 0010).
//!
//! 도착지마다 Notion의 주소 칸이 채워져 있으면 이미 나른 것으로 보고 그 도착지는 검사하지 않는다(건너뛰기는 여기서만 정한다).
//! 칸을 읽을 수 없으면(글 DB 밖의 페이지, 규격과 다른 칸) 나르지 않은 것으로 본다. 글이나 글 DB에서 걸렸어도
//! 다른 검사를 건너뛰지 않는다.
//!
//! 걸린 것은 이 차례로 모은다.
//! 1. 글과 글 DB
//! 2. Threads: 소개 문구, 연결과 토큰([`Ferry::check_threads`])
//! 3. 티스토리: 본문, 연결과 세션, 카테고리([`Ferry::check_tistory`])
//!
//! Threads에 이미 나른 글이어도 Threads 토큰 갱신 규칙은 돈다. 갱신하지 못해도 막지 않는다.
//!
//! `carry`와 `preview`가 이 검사를 같이 쓴다. 다른 것은 하나뿐이다: 티스토리 세션이 끊겼으면 `carry`만 Ferry 전용
//! Chrome 창을 띄운다. 어느 쪽도 이 검사에서 아무것도 올리지 않는다(읽기 요청과 그림 내려받기만 한다).
//!
//! 연결하지 않았거나 끊긴 것도 걸린 것으로 모은다. 글 자체를 읽을 수 없거나(Notion 미연결, 글 DB 없음 등)
//! 확인하지 못했을 때(서비스에 닿지 못함 등)만 [`Error`]다.

use super::{Error, Ferry, Problem, ThreadsToken, carry_tistory::TistoryPending, post::Post};
use crate::notion::Notion;

/// 검사를 부른 도구.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Caller {
    /// `carry`: 티스토리 세션이 끊겼으면 Ferry 전용 Chrome 창을 띄운다
    Carry,
    /// `preview`: 창을 띄우지 않는다
    Preview,
}

/// 나르기 전 검사 결과.
pub(super) struct Checked {
    /// 걸린 것. 하나라도 있으면 아무 도착지에도 올리지 않는다
    pub problems: Vec<Problem>,
    /// 티스토리 세션이 끊겨 Ferry 전용 Chrome 창을 띄웠다
    pub login_window_opened: bool,
    pub tistory: Destination<TistoryPending>,
    /// 아직 나르지 않았으면, 연결과 토큰 검사를 지났을 때 살아 있는 토큰
    pub threads: Destination<Option<ThreadsToken>>,
}

/// 도착지 하나의 검사 결과.
pub(super) enum Destination<T> {
    /// 이미 나른 도착지라 검사하지 않았다: Notion에 적힌 나른 글 주소
    AlreadyCarried(String),
    /// 아직 나르지 않아 검사했다
    Pending(T),
}

/// 도착지 하나를 어떻게 할지. 검사를 지났을 때만 생긴다.
pub(super) enum Plan<T> {
    /// 이미 나른 도착지라 건너뛴다: Notion에 적힌 나른 글 주소
    Skip(String),
    /// 나른다
    Carry(T),
}

impl<T> Destination<T> {
    /// 이 도착지를 어떻게 할지. 아직 나르지 않았는데 `ready`가 없다고 하면(검사에서 걸렸으면) 없다.
    pub fn plan<U>(self, ready: impl FnOnce(T) -> Option<U>) -> Option<Plan<U>> {
        match self {
            Self::AlreadyCarried(url) => Some(Plan::Skip(url)),
            Self::Pending(checked) => ready(checked).map(Plan::Carry),
        }
    }
}

impl Ferry {
    pub(super) async fn check_before_carrying(
        &self,
        notion: &Notion,
        post: &Post,
        caller: Caller,
    ) -> Result<Checked, Error> {
        let mut problems = post.problems.clone();

        let threads = match &post.threads_url {
            Some(url) => {
                self.renew_threads_token_if_due().await;
                Destination::AlreadyCarried(url.clone())
            }
            None => {
                problems.extend(post.intro_problem.clone());
                Destination::Pending(match self.check_threads().await? {
                    Ok(token) => Some(token),
                    Err(problem) => {
                        problems.push(problem);
                        None
                    }
                })
            }
        };

        let mut login_window_opened = false;
        let tistory = match &post.tistory_url {
            Some(url) => Destination::AlreadyCarried(url.clone()),
            None => {
                let checked = self.check_tistory(notion, post, caller).await?;
                problems.extend(checked.problems);
                login_window_opened = checked.login_window_opened;
                Destination::Pending(checked.pending)
            }
        };

        Ok(Checked {
            problems,
            login_window_opened,
            tistory,
            threads,
        })
    }
}
