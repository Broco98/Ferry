//! IR: 규격이 지원하는 블록과 글자 서식만 표현하는 중간 표현.
//!
//! Notion 어댑터가 Notion 블록을 이것으로 바꾸고, 도착지 렌더러가 이것을 도착지 형식으로 바꾼다.
//! 어느 쪽도 상대를 모른다. 나중에 글쓰기 출처가 바뀌어도 읽는 쪽만 바꾸면 된다.

/// 글 본문 블록 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(HeadingLevel, Vec<Inline>),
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
