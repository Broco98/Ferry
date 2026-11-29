//! 티스토리 어댑터. 티스토리에는 쓰기가 되는 공식 API가 없어서 에디터의 내부 요청을 로그인 쿠키로 부른다(ADR 0012).
//! 내부 요청은 예고 없이 바뀔 수 있으므로, 그 요청·응답 모양에 대한 지식은 이 모듈 안에만 둔다.
//!
//! - `client`: 주소(`www.tistory.com`, `{blog}.tistory.com`)·세션 쿠키를 붙인 요청과 응답 해석(세션 끊김 판정)
//! - 엔드포인트 묶음마다 파일 하나에 `impl Tistory`를 둔다: `session`(세션 확인), `blogs`(내 블로그 목록),
//!   `categories`(카테고리 목록), `posts`(같은 제목의 글 찾기, 글 만들기), `images`(그림 올리기)
//! - `login_window`: Ferry 전용 Chrome 창. broco가 카카오로 로그인하면 세션 쿠키를 꺼낸다
//!
//! 세션은 로그인 쿠키(`TSSESSION`) 하나로 쓴다. CSRF 토큰은 없다.
//! 세션을 사람 없이 다시 받는 기능은 만들지 않는다. 끊기면 broco가 창에서 다시 로그인한다.

mod blogs;
mod categories;
mod client;
mod images;
mod login_window;
mod posts;
mod session;

pub use blogs::Blog;
pub use categories::CategoryId;
pub use client::{Hosts, Tistory, TistoryError, http_client};
pub use images::{AttachedImage, ImageFormat, accepted_image_format, takes_image_extension};
pub use login_window::{ChromeLoginWindow, LoginError, LoginInProgress, LoginWindow};
pub use posts::{ExistingPost, NewPost, Visibility};

/// 티스토리 로그인 쿠키의 이름.
const SESSION_COOKIE: &str = "TSSESSION";
