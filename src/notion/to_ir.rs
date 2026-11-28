//! Notion 블록 → IR.

use serde::Deserialize;
use serde_json::Value;

use super::NotionBlock;
use crate::ir::{Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Marks, Table};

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

/// 글의 블록 트리([`super::Notion::block_tree`]로 읽은 것)를 IR로 바꾼다.
pub fn to_ir(blocks: &[NotionBlock]) -> Converted {
    let mut c = Converter::default();
    let blocks = c.body(blocks);
    Converted {
        blocks,
        unsupported: c.unsupported,
    }
}

/// 이 블록의 자식을 읽어야 하는지. 지원하는 블록 가운데 자식을 가질 수 있는 것만 내려간다.
/// 지원하지 않는 블록 안으로는 내려가지 않는다. 그 블록 하나를 알리면 충분하다.
pub(super) fn reads_children(block: &NotionBlock) -> bool {
    list_kind(block).is_some() || matches!(block.kind.as_str(), "table" | "quote" | "callout")
}

#[derive(Default)]
struct Converter {
    unsupported: Vec<Unsupported>,
}

impl Converter {
    /// 글 바로 아래의 블록들.
    fn body(&mut self, blocks: &[NotionBlock]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut lists = Lists::default();
        for block in blocks {
            if let Some(kind) = list_kind(block) {
                let item = self.list_item(block);
                out.extend(lists.push(kind, item).map(Block::List));
                continue;
            }
            out.extend(lists.finish().map(Block::List));
            match block.kind.as_str() {
                "paragraph" => out.push(Block::Paragraph(rich_text(block))),
                "heading_1" => out.push(Block::Heading(HeadingLevel::One, rich_text(block))),
                "heading_2" => out.push(Block::Heading(HeadingLevel::Two, rich_text(block))),
                "heading_3" => out.push(Block::Heading(HeadingLevel::Three, rich_text(block))),
                "quote" => out.push(Block::Quote(self.quote_lines(block))),
                // 아이콘과 배경색은 버린다.
                "callout" => out.push(Block::BoxQuote(self.quote_lines(block))),
                "code" => out.push(Block::Code(code(block))),
                "divider" => out.push(Block::Divider),
                "table" => out.push(Block::Table(table(block))),
                "bookmark" => out.push(Block::Paragraph(bookmark(block))),
                "image" => match image(block) {
                    Some(image) => out.push(Block::Image(image)),
                    None => self.unsupported(block),
                },
                _ => self.unsupported(block),
            }
        }
        out.extend(lists.finish().map(Block::List));
        out
    }

    fn list_item(&mut self, block: &NotionBlock) -> ListItem {
        ListItem {
            text: rich_text(block),
            children: self.list_children(&block.children),
        }
    }

    /// 목록 항목 아래에는 목록 항목만 둘 수 있다.
    fn list_children(&mut self, blocks: &[NotionBlock]) -> Vec<List> {
        let mut out = Vec::new();
        let mut lists = Lists::default();
        for block in blocks {
            match list_kind(block) {
                Some(kind) => {
                    let item = self.list_item(block);
                    out.extend(lists.push(kind, item));
                }
                None => {
                    out.extend(lists.finish());
                    self.unsupported(block);
                }
            }
        }
        out.extend(lists.finish());
        out
    }

    /// 인용·콜아웃의 줄. 안에 든 문단은 같은 상자 안의 줄로 잇는다. 문단이 아닌 블록은 둘 수 없다.
    fn quote_lines(&mut self, block: &NotionBlock) -> Vec<Vec<Inline>> {
        let mut lines = vec![rich_text(block)];
        for child in &block.children {
            match child.kind.as_str() {
                "paragraph" => lines.push(rich_text(child)),
                _ => self.unsupported(child),
            }
        }
        lines
    }

    fn unsupported(&mut self, block: &NotionBlock) {
        self.unsupported.push(Unsupported {
            kind: block.kind.clone(),
        });
    }
}

