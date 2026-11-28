//! 처음 쓰는 컴퓨터에서 할 일(연결과 준비)의 단계와 '지금 상태 → 다음 할 일' 판단.
//!
//! `status`, `guide`, `ferry setup`이 이 판단([`todo`])을 쓰고, 도구가 연결·준비 안 됨을 실패로 돌려줄 때는
//! [`Error`](super::Error)의 문구 끝에 그 단계의 안내([`Step::ask`])가 붙는다.
//!
//! 처음 쓰는 컴퓨터에서 할 일은 여섯 단계다. 번호는 [`Step::number`]와 [`HandWork::number`]가 갖는다.
//!
//! 1. Notion 연동과 Ferry 페이지 만들기(브라우저)
//! 2. `connect notion`
//! 3. `prepare`
//! 4. Meta 앱 만들기와 Threads Tester 등록(브라우저)
//! 5. `connect threads`
//! 6. `connect tistory`
//!
//! 1·4단계는 broco가 브라우저에서 손으로 하는 일이라 그것만 따로 확인할 수 없다. 이어지는 연결이 되면 끝난 것으로 본다.
//! 그래서 판단은 1·2단계를 [`Step::ConnectNotion`] 하나로, 4·5단계를 [`Step::ConnectThreads`] 하나로 본다.
//! 다른 컴퓨터에서는 연동, Ferry 페이지, Meta 앱, 글 DB가 이미 있으므로 연결 단계만 남는다.

use rmcp::schemars;
use serde::Serialize;

use super::{NotionStatus, PreparedStatus, Status, ThreadsStatus, TistoryStatus};

/// 연결이나 준비가 안 된 까닭. 도구의 실패 문구([`Error`](super::Error))와 남은 할 일의 까닭([`Todo::why`])이
/// 같이 쓴다. 같은 상태를 두 곳에서 따로 적지 않도록 문구는 여기에만 둔다.
pub(super) mod why {
    use chrono::{DateTime, Utc};

    use super::super::SpecMismatch;

    pub const NOTION_TOKEN_REJECTED: &str =
        "Notion이 저장된 연동 토큰을 받지 않았다. 토큰이 바뀌었거나 폐기됐을 수 있다.";
    pub const FERRY_PAGE_NOT_FOUND: &str =
        "Notion에서 Ferry 페이지를 찾지 못했다. 지워졌거나 Ferry 연동에 연결되지 않았다.";
    pub const THREADS_TOKEN_REJECTED: &str =
        "Threads가 저장된 토큰을 받지 않았다. 권한을 거뒀거나 토큰이 폐기됐을 수 있다.";
    pub const THREADS_KEYS_UNREADABLE: &str = "키체인의 Threads 값을 읽지 못했다.";

    pub fn threads_token_expired(expired_at: &DateTime<Utc>) -> String {
        format!(
            "Threads 토큰이 {}에 만료됐다. 만료된 토큰은 갱신할 수 없다.",
            expired_at.format("%Y-%m-%d %H:%M UTC")
        )
    }

    /// 글 DB가 규격과 다른 곳들(쉼표로 잇는다)
    pub fn mismatches(mismatches: &[SpecMismatch]) -> String {
        mismatches
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// 판단이 남은 할 일로 내놓는 단계. 순서대로 한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Notion 연동과 Ferry 페이지 만들기, 그리고 연동 토큰 넣기(1·2단계)
    ConnectNotion,
    /// Ferry 페이지 안에 글 DB를 규격대로 만들기(3단계)
    Prepare,
    /// Meta 앱 만들기와 Threads Tester 등록, 그리고 Threads 연결(4·5단계)
    ConnectThreads,
    /// Ferry 전용 Chrome 창에서 티스토리에 로그인하고 나를 블로그 고르기(6단계)
    ConnectTistory,
}

/// broco가 브라우저에서 손으로 하는 일(1·4단계). 연결 단계 바로 앞에 한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandWork {
    /// 처음 쓰는 컴퓨터에서 할 일 가운데 이 일의 단계 번호
    pub number: u8,
    pub title: &'static str,
    pub instructions: &'static [&'static str],
    /// 브라우저로 열 페이지
    pub pages: &'static [&'static str],
}

const NOTION_HAND_WORK: HandWork = HandWork {
    number: 1,
    title: "Notion 연동과 Ferry 페이지 만들기",
    instructions: &[
        "Notion 연동 관리 페이지에서 내부 연동을 하나 만든다. 권한은 읽기·고치기·만들기를 모두 켠다. 다른 컴퓨터에서 이미 만들었다면 그 연동을 그대로 쓴다.",
        "Notion에 빈 페이지 하나(Ferry 페이지)를 만들고, 페이지의 `•••` → 연결에서 그 연동을 연결한다. 이미 있다면 그대로 둔다.",
        "연동 페이지에서 내부 연동 토큰을 복사해 둔다.",
    ],
    pages: &["https://www.notion.so/profile/integrations"],
};

