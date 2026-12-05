use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::error::{ApiError, ErrorBody, ErrorCode, ErrorDetail};

fn status(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::Unauthorized => StatusCode::UNAUTHORIZED,
        ErrorCode::NotFound => StatusCode::NOT_FOUND,
        ErrorCode::Validation => StatusCode::BAD_REQUEST,
        ErrorCode::VersionConflict => StatusCode::CONFLICT,
        ErrorCode::CategoryRequired => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::PostIsPublic => StatusCode::CONFLICT,
        ErrorCode::CategoryInUse => StatusCode::CONFLICT,
        ErrorCode::CategoryTooDeep => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::ImageTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        ErrorCode::ImageTypeNotAllowed => StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ErrorCode::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
        ErrorCode::Internal => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub fn error_response(status: StatusCode, error: ApiError) -> Response {
    let body = ErrorBody {
        error: ErrorDetail {
            code: error.code,
            message: error.message,
            current: error.current,
        },
    };
    (status, Json(body)).into_response()
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        error_response(status(self.code), self)
    }
}
