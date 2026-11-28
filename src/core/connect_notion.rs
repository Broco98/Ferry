//! Notion 연결: 터미널에서 받은 연동 토큰을 Notion에 확인하고, 이 컴퓨터의 키체인에 넣는다.
//! 토큰은 채팅을 거치지 않는다(MCP 도구로는 받지 않는다).

use super::{Error, Ferry};
use crate::{notion::NotionError, secrets::SecretKey};

#[derive(Debug)]
pub struct NotionConnection {
    /// 연동이 속한 워크스페이스 이름
    pub workspace_name: String,
}

impl Ferry {
    pub async fn connect_notion(&self, token: &str) -> Result<NotionConnection, Error> {
        let token = token.trim();
        if token.is_empty() {
            return Err(Error::EmptyNotionToken);
        }
        let me = self.notion_with(token).me().await.map_err(|e| match e {
            NotionError::Unauthorized => Error::InvalidNotionToken,
            e => e.into(),
        })?;
        self.out.secrets.set(SecretKey::NotionToken, token)?;
        Ok(NotionConnection {
            workspace_name: me.bot.workspace_name.unwrap_or_default(),
        })
    }
}
