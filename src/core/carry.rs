//! `carry(글 링크)`: 글 하나를 도착지에 나른다. 나르기 규칙은 모두 여기 있다(ADR 0010).
//!
//! 1. 글을 읽고, 글이 글 DB에 있는지와 글 DB가 규격에 맞는지 본다. 나르기 기록(주소 칸)도 읽는다.
//! 2. 아직 나르지 않은 도착지에 필요한 검사를 모두 하고 걸린 것을 모은다([`Ferry::check_before_carrying`]).
//!    하나라도 걸리면 아무 도착지에도 올리지 않는다. 연결하지 않았거나 끊긴 것도 걸린 것으로 함께 돌려준다.
//!    - Threads: 소개 문구, 연결과 토큰(필요하면 이때 갱신한다)
//!    - 티스토리: 본문(블록, 그림 형식), 연결과 세션, 카테고리. 세션이 끊겼으면 Ferry 전용 Chrome 창을 띄운다
//! 3. 티스토리에 나른다(`carry_tistory`). 이미 나른 글이면 건너뛴다. 같은 제목의 글이 있으면 올리지 않는다.
//!    그림은 이때 내려받아 실제 형식을 보고 올린다(`carry_images`). 받지 않는 형식이면 아무것도 올리지 않고
//!    2의 검사에서 걸린 것처럼 돌려준다.
//! 4. Threads에 나른다(`carry_threads`). 이미 나른 글이면 건너뛰고, 붙일 티스토리 주소가 없으면 하지 않는다.
//! 5. 나르면 곧바로 나른 글 주소를 Notion에 적는다([`Ferry::record_carried`]).
//!
//! 글 자체를 읽을 수 없으면(Notion 미연결, Ferry 페이지 없음, 글 DB 없음 등) 결과가 아니라 그 상태의 [`Error`]로 돌려준다.
//! 할 일 안내는 그 에러가 맡는다.

use rmcp::schemars;
use serde::Serialize;

use super::{
    Error, Ferry, Problem,
    check::{Caller, Checked, Plan},
    post::Post,
    spec::{Found, SpecProperty, mismatch},
};
use crate::notion::{Notion, PropertyValue, link};

/// 티스토리에 나르지 못해 Threads를 하지 않을 때의 이유.
const THREADS_NEEDS_TISTORY: &str = "티스토리에 나르지 못해 Threads에 붙일 티스토리 링크가 없다. 티스토리에 나른 뒤 다시 부탁하면 Threads에 나른다.";

/// `carry`의 결과.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Carried {
    /// 나르기 전 검사에서 걸린 것. 하나라도 있으면 아무 도착지에도 올리지 않았고, 도착지별 결과는 없다.
    pub problems: Vec<Problem>,
    /// 티스토리 결과. 검사에서 걸렸으면 없다.
    pub tistory: Option<Outcome>,
    /// Threads 결과. 검사에서 걸렸으면 없다.
    pub threads: Option<Outcome>,
    /// 티스토리 로그인이 끊겨 Ferry 전용 Chrome 창을 띄웠다. broco가 그 창에서 로그인한 뒤 다시 부탁하면 이어서 나른다.
    pub login_window_opened: bool,
}

/// 도착지 하나의 결과.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Outcome {
    /// 이번에 나름.
    Carried {
        /// 나른 글 주소. 올렸지만 주소를 얻지 못했으면 없다(이유는 `not_recorded`).
        url: Option<String>,
        /// Notion 나르기 기록에 주소를 적지 못했으면 그 이유와 할 일. 이때 다시 부탁하면 한 번 더 올라가므로,
        /// broco가 주소를 Notion에 손으로 적어야 한다.
        #[serde(skip_serializing_if = "Option::is_none")]
        not_recorded: Option<String>,
    },
    /// 이미 나른 도착지라 건너뜀(Notion의 주소 칸이 채워져 있다). 요청을 보내지 않았다.
    Skipped {
        /// Notion에 적혀 있는 나른 글 주소
        url: String,
    },
    /// 실패. 다시 부탁하면 다시 시도한다.
    Failed { reason: String },
    /// 앞 도착지가 실패해서 하지 않음.
    NotAttempted { reason: String },
}

