//! 규칙 계층. `routes`가 부르고, `repositories`를 부른다. axum도 SQL도 여기에는 없다.
//!
//! 함수는 `Result<T, ApiError>`를 돌려준다. 저장소의 `sqlx::Error`는 `?`로 `internal`이 된다.

pub mod blogs;
pub mod cards;
pub mod categories;
pub mod images;
pub mod link_previews;
pub mod login_attempts;
pub mod password;
pub mod posts;
pub mod reading;
pub mod sessions;
