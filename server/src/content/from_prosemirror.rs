//! ProseMirror JSON(Tiptap 문서) → IR.
//!
//! 서버가 아는 노드와 마크는 아래 `match`의 팔이 전부다. 이름은 Tiptap v3가 JSON에 쓰는 이름이다.
//! 글쓰기 화면의 확장 목록(`frontend/src/editor/post-extensions.ts`)과 짝이다.
//! 노드나 마크를 하나 더하려면 IR, 이 변환, 확장 목록을 함께 고친다(ADR 0015).
//!
//! | 자리 | 노드·마크 | IR |
//! |---|---|---|
//! | 맨 위 | `doc` | `Vec<Block>` |
//! | 블록 | `paragraph`, `heading`(`level` 1~3) | [`Block`] |
//! | 문단 안 | `text`, `hardBreak` | [`Inline`] (줄바꿈은 `\n`) |
//! | 마크 | `bold`, `italic`, `underline`, `strike`, `code`, `link`(`href`) | [`Marks`], [`Inline::link`] |
//!
//! - 모르는 노드나 마크를 버리지 않고 오류로 돌려준다. 오류 메시지에 그 이름을 넣는다.
//! - attrs에서 모르는 키는 보지 않는다(Tiptap 링크는 `target`, `rel`, `class`도 담아 온다).

use serde::Deserialize;
use serde_json::{Map, Value};

use super::{
    ir::{Block, HeadingLevel, Inline, Marks},
    is_allowed_link,
};

/// 본문을 IR로 바꾸지 못한 까닭.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContentError {
    #[error("ProseMirror 문서가 아니다: {0}")]
    NotADocument(String),
    #[error("{place}에 올 수 없는 노드: {name}")]
    UnsupportedNode { name: String, place: &'static str },
    #[error("지원하지 않는 마크: {0}")]
    UnsupportedMark(String),
    #[error("제목은 1~3단계다: {0}")]
    HeadingLevel(Value),
    #[error("링크는 http, https, mailto만 된다: {0}")]
    Link(Value),
}

/// ProseMirror JSON 문서를 IR로 바꾼다.
pub fn from_prosemirror(doc: &Value) -> Result<Vec<Block>, ContentError> {
    let doc = PmNode::deserialize(doc).map_err(|e| ContentError::NotADocument(e.to_string()))?;
    if doc.kind != "doc" {
        return Err(ContentError::NotADocument(format!(
            "맨 위 노드가 {}이다",
            doc.kind
        )));
    }
    doc.content.iter().map(block).collect()
}

/// ProseMirror 노드. `content`와 `marks`는 비면 키가 빠진다.
#[derive(Deserialize)]
struct PmNode {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    attrs: Map<String, Value>,
    #[serde(default)]
    content: Vec<PmNode>,
    #[serde(default)]
    marks: Vec<PmMark>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct PmMark {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    attrs: Map<String, Value>,
}

/// 블록 노드.
fn block(node: &PmNode) -> Result<Block, ContentError> {
    match node.kind.as_str() {
        "paragraph" => Ok(Block::Paragraph(inlines(&node.content)?)),
        "heading" => Ok(Block::Heading(
            heading_level(node)?,
            inlines(&node.content)?,
        )),
        other => Err(ContentError::UnsupportedNode {
            name: other.to_owned(),
            place: "본문",
        }),
    }
}

fn heading_level(node: &PmNode) -> Result<HeadingLevel, ContentError> {
    let level = node.attrs.get("level").cloned().unwrap_or(Value::Null);
    match level.as_u64() {
        Some(1) => Ok(HeadingLevel::One),
        Some(2) => Ok(HeadingLevel::Two),
        Some(3) => Ok(HeadingLevel::Three),
        _ => Err(ContentError::HeadingLevel(level)),
    }
}

/// 문단이나 제목 안의 노드들.
fn inlines(nodes: &[PmNode]) -> Result<Vec<Inline>, ContentError> {
    nodes.iter().map(inline).collect()
}

fn inline(node: &PmNode) -> Result<Inline, ContentError> {
    match node.kind.as_str() {
        "text" => {
            let text = node
                .text
                .clone()
                .ok_or_else(|| ContentError::NotADocument("글자 노드에 text가 없다".into()))?;
            let mut inline = Inline {
                text,
                ..Inline::default()
            };
            for mark in &node.marks {
                apply_mark(mark, &mut inline)?;
            }
            Ok(inline)
        }
        "hardBreak" => Ok(Inline {
            text: "\n".into(),
            ..Inline::default()
        }),
        other => Err(ContentError::UnsupportedNode {
            name: other.to_owned(),
            place: "문단 안",
        }),
    }
}

fn apply_mark(mark: &PmMark, inline: &mut Inline) -> Result<(), ContentError> {
    let marks: &mut Marks = &mut inline.marks;
    match mark.kind.as_str() {
        "bold" => marks.bold = true,
        "italic" => marks.italic = true,
        "underline" => marks.underline = true,
        "strike" => marks.strikethrough = true,
        "code" => marks.code = true,
        "link" => inline.link = Some(link_href(mark)?),
        other => return Err(ContentError::UnsupportedMark(other.to_owned())),
    }
    Ok(())
}

fn link_href(mark: &PmMark) -> Result<String, ContentError> {
    match mark.attrs.get("href") {
        Some(Value::String(href)) if is_allowed_link(href) => Ok(href.clone()),
        other => Err(ContentError::Link(other.cloned().unwrap_or(Value::Null))),
    }
}