const THREADS_HAND_WORK: HandWork = HandWork {
    number: 4,
    title: "Meta 앱 만들기와 Threads Tester 등록",
    instructions: &[
        "Meta 개발자 페이지에서 'Access the Threads API' 사용 사례로 앱을 만든다. 다른 컴퓨터에서 이미 만들었다면 그 앱을 그대로 쓴다.",
        "앱 역할(App roles) → 역할(Roles)에서 본인을 Threads Tester로 초대하고, Threads 계정 설정의 웹사이트 권한에서 초대를 수락한다.",
        "앱의 Threads 설정에 HTTPS redirect 주소(예: 티스토리 블로그 주소)를 등록하고, Threads 앱 ID와 secret을 확인해 둔다.",
    ],
    pages: &["https://developers.facebook.com/apps/"],
};

impl Step {
    /// 단계 이름
    pub fn title(self) -> &'static str {
        match self {
            Self::ConnectNotion => "Notion 연결",
            Self::Prepare => "글 DB 준비",
            Self::ConnectThreads => "Threads 연결",
            Self::ConnectTistory => "티스토리 연결",
        }
    }

    /// 처음 쓰는 컴퓨터에서 할 일 가운데 이 단계의 번호. 앞에 손으로 하는 일이 있으면 그 일은 바로 앞 번호다.
    pub fn number(self) -> u8 {
        match self {
            Self::ConnectNotion => 2,
            Self::Prepare => 3,
            Self::ConnectThreads => 5,
            Self::ConnectTistory => 6,
        }
    }

    /// 비밀값이나 로그인이 필요해 터미널(`ferry setup`)에서 해야 하는 단계인지.
    pub fn in_terminal(self) -> bool {
        !matches!(self, Self::Prepare)
    }

    /// 연결 앞에 broco가 브라우저에서 손으로 하는 일.
    pub fn hand_work(self) -> Option<HandWork> {
        match self {
            Self::ConnectNotion => Some(NOTION_HAND_WORK),
            Self::ConnectThreads => Some(THREADS_HAND_WORK),
            Self::Prepare | Self::ConnectTistory => None,
        }
    }

    /// 이 단계를 하라는 안내 한 줄. 도구가 실패로 돌려주는 문구 끝에도 붙는다.
    pub fn ask(self) -> &'static str {
        match self {
            Self::ConnectNotion => "터미널에서 `ferry setup`을 실행해 Notion을 연결하라.",
            Self::Prepare => {
                "채팅에서 \"Ferry 준비해 줘\"라고 하거나, 터미널에서 `ferry setup`을 실행해 글 DB를 만들어라."
            }
            Self::ConnectThreads => "터미널에서 `ferry setup`을 실행해 Threads를 연결하라.",
            Self::ConnectTistory => {
                "터미널에서 `ferry setup`을 실행해 Ferry 전용 Chrome 창에서 티스토리에 로그인하라."
            }
        }
    }

    /// 하는 방법: 손으로 하는 일이 있으면 그것부터, 그다음 이 단계의 안내.
    fn how(self) -> String {
        let mut lines: Vec<String> = Vec::new();
        if let Some(work) = self.hand_work() {
            lines.push(format!("처음이면 먼저 {}:", work.title));
            lines.extend(work.instructions.iter().map(|l| format!("- {l}")));
        }
        lines.push(self.ask().to_owned());
        lines.extend(
            match self {
                Self::ConnectNotion | Self::ConnectThreads => {
                    Some("비밀값은 채팅으로 받지 않는다. 터미널에서만 넣고, 이 컴퓨터의 키체인에만 들어간다.")
                }
                Self::ConnectTistory => {
                    Some("카카오 비밀번호는 Ferry를 거치지 않는다. Chrome 창에 직접 넣는다.")
                }
                Self::Prepare => None,
            }
            .map(str::to_owned),
        );
        lines.join("\n")
    }
}

/// 남은 할 일 하나.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Todo {
    pub step: Step,
    /// 단계 이름
    pub title: String,
    /// 지금 상태에서 이 단계가 남은 까닭
    pub why: String,
    /// 하는 방법
    pub how: String,
    /// 비밀값이나 로그인이 필요해 터미널(`ferry setup`)에서 해야 하는지
    pub in_terminal: bool,
}

