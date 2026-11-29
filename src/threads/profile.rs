//! 내 프로필 읽기: `GET /v1.0/me?fields=id`. 토큰이 살아 있는지 해 없이 확인한다. 아무것도 만들거나 바꾸지 않는다.
//!
//! 출처: Meta Threads API 문서의 프로필 읽기(`GET /me?fields=id,username,…`, 권한은 `threads_basic`).
//! 토큰을 받지 않으면 다른 요청처럼 에러 코드 190으로 답한다.

use reqwest::Method;
use serde::de::IgnoredAny;

use super::{Threads, ThreadsError};

impl Threads {
    /// 이 토큰으로 내 Threads 사용자 ID를 읽는다. 토큰을 받지 않으면 [`ThreadsError::is_invalid_token`]인 에러다.
    pub async fn check_token(&self, access_token: &str) -> Result<(), ThreadsError> {
        let request = self
            .request(Method::GET, "v1.0/me")
            .query(&[("fields", "id"), ("access_token", access_token)]);
        self.send::<IgnoredAny>(request).await?;
        Ok(())
    }
}
