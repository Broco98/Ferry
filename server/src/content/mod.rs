//! 글 본문: ProseMirror JSON → IR → HTML.
//!
//! - 본문의 원본은 글쓰기 화면(Tiptap)이 내놓는 ProseMirror JSON이다(ADR 0015).
//! - [`from_prosemirror`]가 그것을 [`ir`]로 바꾼다. 서버가 모르는 노드나 마크가 있으면 실패한다.
//!   글을 저장할 때 이 변환을 해 보고, 실패하면 `validation`으로 거절한다.
//! - [`html::render`]가 IR을 공개 페이지 HTML로 바꾼다. 공개 페이지는 요청마다 발행본 JSON에서 렌더한다.
//! - IR은 나중에 나르기도 같이 쓴다. 그래서 ProseMirror나 HTML을 IR 안으로 끌어들이지 않는다.
//!
//! - [`memo`]는 영감 카드의 메모를 검사하고 검색용 글자를 뽑는다. 메모는 IR로 바꾸지 않는다.
//!
//! 지원 블록을 더하는 차례(ADR 0015): IR([`ir`])과 변환([`from_prosemirror`])과 렌더러([`html`])에 먼저 더하고,
//! 그다음 글쓰기 화면의 확장 목록(`frontend/src/editor/post-extensions.ts`)에 켠다.

mod from_prosemirror;
pub mod html;
pub mod ir;
pub mod memo;

pub use from_prosemirror::{ContentError, from_prosemirror};

/// 본문에 둘 수 있는 링크 주소인가: http, https, mailto만 받는다.
/// `javascript:`, 상대 주소, 읽을 수 없는 주소는 받지 않는다.
/// 저장할 때의 검사와 공개 페이지 렌더러([`html`])가 같이 쓴다.
pub fn is_allowed_link(href: &str) -> bool {
    url::Url::parse(href).is_ok_and(|url| matches!(url.scheme(), "http" | "https" | "mailto"))
}