/// 형제로 이어진 목록 항목을 목록 하나로 묶는다.
#[derive(Default)]
struct Lists {
    open: Option<List>,
}

impl Lists {
    /// 항목을 더한다. 종류가 다른 항목이 오면 앞 목록을 끝내 돌려준다.
    fn push(&mut self, kind: ListKind, item: ListItem) -> Option<List> {
        if let Some(open) = &mut self.open
            && same_list(open.kind, kind)
        {
            open.items.push(item);
            return None;
        }
        self.open.replace(List {
            kind,
            items: vec![item],
        })
    }

    fn finish(&mut self) -> Option<List> {
        self.open.take()
    }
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
struct BookmarkBody {
    #[serde(default)]
    url: String,
    #[serde(default)]
    caption: Vec<RichText>,
}

/// 북마크는 '제목 + 링크' 한 줄짜리 문단이 된다. 카드 모양(설명, 썸네일)은 버린다.
/// Notion API의 북마크에는 제목이 없어서, 캡션이 있으면 캡션을, 없으면 주소를 링크 글자로 쓴다.
fn bookmark(block: &NotionBlock) -> Vec<Inline> {
    let body: BookmarkBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    let mut caption: Vec<Inline> = body.caption.into_iter().map(inline).collect();
    if caption.iter().all(|i| i.text.is_empty()) {
        caption = vec![Inline {
            text: body.url.clone(),
            marks: Marks::default(),
            link: None,
        }];
    }
    for i in &mut caption {
        i.link = Some(body.url.clone());
    }
    caption
}

/// 그림은 파일 객체다. Notion에 올린 그림(`file`)의 주소는 1시간 뒤 만료되고,
/// 바깥 주소 그림(`external`)은 넣은 주소 그대로다. 주소가 없으면 `None`이다.
fn image(block: &NotionBlock) -> Option<Image> {
    let url = file_url(&block.body)?;
    let body: CaptionBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    Some(Image {
        url: url.to_owned(),
        caption: body.caption.into_iter().map(inline).collect(),
    })
}

/// 파일 객체(`{"type": "file", "file": {"url": …}}` 또는 `external`)의 주소.
fn file_url(body: &Value) -> Option<&str> {
    let kind = body.get("type")?.as_str()?;
    body.get(kind)?.get("url")?.as_str()
}

#[derive(Deserialize, Default)]
struct CaptionBody {
    #[serde(default)]
    caption: Vec<RichText>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TableBody {
    has_column_header: bool,
    has_row_header: bool,
}

#[derive(Deserialize, Default)]
struct TableRowBody {
    #[serde(default)]
    cells: Vec<Vec<RichText>>,
}

/// 표의 행은 표 블록의 자식(`table_row`)으로 온다.
fn table(block: &NotionBlock) -> Table {
    let body: TableBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    let rows = block
        .children
        .iter()
        .filter(|row| row.kind == "table_row")
        .map(|row| {
            let row: TableRowBody = serde_json::from_value(row.body.clone()).unwrap_or_default();
            row.cells
                .into_iter()
                .map(|cell| cell.into_iter().map(inline).collect())
                .collect()
        })
        .collect();
    Table {
        column_header: body.has_column_header,
        row_header: body.has_row_header,
        rows,
    }
}

#[derive(Deserialize, Default)]
struct CodeBody {
    #[serde(default)]
    rich_text: Vec<RichText>,
    #[serde(default)]
    caption: Vec<RichText>,
    language: Option<String>,
}

/// 코드는 글자 서식 없이 이어 붙인다. 긴 코드는 Notion이 여러 항목으로 나눠 준다.
fn code(block: &NotionBlock) -> Code {
    let body: CodeBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    Code {
        language: body.language.filter(|l| !l.is_empty() && l != "plain text"),
        text: body
            .rich_text
            .iter()
            .map(|rt| rt.plain_text.as_str())
            .collect(),
        caption: body.caption.into_iter().map(inline).collect(),
    }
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
