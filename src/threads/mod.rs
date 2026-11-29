//! Threads 어댑터. Threads API의 요청·응답 모양에 대한 지식은 이 모듈 안에만 둔다.
//!
//! - `client`: 기본 주소를 붙인 요청과 에러 해석
//! - 엔드포인트 묶음마다 파일 하나에 `impl Threads`를 둔다: `oauth`(인증 주소, 토큰 받기·바꾸기·갱신),
//!   `profile`(토큰이 살아 있는지 확인), `publish`(텍스트 글 올리기와 permalink 읽기).

mod client;
mod oauth;
mod profile;
mod publish;

pub use client::{GRAPH_BASE, Threads, ThreadsError};
pub use oauth::{
    BadRedirectUri, LongLivedToken, ReturnedUrlError, ShortLivedToken, authorize_url,
    check_redirect_uri, code_from_returned_url,
};
