//! IR: Ferry가 지원하는 블록과 글자 서식만 표현하는 중간 표현.
//!
//! 글쓰기 쪽(ProseMirror JSON)도, 내보내는 쪽(공개 페이지 HTML, 나르기)도 모른다.
//! `main` 이력의 옛 IR(`src/ir.rs`)을 옮겨 왔다.
//!
//! 평평한 블록 목록이다(#22 결정). 블록 안에 아무 블록이나 둘 수 없다.
//! 목록 항목 안의 하위 목록, 인용·콜아웃·표 칸 안의 문단처럼 아래 타입이 허락하는 것만 둔다.
//! 글쓰기 화면도 이 모양에 맞춰 스키마를 좁혔다(`frontend/src/editor/post-extensions.ts`).

use crate::models::ImageFile;

/// 본문 블록 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(HeadingLevel, Vec<Inline>),
    List(List),
    /// 인용. 문단마다 글자 토막 묶음 하나다.
    Quote(Vec<Vec<Inline>>),
    /// 콜아웃: 눈에 띄게 둔 상자. Ferry가 만든 노드다. 문단마다 글자 토막 묶음 하나다.
    Callout(Vec<Vec<Inline>>),
    Code(Code),
    /// 구분선
    Divider,
    Table(Table),
    /// 캡션 있는 그림. Ferry가 만든 노드(`figure`)다. 맨 위에만 둔다(목록·인용·표 칸 안에는 없다).
    Image(Image),
}

/// 캡션 있는 그림. 그림 주소(`/media/…`)가 가리키는 보관한 그림이다.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    /// 보관한 그림. 그림 주소는 [`ImageFile::url`]이다.
    pub file: ImageFile,
    /// 올릴 때 받은 가로·세로(픽셀). 공개 페이지가 `width`/`height`로 단다(그림을 받기 전에 자리를 잡게).
    pub width: u32,
    pub height: u32,
    /// 캡션. 서식 없는 글자다(#25 결정). 빈 글자면 캡션이 없다.
    pub caption: String,
}

/// 본문이 쓰는 그림들(나온 차례, 겹치지 않게). 글을 저장할 때 그림 사용 기록을 이것으로 다시 적는다.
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

/// 표. 칸을 합칠 수 없다(행마다 칸 수가 같다).
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub rows: Vec<Vec<TableCell>>,
}

/// 표 칸 하나. 머리글인지는 칸마다 정한다(첫 행 전체, 첫 열 전체, 또는 둘 다).
#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub header: bool,
    /// 문단마다 글자 토막 묶음 하나다. 빈 칸은 빈 문단 하나다.
    pub paragraphs: Vec<Vec<Inline>>,
}

/// 코드 블록. 글자 서식은 담지 않는다. 첫 버전은 색칠하지 않고 언어 이름만 보인다.
#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    /// 글쓰기 화면에서 고른 언어 이름(예: `rust`). 고르지 않았으면 `None`.
    /// 아무 글자나 올 수 있으므로 내보낼 때 이스케이프한다.
    pub language: Option<String>,
    /// 줄바꿈은 `\n`이다.
    pub text: String,
}

/// 제목은 1~3단계뿐이다. 공개 페이지에서는 글 제목이 `<h1>`이라 `<h2>`~`<h4>`가 된다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    One,
    Two,
    Three,
}

/// 글머리 목록이나 번호 목록 하나.
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub kind: ListKind,
    pub items: Vec<ListItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bulleted,
    /// 번호 목록. `start`는 첫 항목의 번호다(HTML `<ol start>`처럼 0이나 음수일 수 있다).
    Numbered {
        start: i32,
    },
}

/// 목록 항목 하나: 문단 하나와 그 아래 하위 목록들. 중첩은 항목 아래 목록으로만 표현한다.
#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub text: Vec<Inline>,
    pub children: Vec<List>,
}

/// 서식이 같은 글자 한 토막. 줄바꿈은 `text` 안의 `\n`이다.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Inline {
    pub text: String,
    pub marks: Marks,
    /// 링크 주소. http, https, mailto만 있다([`super::is_allowed_link`]).
    pub link: Option<String>,
}

/// 글자 서식. 링크는 [`Inline::link`]에 따로 둔다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
}
