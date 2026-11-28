//! 티스토리 연결 상태: 해가 없는 요청(카테고리 목록)으로 세션이 살아 있는지 확인한다.
//! 세션이 끊겼어도 다시 받지 않는다(ADR 0012). 로그인 창을 띄울지는 부른 쪽이 정한다.

use super::{Error, Ferry};
use crate::{secrets::SecretKey, tistory::Tistory};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TistoryConnection {
    /// 이 컴퓨터에서 `ferry connect tistory`를 마치지 않았다(나를 블로그를 고르지 않았다).
    NotConnected,
    /// 끊김: 세션 쿠키가 없거나 티스토리가 받지 않는다. broco가 다시 로그인해야 한다.
    Disconnected { blog_name: String },
    /// 세션이 살아 있다.
    Connected { blog_name: String },
}

impl Ferry {
    /// 끊겼는지 알 수 없으면(403, 5xx, 시간 초과 등) 에러다. 403은 끊김으로 보지 않는다.
    pub async fn tistory_connection(&self) -> Result<TistoryConnection, Error> {
        let Some(blog_name) = self.out.config.load()?.tistory_blog_name else {
            return Ok(TistoryConnection::NotConnected);
        };
        let Some(session) = self.out.secrets.get(SecretKey::TistorySession)? else {
            return Ok(TistoryConnection::Disconnected { blog_name });
        };
        let alive = self
            .tistory_with(&session)
            .session_is_alive(&blog_name)
            .await?;
        Ok(if alive {
            TistoryConnection::Connected { blog_name }
        } else {
            TistoryConnection::Disconnected { blog_name }
        })
    }

    /// 세션 쿠키 값으로 티스토리에 닿는다.
    pub(super) fn tistory_with(&self, session: &str) -> Tistory {
        Tistory::new(
            self.tistory_http.clone(),
            self.out.tistory.hosts.clone(),
            session,
        )
    }
}
