//! 도메인 타입.

use uuid::Uuid;

pub use crate::repositories::BlogId;

/// 요청의 주인: 요청의 세션 쿠키가 가리키는 주인과 그 블로그.
/// 핸들러는 `routes::owner`의 추출기로 받는다.
#[derive(Debug, Clone)]
pub struct Owner {
    pub blog: BlogId,
    /// 이 요청을 보낸 기기의 세션
    pub session_id: Uuid,
}
