use crate::models::ImageFile;

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(HeadingLevel, Vec<Inline>),
    List(List),
    Quote(Vec<Vec<Inline>>),
    Callout(Vec<Vec<Inline>>),
    Code(Code),
    Divider,
    Table(Table),
    Image(Image),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub file: ImageFile,
    pub width: u32,
    pub height: u32,
    pub caption: String,
}

pub fn images(blocks: &[Block]) -> Vec<ImageFile> {
    let mut files: Vec<ImageFile> = Vec::new();
    for block in blocks {
        if let Block::Image(image) = block
            && !files.contains(&image.file)
        {
            files.push(image.file.clone());
        }
    }
    files
}

pub fn characters(blocks: &[Block]) -> usize {
    blocks.iter().map(block_characters).sum()
}

pub const READING_CHARACTERS_PER_MINUTE: usize = 500;

pub fn reading_minutes(blocks: &[Block]) -> u32 {
    let minutes = characters(blocks).div_ceil(READING_CHARACTERS_PER_MINUTE);
    u32::try_from(minutes).unwrap_or(u32::MAX).max(1)
}

pub fn first_image(blocks: &[Block]) -> Option<&Image> {
    blocks.iter().find_map(|block| match block {
        Block::Image(image) => Some(image),
        _ => None,
    })
}

pub fn first_paragraph_text(blocks: &[Block]) -> Option<String> {
    blocks.iter().find_map(|block| match block {
        Block::Paragraph(text) => {
            let flat = plain_text(text);
            (!flat.is_empty()).then_some(flat)
        }
        _ => None,
    })
}

pub fn plain_text(text: &[Inline]) -> String {
    let joined: String = text.iter().map(|inline| inline.text.as_str()).collect();
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn block_characters(block: &Block) -> usize {
    match block {
        Block::Paragraph(text) | Block::Heading(_, text) => inline_characters(text),
        Block::List(list) => list_characters(list),
        Block::Quote(paragraphs) | Block::Callout(paragraphs) => paragraphs_characters(paragraphs),
        Block::Code(code) => code.text.chars().count(),
        Block::Divider => 0,
        Block::Table(table) => table
            .rows
            .iter()
            .flatten()
            .map(|cell| paragraphs_characters(&cell.paragraphs))
            .sum(),
        Block::Image(image) => image.caption.chars().count(),
    }
}

fn list_characters(list: &List) -> usize {
    list.items
        .iter()
        .map(|item| {
            inline_characters(&item.text) + item.children.iter().map(list_characters).sum::<usize>()
        })
        .sum()
}

fn paragraphs_characters(paragraphs: &[Vec<Inline>]) -> usize {
    paragraphs.iter().map(|text| inline_characters(text)).sum()
}

fn inline_characters(text: &[Inline]) -> usize {
    text.iter().map(|inline| inline.text.chars().count()).sum()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub rows: Vec<Vec<TableCell>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub header: bool,
    pub paragraphs: Vec<Vec<Inline>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    pub language: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    One,
    Two,
    Three,
}

#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub kind: ListKind,
    pub items: Vec<ListItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bulleted,
    Numbered { start: i32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub text: Vec<Inline>,
    pub children: Vec<List>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Inline {
    pub text: String,
    pub marks: Marks,
    pub link: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
}
