//! 도구가 실패로 돌려주는 것. 문구는 그대로 broco에게 보이므로 할 일을 함께 적는다.
//!
//! 연결이나 준비가 안 돼서 실패하면 문구 끝에 그 단계의 안내([`Step::ask`])를 붙인다. 안내는 모두 `ferry setup`으로 이끈다.
//! 도구마다 안내를 붙이지 않는다. 도구는 이 변형을 돌려주기만 하면 되고, MCP 껍데기는 이 문구를 그대로 내보낸다.

use chrono::{DateTime, Utc};

use super::{
    SpecMismatch, Step,
    step::why::{self, mismatches},
};
use crate::{
    config::ConfigError,
    notion::NotionError,
    notion::link::LinkError,
    secrets::SecretError,
    threads::{BadRedirectUri, ReturnedUrlError, ThreadsError},
    tistory::{LoginError, TistoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Notion이 연결되어 있지 않다. {}", Step::ConnectNotion.ask())]
    NotionNotConnected,
    #[error("{} {}", why::NOTION_TOKEN_REJECTED, Step::ConnectNotion.ask())]
    NotionTokenRejected,
    #[error(
        "Notion에서 글을 찾지 못했다. 링크가 맞는지, 글이 Ferry 연동에 연결된 페이지(Ferry 페이지) 안에 있는지 확인하라."
    )]
    PostNotFound,
    #[error(
        "Ferry 페이지가 정해지지 않았다. {} Ferry가 연동에 연결된 페이지에서 Ferry 페이지를 찾는다.",
        Step::ConnectNotion.ask()
    )]
    FerryPageNotSet,
    #[error(
        "{} Ferry 페이지를 연동에 연결한 뒤 {}",
        why::FERRY_PAGE_NOT_FOUND,
        Step::ConnectNotion.ask()
    )]
    FerryPageNotFound,
    #[error(
        "Ferry 페이지 링크가 아니다: {0}. Notion에서 Ferry 페이지를 열고 링크를 복사해 넣어라."
    )]
    NotAFerryPageLink(String),
    #[error(
        "Ferry 페이지 안에 DB가 여럿이라 어느 것이 글 DB인지 모른다. Ferry 페이지에는 글 DB만 둬라."
    )]
    SeveralDatabasesInFerryPage,
    #[error(
        "Ferry 페이지 안의 글 DB에서 규격 속성을 맞추지 못했다: {}. Notion에서 글 DB 속성의 이름과 종류를 규격대로 고친 뒤 {} 속성이 없기만 하다면 채팅에서 \"Ferry 준비해 줘\"라고 해도 된다.",
        mismatches(.0),
        Step::ConnectNotion.ask()
    )]
    PostsDbUnmatched(Vec<SpecMismatch>),
    #[error("글 DB가 아직 없다. {}", Step::Prepare.ask())]
    NotPrepared,
    #[error(
        "글 DB를 만드는 요청에 Notion이 제대로 답하지 않았다({0}). 글 DB가 생겼을 수 있다. 글 DB가 둘 생기지 않도록 다시 보내지 않았다. Notion에서 Ferry 페이지를 확인한 뒤 `prepare`를 다시 불러라. 생긴 글 DB가 있으면 그것을 찾아 이어서 맞춘다."
    )]
    PostsDbMayHaveBeenCreated(NotionError),
    #[error("Notion 연동 토큰이 비어 있다.")]
    EmptyNotionToken,
    #[error(
        "Notion이 이 연동 토큰을 받지 않았다. 토큰이 맞지 않다. Notion 연동 설정에서 내부 연동 토큰을 다시 복사하라."
    )]
    InvalidNotionToken,
    #[error("{0} {ask}", ask = Step::ConnectTistory.ask())]
    TistoryLogin(#[from] LoginError),
    #[error("티스토리가 연결되어 있지 않다. {}", Step::ConnectTistory.ask())]
    TistoryNotConnected,
    #[error(
        "티스토리가 방금 로그인한 세션을 받지 않았다. 로그인이 끝까지 되지 않았을 수 있다. {}",
        Step::ConnectTistory.ask()
    )]
    TistorySessionRejected,
    #[error(
        "로그인한 카카오 계정에 티스토리 블로그가 없다. 티스토리에서 블로그를 만든 뒤 {}",
        Step::ConnectTistory.ask()
    )]
    NoTistoryBlog,
    #[error(transparent)]
    Link(#[from] LinkError),
    #[error("{0}")]
    Notion(NotionError),
    #[error("{0}")]
    Tistory(#[from] TistoryError),
    #[error(transparent)]
    Threads(#[from] ThreadsError),
    #[error("Threads가 연결되어 있지 않다. {}", Step::ConnectThreads.ask())]
    ThreadsNotConnected,
    #[error(
        "{} {}",
        why::threads_token_expired(expired_at),
        Step::ConnectThreads.ask()
    )]
    ThreadsTokenExpired { expired_at: DateTime<Utc> },
    #[error("{} {}", why::THREADS_TOKEN_REJECTED, Step::ConnectThreads.ask())]
    ThreadsTokenRejected,
    #[error("{} {}", why::THREADS_KEYS_UNREADABLE, Step::ConnectThreads.ask())]
    ThreadsKeysUnreadable,
    #[error("Threads 앱 ID나 secret이 비어 있다.")]
    EmptyThreadsApp,
    #[error(transparent)]
    ThreadsRedirect(#[from] BadRedirectUri),
    #[error(transparent)]
    ThreadsReturnedUrl(#[from] ReturnedUrlError),
    #[error(
        "Threads가 code를 받지 않았다({0}). code는 1시간 안에 한 번만 쓸 수 있다. 인증 주소에서 다시 동의하고 새로 돌아온 주소를 붙여 넣어라."
    )]
    ThreadsCodeRejected(String),
    #[error(transparent)]
    Secrets(#[from] SecretError),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

impl Error {
    /// Notion이 찾지 못한 것(404)을 `missing`으로 바꾸는 `map_err` 인자. 그 밖의 Notion 실패는 그대로 바꾼다.
    pub(super) fn when_missing(missing: Error) -> impl FnOnce(NotionError) -> Error {
        move |e| match e {
            NotionError::NotFound => missing,
            e => e.into(),
        }
    }
}

impl From<NotionError> for Error {
    fn from(e: NotionError) -> Self {
        match e {
            NotionError::Unauthorized => Self::NotionTokenRejected,
            e => Self::Notion(e),
        }
    }
}
