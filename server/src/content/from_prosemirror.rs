use serde::Deserialize;
use serde_json::{Map, Value};

use super::{
    ir::{
        Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Marks, Table, TableCell,
    },
    is_allowed_link,
};
use crate::models::ImageFile;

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
