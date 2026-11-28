//! Notion 어댑터. Notion API의 요청·응답 모양에 대한 지식은 이 모듈 안에만 둔다.
//!
//! - `client`: 기본 주소·토큰·버전 헤더를 붙인 요청과 에러 해석
//! - 엔드포인트 묶음마다 파일 하나에 `impl Notion`을 둔다: `users`(토큰 확인), `blocks`(블록 읽기),
//!   `search`(공유된 페이지 찾기), `pages`(페이지 읽기, 속성 쓰기), `databases`(글 DB 만들기·읽기, 속성 더하기)
//! - `link`: 글 링크 → 페이지 ID
//! - `to_ir`: Notion 블록 → IR

mod blocks;
mod client;
mod databases;
pub mod link;
mod pages;
mod search;
mod to_ir;
mod users;

pub use blocks::NotionBlock;
pub use client::{API_BASE, NOTION_VERSION, Notion, NotionError};
pub use databases::{DataSource, NewProperty, NotionDatabase};
pub use pages::{NotionPage, PageProperty, Parent, PropertyKind, PropertySchema, PropertyValue};
pub use to_ir::{Converted, Unsupported, to_ir};
pub use users::BotUser;