impl Outcome {
    /// 이 도착지에 나른 글 주소(이번에 나른 것이든, 이미 나른 것이든).
    fn url(&self) -> Option<&str> {
        match self {
            Self::Carried { url, .. } => url.as_deref(),
            Self::Skipped { url } => Some(url),
            Self::Failed { .. } | Self::NotAttempted { .. } => None,
        }
    }
}

impl Carried {
    /// 검사에서 걸려 아무것도 올리지 않았다.
    fn stopped(problems: Vec<Problem>, login_window_opened: bool) -> Self {
        Self {
            problems,
            tistory: None,
            threads: None,
            login_window_opened,
        }
    }
}

impl Ferry {
    pub async fn carry(&self, post_link: &str) -> Result<Carried, Error> {
        let page_id = link::page_id(post_link)?;
        let notion = self.notion()?;
        let mut post = self.read_post(&notion, &page_id).await?;

        let Checked {
            problems,
            login_window_opened,
            tistory,
            threads,
        } = self
            .check_before_carrying(&notion, &post, Caller::Carry)
            .await?;
        let tistory = tistory.plan(|pending| Some((pending.target?, pending.body)));
        let threads = threads.plan(|token| token);
        let (true, Some(tistory), Some(threads)) = (problems.is_empty(), tistory, threads) else {
            return Ok(Carried::stopped(problems, login_window_opened));
        };

        let tistory = match tistory {
            Plan::Skip(url) => Outcome::Skipped { url },
            // 내려받은 그림의 실제 형식에서 걸리면 아무 도착지에도 올리지 않은 것이므로 검사에서 걸린 것으로 돌려준다.
            Plan::Carry((target, body)) => {
                match self
                    .carry_to_tistory(&notion, &mut post, target, body)
                    .await
                {
                    Ok(outcome) => outcome,
                    Err(problems) => return Ok(Carried::stopped(problems, false)),
                }
            }
        };

        let threads = match (threads, tistory.url()) {
            (Plan::Skip(url), _) => Outcome::Skipped { url },
            (Plan::Carry(token), Some(link)) => {
                let text = post.intro.clone().unwrap_or_default();
                self.carry_to_threads(&notion, &mut post, &token, &text, link)
                    .await
            }
            (Plan::Carry(_), None) => Outcome::NotAttempted {
                reason: THREADS_NEEDS_TISTORY.into(),
            },
        };

        Ok(Carried {
            problems: Vec::new(),
            tistory: Some(tistory),
            threads: Some(threads),
            login_window_opened: false,
        })
    }

    /// 나른 글 주소를 그 도착지의 칸(`destination`)에 적는다. 나른 날짜가 비어 있으면 오늘 날짜를
    /// 같은 요청에 같이 적고, 이미 있으면 건드리지 않는다.
    pub(super) async fn record_carried(
        &self,
        notion: &Notion,
        post: &mut Post,
        destination: SpecProperty,
        url: &str,
    ) -> Result<(), Error> {
        let id = |spec: SpecProperty| {
            spec.id_in(&post.ids).ok_or_else(|| {
                Error::PostsDbUnmatched(mismatch(spec, &Found::Absent).into_iter().collect())
            })
        };
        let mut values = vec![(id(destination)?, PropertyValue::Url(url.to_owned()))];
        if !post.carried_on {
            values.push((
                id(SpecProperty::CarriedOn)?,
                PropertyValue::Date(self.out.clock.today()),
            ));
        }
        notion.set_properties(&post.page_id, &values).await?;
        post.carried_on = true;
        Ok(())
    }
}
