use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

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
    Internal,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ErrorDetail {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "unknown")]
    pub current: Option<Value>,
}

#[derive(Debug)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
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

    pub fn version_conflict(current: impl Serialize) -> Self {
        match serde_json::to_value(current) {
            Ok(current) => Self {
                current: Some(current),
                ..Self::new(ErrorCode::VersionConflict, "다른 기기가 먼저 고쳤다")
            },
            Err(e) => Self::internal(e),
        }
    }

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

#[derive(Debug)]
pub enum Edited<T> {
    Saved(T),
    Conflict(T),
}

impl<T> Edited<T> {
    pub fn into_result<U: From<T> + Serialize>(self) -> Result<U, ApiError> {
        match self {
            Self::Saved(saved) => Ok(saved.into()),
            Self::Conflict(current) => Err(ApiError::version_conflict(U::from(current))),
        }
    }
}
