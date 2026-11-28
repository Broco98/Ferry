//! Notion 블록 → IR.

use serde::Deserialize;

use super::NotionBlock;
use crate::ir::{Block, HeadingLevel, Inline, Marks};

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
