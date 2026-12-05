//! 경로 값. axum의 `Path`와 같지만, 읽지 못한 값(UUID가 아닌 ID 등)을 우리 오류 형식의 `not_found`로 답한다.
//! 그런 ID를 가진 것은 없기 때문이다. 핸들러는 `axum::extract::Path` 대신 이것을 쓴다.

use axum::extract::{FromRequestParts, rejection::PathRejection};

use crate::error::ApiError;

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(ApiError))]
pub struct Path<T>(pub T);

impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        ApiError::not_found()
    }
}
