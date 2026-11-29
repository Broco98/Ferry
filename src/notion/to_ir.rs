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

/// IR로 바꿀 수 없는 블록 하나와, broco가 Notion에서 그 블록을 찾을 단서.
#[derive(Debug, Clone, PartialEq)]
pub struct Unsupported {
    /// 블록 종류. 대개 Notion 블록 `type`이다. 토글 제목은 `toggle_heading_1`~`4`,
    /// API가 다루지 못하는 블록(`unsupported`)은 Notion이 알려 준 종류(예: `button`)다.
    pub kind: String,
    /// 블록의 앞부분 글자, 제목, 수식, 파일 이름, 주소 가운데 블록에 있는 것
    pub text: Option<String>,
    /// 블록에 `text`가 없을 때, 바로 앞 블록의 단서
    pub after: Option<String>,
    /// 다른 블록 안에 들어 있으면 그 바깥 블록의 단서
    pub inside: Option<String>,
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
    list_kind(block).is_some()
        || matches!(
            block.kind.as_str(),
            "paragraph" | "table" | "quote" | "callout"
        )
}

#[derive(Default)]
struct Converter {
    unsupported: Vec<Unsupported>,
}

/// 형제 블록을 차례로 지나가며, 지원하지 않는 블록의 단서로 쓸 바로 앞 블록의 단서를 기억한다.
#[derive(Default)]
struct Siblings {
    after: Option<String>,
    /// 형제들을 담은 바깥 블록의 단서. 글 바로 아래면 `None`이다.
    inside: Option<String>,
}

impl Siblings {
    /// `parent` 블록의 자식들
    fn inside(parent: &NotionBlock) -> Self {
        Self {
            after: None,
            inside: clue(parent),
        }
    }

    fn passed(&mut self, block: &NotionBlock) {
        if let Some(clue) = clue(block) {
            self.after = Some(clue);
        }
    }
}

impl Converter {
    /// 글 바로 아래의 블록들.
    fn body(&mut self, blocks: &[NotionBlock]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut lists = Lists::default();
        let mut siblings = Siblings::default();
        for block in blocks {
            if let Some(kind) = list_kind(block) {
                let item = self.list_item(block);
                out.extend(lists.push(kind, item).map(Block::List));
                siblings.passed(block);
                continue;
            }
            out.extend(lists.finish().map(Block::List));
            match block.kind.as_str() {
                "paragraph" => {
                    out.push(Block::Paragraph(rich_text(block)));
                    self.indented(block);
                }
                "heading_1" | "heading_2" | "heading_3" if !is_toggleable(block) => {
                    let level = match block.kind.as_str() {
                        "heading_1" => HeadingLevel::One,
                        "heading_2" => HeadingLevel::Two,
                        _ => HeadingLevel::Three,
                    };
                    out.push(Block::Heading(level, rich_text(block)));
                }
                "quote" => out.push(Block::Quote(self.quote_lines(block))),
                // 아이콘과 배경색은 버린다.
                "callout" => out.push(Block::BoxQuote(self.quote_lines(block))),
                "code" => out.push(Block::Code(code(block))),
                "divider" => out.push(Block::Divider),
                "table" => out.push(Block::Table(table(block))),
                "bookmark" => match bookmark(block) {
                    Some(link) => out.push(Block::Paragraph(link)),
                    None => self.unsupported(block, &siblings),
                },
                "image" => match image(block) {
                    Some(image) => out.push(Block::Image(image)),
                    None => self.unsupported(block, &siblings),
                },
                _ => self.unsupported(block, &siblings),
            }
            siblings.passed(block);
        }
        out.extend(lists.finish().map(Block::List));
        out
    }

    fn list_item(&mut self, block: &NotionBlock) -> ListItem {
        ListItem {
            text: rich_text(block),
            children: self.list_children(block),
        }
    }

    /// 목록 항목 아래에는 목록 항목만 둘 수 있다.
    fn list_children(&mut self, parent: &NotionBlock) -> Vec<List> {
        let mut out = Vec::new();
        let mut lists = Lists::default();
        let mut siblings = Siblings::inside(parent);
        for block in &parent.children {
            match list_kind(block) {
                Some(kind) => {
                    let item = self.list_item(block);
                    out.extend(lists.push(kind, item));
                }
                None => {
                    out.extend(lists.finish());
                    self.unsupported(block, &siblings);
                }
            }
            siblings.passed(block);
        }
        out.extend(lists.finish());
        out
    }

