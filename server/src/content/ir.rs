//! IR: Ferry가 지원하는 블록과 글자 서식만 표현하는 중간 표현.
//!
//! 글쓰기 쪽(ProseMirror JSON)도, 내보내는 쪽(공개 페이지 HTML, 나르기)도 모른다.
//! `main` 이력의 옛 IR(`src/ir.rs`)을 옮겨 오면서, 지금 글쓰기 화면이 켠 것만 남겼다.
//! 목록·인용·콜아웃·코드·구분선·표는 #23이, 그림은 #25가 더한다.

/// 본문 블록 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(HeadingLevel, Vec<Inline>),
}

/// 제목은 1~3단계뿐이다. 공개 페이지에서는 글 제목이 `<h1>`이라 `<h2>`~`<h4>`가 된다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    One,
    Two,
    Three,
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
