//! 오류 형식. API는 `{ "error": { "code": "...", "message": "..." } }`로 답한다.
//!
//! - `services`와 `routes`는 `Result<T, ApiError>`를 돌려준다.
//! - 코드마다의 HTTP 상태와 응답 만들기는 `routes::error`에 있다(axum은 routes에서만 쓴다).
//! - 관리 화면은 `code`로 i18n 문구를 고른다(`frontend/src/i18n/ko.ts`의 `error`).

use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 오류 코드. 스펙 "API 공통"의 목록에 서버 안 오류(`internal`)를 더했다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorCode {
    Unauthorized,
    NotFound,
    Validation,
    VersionConflict,
    CategoryRequired,
    PostIsPublic,
    CategoryInUse,
    CategoryTooDeep,
    ImageTooLarge,
    ImageTypeNotAllowed,
    TooManyAttempts,
    /// 서버 안 오류(DB 등). 자세한 내용은 로그에만 남긴다.
    Internal,
}

/// 오류 응답 본문.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ErrorDetail {
    pub code: ErrorCode,
    /// 사람(개발자)이 읽는 짧은 설명. 화면 문구는 관리 화면이 `code`로 고른다.
    pub message: String,
}

#[derive(Debug)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self::new(ErrorCode::Unauthorized, "로그인이 필요하다")
    }

    pub fn not_found() -> Self {
        Self::new(ErrorCode::NotFound, "없다")
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Validation, message)
    }

    /// 서버 안 오류. 원인은 로그에 남기고, 응답에는 짧은 말만 준다.
    pub fn internal(cause: impl fmt::Display) -> Self {
        tracing::error!("서버 안 오류: {cause}");
        Self::new(ErrorCode::Internal, "서버 안에서 오류가 났다")
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        Self::internal(e)
    }
}
