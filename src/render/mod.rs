//! 도착지 렌더러: IR을 도착지 본문 형식으로 바꾼다. 도착지마다 하나씩 둔다.
//! Threads는 소개 문구를 그대로 쓰므로 렌더러가 없다.

pub mod tistory;

use crate::ir::Block;

pub trait Renderer {
    fn render(&self, blocks: &[Block]) -> String;
}

pub use tistory::{TistoryRenderer, UploadedImage};