impl Todo {
    fn new(step: Step, why: impl Into<String>) -> Self {
        Self {
            step,
            title: step.title().to_owned(),
            why: why.into(),
            how: step.how(),
            in_terminal: step.in_terminal(),
        }
    }
}

/// '지금 상태 → 다음 할 일' 판단. 남은 할 일을 순서대로 돌려준다. 첫 번째가 다음 할 일이다.
/// 상태를 알 수 없는 것(서비스에 닿지 못함 등)은 할 일로 넣지 않는다.
pub(super) fn todo(
    notion: &NotionStatus,
    prepared: &PreparedStatus,
    threads: &ThreadsStatus,
    tistory: &TistoryStatus,
) -> Vec<Todo> {
    let notion = match notion {
        NotionStatus::NotConnected => Some("이 컴퓨터에 Notion 연동 토큰이 없다."),
        NotionStatus::TokenRejected => Some(why::NOTION_TOKEN_REJECTED),
        NotionStatus::FerryPageNotSet => Some("Ferry 페이지가 정해지지 않았다."),
        NotionStatus::FerryPageNotFound => Some(why::FERRY_PAGE_NOT_FOUND),
        NotionStatus::Connected { .. } | NotionStatus::Unknown { .. } => None,
    }
    .map(|why| Todo::new(Step::ConnectNotion, why));
    let prepared = match prepared {
        PreparedStatus::NotPrepared => Some(Todo::new(
            Step::Prepare,
            "Ferry 페이지 안에 글 DB가 아직 없다.",
        )),
        // 지워졌거나 종류가 바뀐 속성은 준비가 고치지 않는다. broco가 Notion에서 고친 뒤 다시 확인한다.
        PreparedStatus::Mismatched { mismatches } => Some(Todo {
            how: format!(
                "Notion에서 글 DB 속성을 규격대로 고친다. 지운 속성은 같은 이름과 종류로 되살리고, 바꾼 종류는 되돌린다.\n그다음 {}",
                Step::Prepare.ask()
            ),
            ..Todo::new(
                Step::Prepare,
                format!("글 DB가 규격과 다르다: {}.", why::mismatches(mismatches)),
            )
        }),
        PreparedStatus::NotionFirst | PreparedStatus::Ready | PreparedStatus::Unknown { .. } => {
            None
        }
    };
    let threads = match threads {
        ThreadsStatus::NotConnected => Some("이 컴퓨터에 Threads 토큰이 없다.".to_owned()),
        ThreadsStatus::Expired { expired_at } => Some(why::threads_token_expired(expired_at)),
        ThreadsStatus::TokenRejected => Some(why::THREADS_TOKEN_REJECTED.to_owned()),
        ThreadsStatus::Unreadable => Some(why::THREADS_KEYS_UNREADABLE.to_owned()),
        ThreadsStatus::Connected { .. } | ThreadsStatus::Unknown { .. } => None,
    }
    .map(|why| Todo::new(Step::ConnectThreads, why));
    let tistory = match tistory {
        TistoryStatus::NotConnected => {
            Some("이 컴퓨터에서 티스토리에 로그인하고 나를 블로그를 고르지 않았다.".to_owned())
        }
        TistoryStatus::Disconnected { blog_name } => Some(format!(
            "티스토리 로그인이 끊겼다({blog_name}.tistory.com). 끊긴 세션은 다시 로그인해야 한다."
        )),
        TistoryStatus::Connected { .. } | TistoryStatus::Unknown { .. } => None,
    }
    .map(|why| Todo::new(Step::ConnectTistory, why));
    [notion, prepared, threads, tistory]
        .into_iter()
        .flatten()
        .collect()
}

impl Status {
    /// 상태를 확인하지 못한 것과 그 이유. 판단은 이것을 할 일로 넣지 않으므로, 다 됐다고 단정하기 전에 본다.
    pub(super) fn unchecked(&self) -> Vec<String> {
        let mut unchecked = Vec::new();
        if let NotionStatus::Unknown { reason } = &self.notion {
            unchecked.push(format!("Notion 연결을 확인하지 못했다: {reason}"));
        }
        if let PreparedStatus::Unknown { reason } = &self.prepared {
            unchecked.push(format!("글 DB를 확인하지 못했다: {reason}"));
        }
        if let ThreadsStatus::Unknown { reason } = &self.threads {
            unchecked.push(format!("Threads 토큰을 확인하지 못했다: {reason}"));
        }
        if let TistoryStatus::Unknown { reason, .. } = &self.tistory {
            unchecked.push(format!("티스토리 로그인을 확인하지 못했다: {reason}"));
        }
        unchecked
    }
}