    /// 인용·콜아웃의 줄. 안에 든 문단은 같은 상자 안의 줄로 잇는다. 문단이 아닌 블록은 둘 수 없다.
    fn quote_lines(&mut self, block: &NotionBlock) -> Vec<Vec<Inline>> {
        let mut lines = vec![rich_text(block)];
        let mut siblings = Siblings::inside(block);
        for child in &block.children {
            match child.kind.as_str() {
                "paragraph" => {
                    lines.push(rich_text(child));
                    self.indented(child);
                }
                _ => self.unsupported(child, &siblings),
            }
            siblings.passed(child);
        }
        lines
    }

    /// 문단 아래로 들여쓴 블록은 둘 수 없다. 모두 알린다.
    fn indented(&mut self, paragraph: &NotionBlock) {
        let mut siblings = Siblings::inside(paragraph);
        for child in &paragraph.children {
            self.unsupported(child, &siblings);
            siblings.passed(child);
        }
    }

    fn unsupported(&mut self, block: &NotionBlock, siblings: &Siblings) {
        let text = clue(block);
        let after = match text {
            Some(_) => None,
            None => siblings.after.clone(),
        };
        self.unsupported.push(Unsupported {
            kind: unsupported_kind(block),
            text,
            after,
            inside: siblings.inside.clone(),
        });
    }
}

/// 토글 제목은 제목 1~3이라도 지원하지 않는다(자식이 없어도 그렇다).
fn is_toggleable(block: &NotionBlock) -> bool {
    block
        .body
        .get("is_toggleable")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn unsupported_kind(block: &NotionBlock) -> String {
    match block.kind.as_str() {
        "unsupported" => block
            .body
            .get("block_type")
            .and_then(Value::as_str)
            .unwrap_or("unsupported")
            .to_owned(),
        kind if kind.starts_with("heading_") && is_toggleable(block) => format!("toggle_{kind}"),
        kind => kind.to_owned(),
    }
}

/// 단서 글자의 최대 길이(글자 수)
const CLUE_CHARS: usize = 30;

/// broco가 Notion에서 블록을 찾을 단서. 블록의 앞부분 글자, 제목, 수식, 파일 이름, 캡션,
/// 주소 차례로 블록에 있는 것을 쓴다. 글자는 앞 30자만 한 줄로 보이고, 주소는 query를 뗀다.
fn clue(block: &NotionBlock) -> Option<String> {
    let body = &block.body;
    let words = [
        plain_text(body.get("rich_text")),
        body.get("title").and_then(Value::as_str).map(str::to_owned),
        body.get("expression")
            .and_then(Value::as_str)
            .map(str::to_owned),
        body.get("name").and_then(Value::as_str).map(str::to_owned),
        plain_text(body.get("caption")),
    ];
    if let Some(words) = words
        .into_iter()
        .flatten()
        .map(|w| w.split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|w| !w.is_empty())
    {
        return Some(shorten(&words));
    }
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .or_else(|| file_url(body))?;
    let url = url.split(['?', '#']).next().unwrap_or(url);
    (!url.is_empty()).then(|| url.to_owned())
}

/// 리치 텍스트 배열의 보이는 글자
fn plain_text(rich_text: Option<&Value>) -> Option<String> {
    let items = rich_text?.as_array()?;
    Some(
        items
            .iter()
            .filter_map(|rt| rt.get("plain_text").and_then(Value::as_str))
            .collect(),
    )
}

fn shorten(words: &str) -> String {
    let mut chars = words.chars();
    let head: String = chars.by_ref().take(CLUE_CHARS).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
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
/// 주소를 넣지 않은 빈 북마크는 옮길 것이 없어 `None`이다.
fn bookmark(block: &NotionBlock) -> Option<Vec<Inline>> {
    let body: BookmarkBody = serde_json::from_value(block.body.clone()).unwrap_or_default();
    if body.url.is_empty() {
        return None;
    }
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
    Some(caption)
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
