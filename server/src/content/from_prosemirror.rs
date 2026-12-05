//! ProseMirror JSON(Tiptap 문서) → IR.
//!
//! 서버가 아는 노드와 마크는 아래 `match`의 팔이 전부다. 이름은 Tiptap v3가 JSON에 쓰는 이름이다.
//!
//! ⚠ 글쓰기 화면의 확장 목록(`frontend/src/editor/post-extensions.ts`)과 짝이다. 아래 표와 그 파일 머리의 목록이 같아야 한다.
//! 노드나 마크를 하나 더하려면 함께 고친다(ADR 0015):
//! IR(`ir.rs`), 이 변환의 match 팔, 아래 표, 확장 목록, 모든 블록 fixture(`server/tests/fixtures/all-blocks.json`),
//! 그리고 공개 페이지 렌더러(`content::html`)와 그 렌더 테스트(`server/tests/public_pages.rs`의 `ALL_BLOCKS_HTML`).
//!
//! | 자리 | 노드·마크 | IR |
//! |---|---|---|
//! | 맨 위 | `doc` | `Vec<Block>` |
//! | 블록 | `paragraph`, `heading`(`level` 1~3) | [`Block::Paragraph`], [`Block::Heading`] |
//! | 블록 | `bulletList`, `orderedList`(`start`) → `listItem` | [`Block::List`] |
//! | 블록 | `blockquote`, `callout`(Ferry 노드) | [`Block::Quote`], [`Block::Callout`] |
//! | 블록 | `codeBlock`(`language`) | [`Block::Code`] |
//! | 블록 | `horizontalRule` | [`Block::Divider`] |
//! | 블록 | `table` → `tableRow` → `tableHeader`·`tableCell`(`colspan`·`rowspan` 1) | [`Block::Table`] |
//! | 블록 | `figure`(Ferry 노드: `src`, `width`, `height`, `caption`) | [`Block::Image`] |
//! | 문단 안 | `text`, `hardBreak` | [`Inline`] (줄바꿈은 `\n`) |
//! | 마크 | `bold`, `italic`, `underline`, `strike`, `code`, `link`(`href`) | [`Marks`], [`Inline::link`] |
//!
//! 블록 안에 둘 수 있는 것(IR이 평평한 블록 목록이라서다. 에디터도 같은 content로 좁혔다):
//!
//! | 노드 | content |
//! |---|---|
//! | `listItem` | `paragraph (bulletList \| orderedList)*` |
//! | `blockquote`, `callout`, `tableHeader`, `tableCell` | `paragraph+` |
//! | `codeBlock` | 서식 없는 `text*` |
//! | `figure` | 없음(속성만 있다). 맨 위에만 둔다 |
//!
//! 그림(`figure`, #25)의 속성:
//!
//! | 속성 | 값 |
//! |---|---|
//! | `src` | 그림 주소 `/media/<내용 해시>.<확장자>`. 다른 사이트의 주소나 `data:`는 받지 않는다 |
//! | `width`, `height` | 올릴 때 받은 가로·세로. 1 이상의 정수 |
//! | `caption` | 캡션. 서식 없는 글자(없거나 null이면 빈 글자) |
//!
//! - 모르는 노드나 마크를 버리지 않고 오류로 돌려준다. 오류 메시지에 그 이름을 넣는다.
//! - attrs에서 모르는 키는 보지 않는다(Tiptap 링크는 `target`, `rel`, `class`도, 표 칸은 `colwidth`도 담아 온다).

use serde::Deserialize;
use serde_json::{Map, Value};

use super::{
    ir::{
        Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Marks, Table, TableCell,
    },
    is_allowed_link,
};
use crate::models::ImageFile;

