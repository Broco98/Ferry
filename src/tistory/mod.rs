//! 티스토리 어댑터. 티스토리에는 쓰기가 되는 공식 API가 없어서 에디터의 내부 요청을 로그인 쿠키로 부른다(ADR 0012).
//! 내부 요청은 예고 없이 바뀔 수 있으므로, 그 요청·응답 모양에 대한 지식은 이 모듈 안에만 둔다.
//!
//! - `client`: 주소(`www.tistory.com`, `{blog}.tistory.com`)·세션 쿠키를 붙인 요청과 응답 해석(세션 끊김 판정)
//! - 엔드포인트 묶음마다 파일 하나에 `impl Tistory`를 둔다: `session`(세션 확인), `blogs`(내 블로그 목록)
//! - `login_window`: Ferry 전용 Chrome 창. broco가 카카오로 로그인하면 세션 쿠키를 꺼낸다
//!
//! 세션은 로그인 쿠키(`TSSESSION`) 하나로 쓴다. CSRF 토큰은 없다.
//! 세션을 사람 없이 다시 받는 기능은 만들지 않는다. 끊기면 broco가 창에서 다시 로그인한다.

mod blogs;
mod client;
mod login_window;
mod session;

use std::sync::Arc;

pub use blogs::Blog;
pub use client::{Hosts, Tistory, TistoryError, http_client};
pub use login_window::{ChromeLoginWindow, LoginError, LoginInProgress, LoginWindow};

/// 티스토리 로그인 쿠키의 이름.
const SESSION_COOKIE: &str = "TSSESSION";

/// 본체가 밖에서 받는 티스토리 쪽 바깥: 티스토리 주소와 Ferry 전용 Chrome 창.
pub struct TistoryOutside {
    pub hosts: Hosts,
    pub login_window: Arc<dyn LoginWindow>,
}

impl TistoryOutside {
    /// 이 Mac의 실제 바깥: 실제 티스토리 주소와, 이 Mac에 둔 Ferry 전용 Chrome 프로필.
    /// 프로필을 둘 곳(`~/Library/Application Support`)을 찾지 못하면 `None`이다.
    pub fn on_this_mac() -> Option<Self> {
        Some(Self {
            hosts: Hosts::tistory(),
            login_window: Arc::new(ChromeLoginWindow::default_location()?),
        })
    }
}
