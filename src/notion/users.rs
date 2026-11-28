//! 토큰 확인: `GET /v1/users/me`.

use reqwest::Method;
use serde::Deserialize;

use super::{Notion, NotionError};

/// 토큰의 bot 사용자. 필요한 것만 읽는다.
#[derive(Debug, Deserialize)]
pub struct BotUser {
    #[serde(default)]
    pub bot: Bot,
}

#[derive(Debug, Default, Deserialize)]
pub struct Bot {
    pub workspace_name: Option<String>,
}

impl Notion {
    /// 토큰이 살아 있는지 확인한다. 연동에 권한이 하나라도 있으면 부를 수 있다.
    pub async fn me(&self) -> Result<BotUser, NotionError> {
        self.send(self.request(Method::GET, "v1/users/me")).await
    }
}