/// 본문을 IR로 바꾸지 못한 까닭.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContentError {
    #[error("ProseMirror 문서가 아니다: {0}")]
    NotADocument(String),
    #[error("{place}에 올 수 없는 노드: {name}")]
    UnsupportedNode { name: String, place: &'static str },
    #[error("지원하지 않는 마크: {0}")]
    UnsupportedMark(String),
    #[error("코드 블록 글자에는 서식을 둘 수 없다: {0}")]
    MarkInCode(String),
    #[error("제목은 1~3단계다: {0}")]
    HeadingLevel(Value),
    #[error("{0}이 비었다")]
    Empty(&'static str),
    #[error("{node}의 {attr}이 맞지 않다: {value}")]
    InvalidAttr {
        node: &'static str,
        attr: &'static str,
        value: Value,
    },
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

/// ProseMirror 노드. `content`와 `marks`는 비면 키가 빠진다. 메모 검사(`content::memo`)도 같이 쓴다.
#[derive(Deserialize)]
pub(super) struct PmNode {
    #[serde(rename = "type")]
    pub(super) kind: String,
    #[serde(default)]
    pub(super) attrs: Map<String, Value>,
    #[serde(default)]
    pub(super) content: Vec<PmNode>,
    #[serde(default)]
    pub(super) marks: Vec<PmMark>,
    pub(super) text: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct PmMark {
    #[serde(rename = "type")]
    pub(super) kind: String,
    #[serde(default)]
    pub(super) attrs: Map<String, Value>,
}

/// 블록 노드.
fn block(node: &PmNode) -> Result<Block, ContentError> {
    match node.kind.as_str() {
        "paragraph" => Ok(Block::Paragraph(inlines(&node.content)?)),
        "heading" => Ok(Block::Heading(
            heading_level(node)?,
            inlines(&node.content)?,
        )),
        "bulletList" | "orderedList" => Ok(Block::List(list(node)?)),
        "blockquote" => Ok(Block::Quote(paragraphs(node, "인용 안")?)),
        "callout" => Ok(Block::Callout(paragraphs(node, "콜아웃 안")?)),
        "codeBlock" => Ok(Block::Code(code(node)?)),
        "horizontalRule" => match node.content.first() {
            None => Ok(Block::Divider),
            Some(child) => Err(ContentError::UnsupportedNode {
                name: child.kind.clone(),
                place: "구분선 안",
            }),
        },
        "table" => Ok(Block::Table(table(node)?)),
        "figure" => Ok(Block::Image(figure(node)?)),
        other => Err(ContentError::UnsupportedNode {
            name: other.to_owned(),
            place: "본문",
        }),
    }
}

/// 캡션 있는 그림: 속성만 있는 노드다.
fn figure(node: &PmNode) -> Result<Image, ContentError> {
    const NODE: &str = "figure";
    let invalid = |attr: &'static str| ContentError::InvalidAttr {
        node: NODE,
        attr,
        value: node.attrs.get(attr).cloned().unwrap_or(Value::Null),
    };
    if let Some(child) = node.content.first() {
        return Err(ContentError::UnsupportedNode {
            name: child.kind.clone(),
            place: "그림 안",
        });
    }
    let file = node
        .attrs
        .get("src")
        .and_then(Value::as_str)
        .and_then(ImageFile::from_url)
        .ok_or_else(|| invalid("src"))?;
    let size = |attr: &'static str| {
        node.attrs
            .get(attr)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n > 0)
            .ok_or_else(|| invalid(attr))
    };
    let caption = match node.attrs.get("caption") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(caption)) => caption.clone(),
        Some(_) => return Err(invalid("caption")),
    };
    Ok(Image {
        file,
        width: size("width")?,
        height: size("height")?,
        caption,
    })
}

/// 표: `table` → `tableRow` → `tableHeader`/`tableCell` → 문단.
fn table(node: &PmNode) -> Result<Table, ContentError> {
    let rows = node
        .content
        .iter()
        .map(|row| match row.kind.as_str() {
            "tableRow" => row.content.iter().map(table_cell).collect(),
            other => Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "표 안",
            }),
        })
        .collect::<Result<_, _>>()?;
    Ok(Table { rows })
}

