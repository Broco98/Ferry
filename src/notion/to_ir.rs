//! Notion 블록 → IR.

use serde::Deserialize;

use super::NotionBlock;
use crate::ir::{Block, HeadingLevel, Inline, List, ListItem, ListKind, Marks};

/// 바꾼 결과. 바꾸지 못한 블록은 버리지 않고 `unsupported`에 모은다.
#[derive(Debug, Default)]
pub struct Converted {
    pub blocks: Vec<Block>,
    pub unsupported: Vec<Unsupported>,
}

/// IR로 바꿀 수 없는 블록 하나.
#[derive(Debug, Clone, PartialEq)]
pub struct Unsupported {
    /// Notion 블록 `type`
    pub kind: String,
}

pub fn to_ir(blocks: &[NotionBlock]) -> Converted {
    let mut out = Converted::default();
    let mut list: Option<List> = None;
    for block in blocks {
        if let Some(kind) = list_kind(block) {
            let item = ListItem {
                text: rich_text(block),
                children: Vec::new(),
            };
            match &mut list {
                Some(open) if same_list(open.kind, kind) => open.items.push(item),
                _ => {
                    if let Some(done) = list.take() {
                        out.blocks.push(Block::List(done));
                    }
                    list = Some(List {
                        kind,
                        items: vec![item],
                    });
                }
            }
            continue;
        }
        if let Some(done) = list.take() {
            out.blocks.push(Block::List(done));
        }
        match block.kind.as_str() {
            "paragraph" => out.blocks.push(Block::Paragraph(rich_text(block))),
            "heading_1" => out
                .blocks
                .push(Block::Heading(HeadingLevel::One, rich_text(block))),
            "heading_2" => out
                .blocks
                .push(Block::Heading(HeadingLevel::Two, rich_text(block))),
            "heading_3" => out
                .blocks
                .push(Block::Heading(HeadingLevel::Three, rich_text(block))),
            other => out.unsupported.push(Unsupported {
                kind: other.to_owned(),
            }),
        }
    }
    if let Some(done) = list.take() {
        out.blocks.push(Block::List(done));
    }
    out
}

/// 목록 항목이면 그 목록의 종류. 번호 목록의 시작 번호는 목록 첫 항목에만 온다.
fn list_kind(block: &NotionBlock) -> Option<ListKind> {
    match block.kind.as_str() {
        "bulleted_list_item" => Some(ListKind::Bulleted),
        "numbered_list_item" => {
            let start = block
                .body
                .get("list_start_index")
                .and_then(|v| v.as_u64())
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(1);
            Some(ListKind::Numbered { start })
        }
        _ => None,
    }
}

fn same_list(a: ListKind, b: ListKind) -> bool {
    matches!(
        (a, b),
        (ListKind::Bulleted, ListKind::Bulleted)
            | (ListKind::Numbered { .. }, ListKind::Numbered { .. })
    )
}

#[derive(Deserialize, Default)]
struct TextBody {
    #[serde(default)]
    rich_text: Vec<RichText>,
}

/// 리치 텍스트 항목 하나. `type`은 `text`, `mention`, `equation` 가운데 하나다.
#[derive(Deserialize)]
struct RichText {
    #[serde(default)]
    text: Option<Text>,
    #[serde(default)]
    annotations: Annotations,
    #[serde(default)]
    plain_text: String,
}

#[derive(Deserialize)]
struct Text {
    content: String,
    link: Option<Link>,
}

#[derive(Deserialize)]
struct Link {
    url: String,
}

/// `color`는 규격에 없어서 읽지 않는다.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Annotations {
    bold: bool,
    italic: bool,
    strikethrough: bool,
    underline: bool,
    code: bool,
}

fn rich_text(block: &NotionBlock) -> Vec<Inline> {
    let body: TextBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    body.rich_text.into_iter().map(inline).collect()
}

fn inline(rt: RichText) -> Inline {
    let a = rt.annotations;
    let marks = Marks {
        bold: a.bold,
        italic: a.italic,
        underline: a.underline,
        strikethrough: a.strikethrough,
        code: a.code,
    };
    match rt.text {
        // 링크 주소는 `href`보다 사용자가 쓴 그대로인 `text.link.url`을 쓴다.
        Some(t) => Inline {
            text: t.content,
            marks,
            link: t.link.map(|l| l.url),
        },
        // mention·인라인 수식을 어떻게 옮길지는 아직 정하지 않았다. 지금은 보이는 글자만 옮긴다.
        None => Inline {
            text: rt.plain_text,
            marks,
            link: None,
        },
    }
}
