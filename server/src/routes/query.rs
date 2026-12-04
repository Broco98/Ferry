//! 쿼리 문자열. axum의 `Query`와 같지만, 읽지 못한 값을 우리 오류 형식(`validation`)으로 답한다.
//! 핸들러는 `axum::extract::Query` 대신 이것을 쓴다.

use axum::extract::{FromRequestParts, rejection::QueryRejection};

use crate::error::ApiError;

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(ApiError))]
pub struct Query<T>(pub T);

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        ApiError::validation(rejection.body_text())
    }
}
