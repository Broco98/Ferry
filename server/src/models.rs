//! 도메인 타입.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

pub use crate::repositories::BlogId;

mod card;
mod image;
pub use card::{CardCursor, CardSort};
pub use image::{ImageFile, ImageFormat, ImageUser};

/// 블로그 이름과 블로그 소개. 첫 버전은 서버 설정(`.env`)에서 오고, 서버가 뜰 때마다 블로그에 다시 맞춘다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlogProfile {
    pub name: String,
    pub description: String,
}

/// 요청의 주인: 요청의 세션 쿠키가 가리키는 주인과 그 블로그.
/// 핸들러는 `routes::owner`의 추출기로 받는다.
#[derive(Debug, Clone)]
pub struct Owner {
    pub blog: BlogId,
    /// 이 요청을 보낸 기기의 세션
    pub session_id: Uuid,
}

/// 글의 상태. 글은 언제나 이 셋 중 하나에 있다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "post_state", rename_all = "lowercase")]
#[ts(export)]
pub enum PostState {
    /// 초안: 한 번도 발행하지 않은 글
    Draft,
    /// 공개: 독자가 발행본을 볼 수 있다
    Public,
    /// 비공개: 발행했다가 숨긴 글
    Private,
}
