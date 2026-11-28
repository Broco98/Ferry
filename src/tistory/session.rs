//! 세션 확인: 해가 없는 요청인 카테고리 목록(`GET https://{blog}.tistory.com/manage/category.json`)으로
//! 세션이 살아 있는지 본다. 아무것도 만들거나 바꾸지 않는다.

use reqwest::Method;
use serde::de::IgnoredAny;

use super::{Tistory, TistoryError};

impl Tistory {
    /// 살아 있으면 `true`, 끊겼으면 `false`다. 끊긴 것인지 알 수 없으면(403, 5xx, 시간 초과 등) 에러다.
    pub async fn session_is_alive(&self, blog: &str) -> Result<bool, TistoryError> {
        let request = self.blog(Method::GET, blog, "manage/category.json")?;
        match self.send::<IgnoredAny>(request).await {
            Ok(_) => Ok(true),
            Err(TistoryError::SessionExpired) => Ok(false),
            Err(e) => Err(e),
        }
    }
}
