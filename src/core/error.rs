//! 도구가 실패로 돌려주는 것. 문구는 그대로 broco에게 보이므로 할 일을 함께 적는다.

use chrono::{DateTime, Utc};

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
    #[error(
        "Notion이 연결되어 있지 않다. 터미널에서 `ferry connect notion`을 실행해 연동 토큰을 넣어라."
    )]
    NotionNotConnected,
    #[error(
        "Notion이 저장된 연동 토큰을 받지 않았다. 토큰이 바뀌었거나 폐기됐을 수 있다. 터미널에서 `ferry connect notion`을 다시 실행하라."
    )]
    NotionTokenRejected,
    #[error(
        "Notion에서 글을 찾지 못했다. 링크가 맞는지, 글이 Ferry 연동에 연결된 페이지(Ferry 페이지) 안에 있는지 확인하라."
    )]
    PostNotFound,
    #[error("Notion 연동 토큰이 비어 있다.")]
    EmptyNotionToken,
    #[error(
        "Notion이 이 연동 토큰을 받지 않았다. 토큰이 맞지 않다. Notion 연동 설정에서 내부 연동 토큰을 다시 복사하라."
    )]
    InvalidNotionToken,
    #[error("{0} 터미널에서 `ferry connect tistory`를 다시 실행하라.")]
    TistoryLogin(#[from] LoginError),
    #[error(
        "티스토리가 방금 로그인한 세션을 받지 않았다. 로그인이 끝까지 되지 않았을 수 있다. 터미널에서 `ferry connect tistory`를 다시 실행하라."
    )]
    TistorySessionRejected,
    #[error(
        "로그인한 카카오 계정에 티스토리 블로그가 없다. 티스토리에서 블로그를 만든 뒤 `ferry connect tistory`를 다시 실행하라."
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
    #[error(
        "Threads가 연결되어 있지 않다. 터미널에서 `ferry connect threads`를 실행해 Threads 앱을 연결하라."
    )]
    ThreadsNotConnected,
    #[error(
        "Threads 토큰이 {}에 만료됐다. 만료된 토큰은 갱신할 수 없다. 터미널에서 `ferry connect threads`를 다시 실행하라.",
        expired_at.format("%Y-%m-%d %H:%M UTC")
    )]
    ThreadsTokenExpired { expired_at: DateTime<Utc> },
    #[error(
        "Threads가 저장된 토큰을 받지 않았다. 권한을 거뒀거나 토큰이 폐기됐을 수 있다. 터미널에서 `ferry connect threads`를 다시 실행하라."
    )]
    ThreadsTokenRejected,
    #[error(
        "키체인의 Threads 값을 읽지 못했다. 터미널에서 `ferry connect threads`를 다시 실행하라."
    )]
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

impl From<NotionError> for Error {
    fn from(e: NotionError) -> Self {
        match e {
            NotionError::Unauthorized => Self::NotionTokenRejected,
            e => Self::Notion(e),
        }
    }
}
