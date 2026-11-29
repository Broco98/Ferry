//! Ferry: broco가 Notion에 쓴 글을 티스토리·Threads로 나르는 로컬 MCP 서버.
//!
//! 흐름은 Notion 어댑터 → IR → 도착지 렌더러다. 본체(`core`)가 도구와 연결 로직을 갖고,
//! MCP 서버(`mcp`)와 CLI(`cli`)는 본체를 부르는 얇은 껍데기다.
//! 바깥과 닿는 것(서비스 기본 주소, 비밀값 저장소, 설정 파일, 시계, 브라우저, Chrome 창 띄우기)은 본체가 `Outside`로 밖에서 받는다.

pub mod browser;
pub mod cli;
pub mod clock;
pub mod config;
pub mod core;
mod http;
pub mod ir;
pub mod mcp;
pub mod notion;
pub mod oauth;
pub mod render;
pub mod secrets;
pub mod threads;
pub mod tistory;

pub use crate::core::{Ferry, Outside};
