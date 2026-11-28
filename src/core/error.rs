//! 도구가 실패로 돌려주는 것. 문구는 그대로 broco에게 보이므로 할 일을 함께 적는다.

use crate::{notion::NotionError, notion::link::LinkError, secrets::SecretError};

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
    #[error(transparent)]
    Link(#[from] LinkError),
    #[error("{0}")]
    Notion(NotionError),
    #[error(transparent)]
    Secrets(#[from] SecretError),
}

impl From<NotionError> for Error {
    fn from(e: NotionError) -> Self {
        match e {
            NotionError::Unauthorized => Self::NotionTokenRejected,
            e => Self::Notion(e),
        }
    }
}