/// 표 칸. 합친 칸(`colspan`/`rowspan`이 1이 아님)은 받지 않는다. `colwidth`(열 너비)는 보지 않는다.
fn table_cell(node: &PmNode) -> Result<TableCell, ContentError> {
    let header = match node.kind.as_str() {
        "tableHeader" => true,
        "tableCell" => false,
        other => {
            return Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "표 행 안",
            });
        }
    };
    for attr in ["colspan", "rowspan"] {
        match node.attrs.get(attr) {
            None | Some(Value::Null) => {}
            Some(value) if value.as_u64() == Some(1) => {}
            Some(value) => {
                return Err(ContentError::InvalidAttr {
                    node: "표 칸",
                    attr,
                    value: value.clone(),
                });
            }
        }
    }
    Ok(TableCell {
        header,
        paragraphs: paragraphs(node, "표 칸 안")?,
    })
}

/// 코드 블록: 서식 없는 글자만 담는다. 언어는 `language` attr(없거나 null이거나 빈 글자면 고르지 않은 것).
fn code(node: &PmNode) -> Result<Code, ContentError> {
    let language = match node.attrs.get("language") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) if name.is_empty() => None,
        Some(Value::String(name)) => Some(name.clone()),
        Some(other) => {
            return Err(ContentError::InvalidAttr {
                node: "codeBlock",
                attr: "language",
                value: other.clone(),
            });
        }
    };
    let mut text = String::new();
    for child in &node.content {
        if child.kind != "text" {
            return Err(ContentError::UnsupportedNode {
                name: child.kind.clone(),
                place: "코드 블록 안",
            });
        }
        if let Some(mark) = child.marks.first() {
            return Err(ContentError::MarkInCode(mark.kind.clone()));
        }
        text.push_str(child.text.as_deref().unwrap_or_default());
    }
    Ok(Code { language, text })
}

/// 문단만 담는 블록(인용, 콜아웃, 표 칸)의 문단들.
fn paragraphs(node: &PmNode, place: &'static str) -> Result<Vec<Vec<Inline>>, ContentError> {
    node.content
        .iter()
        .map(|child| match child.kind.as_str() {
            "paragraph" => inlines(&child.content),
            other => Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place,
            }),
        })
        .collect()
}

/// `bulletList`나 `orderedList`.
fn list(node: &PmNode) -> Result<List, ContentError> {
    let kind = match node.kind.as_str() {
        "bulletList" => ListKind::Bulleted,
        _ => ListKind::Numbered {
            start: list_start(node)?,
        },
    };
    let items = node
        .content
        .iter()
        .map(|child| match child.kind.as_str() {
            "listItem" => list_item(child),
            other => Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "목록 안",
            }),
        })
        .collect::<Result<_, _>>()?;
    Ok(List { kind, items })
}

/// 번호 목록의 첫 번호. 없거나 null이면 1이다(Tiptap은 읽지 못한 `start`를 null로 내놓는다).
fn list_start(node: &PmNode) -> Result<i32, ContentError> {
    match node.attrs.get("start") {
        None | Some(Value::Null) => Ok(1),
        Some(value) => value
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .ok_or_else(|| ContentError::InvalidAttr {
                node: "orderedList",
                attr: "start",
                value: value.clone(),
            }),
    }
}

/// 목록 항목: 문단 하나로 시작하고, 그 뒤에는 하위 목록만 온다.
fn list_item(node: &PmNode) -> Result<ListItem, ContentError> {
    let (first, rest) = node
        .content
        .split_first()
        .ok_or(ContentError::Empty("목록 항목"))?;
    if first.kind != "paragraph" {
        return Err(ContentError::UnsupportedNode {
            name: first.kind.clone(),
            place: "목록 항목의 첫머리",
        });
    }
    let children = rest
        .iter()
        .map(|child| match child.kind.as_str() {
            "bulletList" | "orderedList" => list(child),
            other => Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "목록 항목 안",
            }),
        })
        .collect::<Result<_, _>>()?;
    Ok(ListItem {
        text: inlines(&first.content)?,
        children,
    })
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
