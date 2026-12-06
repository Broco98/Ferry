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
