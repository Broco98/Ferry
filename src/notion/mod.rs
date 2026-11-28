//! Notion 어댑터. Notion API의 요청·응답 모양에 대한 지식은 이 모듈 안에만 둔다.
//!
//! - `client`: HTTP 요청과 에러 해석. 엔드포인트마다 메서드 하나를 둔다.
//! - `blocks`: 블록 읽기(페이지를 넘기며 끝까지)
//! - `link`: 글 링크 → 페이지 ID
//! - `to_ir`: Notion 블록 → IR

mod blocks;
mod client;
pub mod link;
mod to_ir;

pub use blocks::NotionBlock;
pub use client::{API_BASE, NOTION_VERSION, Notion, NotionError};
pub use to_ir::{Converted, Unsupported, to_ir};
