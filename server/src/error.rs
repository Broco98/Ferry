//! 오류 형식. API는 `{ "error": { "code": "...", "message": "..." } }`로 답한다.
//!
//! - `services`와 `routes`는 `Result<T, ApiError>`를 돌려준다.
//! - 코드마다의 HTTP 상태와 응답 만들기는 `routes::error`에 있다(axum은 routes에서만 쓴다).
//! - 관리 화면은 `code`로 i18n 문구를 고른다(`frontend/src/i18n/ko.ts`의 `error`).
//! - 409 `version_conflict`는 `error.current`에 서버의 지금 내용(카드나 글, 그 API 응답과 같은 모양)을 싣는다([`Edited`]).

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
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
    /// `version_conflict`일 때만: 서버의 지금 내용. 그 자원을 읽을 때의 응답과 같은 모양이다(카드면 `Card`, 글이면 `Post`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "unknown")]
    pub current: Option<Value>,
}

#[derive(Debug)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    /// 응답의 `error.current`. [`ApiError::version_conflict`]만 채운다.
    pub current: Option<Value>,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            current: None,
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

    /// 409 `version_conflict`: 마지막으로 받은 `version`이 서버의 것과 달라 고치지 않았다.
    /// `current`는 서버의 지금 내용이고, 그 자원의 API 응답 타입으로 준다.
    pub fn version_conflict(current: impl Serialize) -> Self {
        match serde_json::to_value(current) {
            Ok(current) => Self {
                current: Some(current),
                ..Self::new(ErrorCode::VersionConflict, "다른 기기가 먼저 고쳤다")
            },
            Err(e) => Self::internal(e),
        }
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

/// 마지막으로 받은 `version`으로 고치려 한 결과(낙관적 동시성 제어). 영감 카드와 글이 같이 쓴다.
///
/// 서비스는 지금 것을 잠그고 `version`을 견주어 이것을 돌려주고, 라우트는 [`Edited::into_result`]로
/// 응답(`200`)이나 409 `version_conflict`(지금 것을 실어서)로 바꾼다.
#[derive(Debug)]
pub enum Edited<T> {
    /// 고쳤다. `version`이 올랐다.
    Saved(T),
    /// 그 사이 다른 기기가 먼저 고쳐 `version`이 달랐다. 고치지 않았다. 서버의 지금 것이다.
    Conflict(T),
}

impl<T> Edited<T> {
    /// 고쳤으면 API 응답 타입 `U`로, 충돌이면 지금 것을 `U`로 실은 409 `version_conflict`로.
    pub fn into_result<U: From<T> + Serialize>(self) -> Result<U, ApiError> {
        match self {
            Self::Saved(saved) => Ok(saved.into()),
            Self::Conflict(current) => Err(ApiError::version_conflict(U::from(current))),
        }
    }
}
