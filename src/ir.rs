//! IR: 규격이 지원하는 블록과 글자 서식만 표현하는 중간 표현.
//!
//! Notion 어댑터가 Notion 블록을 이것으로 바꾸고, 도착지 렌더러가 이것을 도착지 형식으로 바꾼다.
//! 어느 쪽도 상대를 모른다. 나중에 글쓰기 출처가 바뀌어도 읽는 쪽만 바꾸면 된다.

/// 글 본문 블록 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(HeadingLevel, Vec<Inline>),
    List(List),
    /// 인용. 줄마다 글자 토막 묶음 하나다.
    Quote(Vec<Vec<Inline>>),
    /// 박스 인용. 콜아웃이 아이콘과 배경색을 버리고 이것으로 바뀐다.
    BoxQuote(Vec<Vec<Inline>>),
    Code(Code),
    Divider,
    Table(Table),
    Image(Image),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    /// 글쓰기 쪽의 그림 주소. 만료되는 주소일 수 있다.
    pub url: String,
    pub caption: Vec<Inline>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// 첫 행이 머리글이다.
    pub column_header: bool,
    /// 첫 열이 머리글이다.
    pub row_header: bool,
    /// 행마다 칸, 칸마다 글자 토막. 빈 칸은 빈 묶음이다.
    pub rows: Vec<Vec<Vec<Inline>>>,
}

/// 코드 블록. 글자 서식은 담지 않는다.
#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    /// 글쓰기 쪽이 붙인 언어 이름(예: `rust`, `c++`). 언어가 없으면 `None`.
    /// 도착지의 언어 이름으로 바꾸는 일은 렌더러가 한다.
    pub language: Option<String>,
    /// 줄바꿈은 `\n`이다.
    pub text: String,
    pub caption: Vec<Inline>,
}

/// 글머리 목록이나 번호 목록 하나. 이어진 항목을 모두 담는다.
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub kind: ListKind,
    pub items: Vec<ListItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bulleted,
    /// 번호 목록. `start`는 첫 항목의 번호다.
    Numbered {
        start: u32,
    },
}

/// 목록 항목 하나. 중첩은 항목 아래 목록으로만 표현한다.
#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub text: Vec<Inline>,
    pub children: Vec<List>,
}

/// 규격의 제목은 1~3단계뿐이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    One,
    Two,
    Three,
}

/// 서식이 같은 글자 한 토막. 줄바꿈은 `text` 안의 `\n`이다.
#[derive(Debug, Clone, PartialEq)]
pub struct Inline {
    pub text: String,
    pub marks: Marks,
    /// 링크 주소
    pub link: Option<String>,
}

/// 규격의 글자 서식. 링크는 [`Inline::link`]에 따로 둔다. 색은 규격에 없어서 담지 않는다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
}
