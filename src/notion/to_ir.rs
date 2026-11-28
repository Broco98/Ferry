//! Notion 블록 → IR.

use serde::Deserialize;

use super::NotionBlock;
use crate::ir::{Block, HeadingLevel, Inline};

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
    for block in blocks {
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
    out
}

#[derive(Deserialize, Default)]
struct TextBody {
    #[serde(default)]
    rich_text: Vec<RichText>,
}

#[derive(Deserialize)]
struct RichText {
    plain_text: String,
}

fn rich_text(block: &NotionBlock) -> Vec<Inline> {
    let body: TextBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    body.rich_text
        .into_iter()
        .map(|rt| Inline {
            text: rt.plain_text,
        })
        .collect()
}
