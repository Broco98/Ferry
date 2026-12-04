//! IR → 공개 페이지 HTML.
//!
//! - 글 제목이 `<h1>`이라 본문의 제목 1~3단계는 `<h2>`~`<h4>`다.
//! - 글자와 속성 값은 모두 이스케이프한다([`escape_into`]). 그래서 템플릿은 이 HTML을 그대로(`|safe`) 넣는다.
//! - 링크는 http, https, mailto만 `<a>`로 낸다([`super::is_allowed_link`]). 아니면 글자만 낸다.
//!   저장할 때도 같은 검사로 거절하지만, 렌더러도 다시 거른다.
//! - 클래스 대신 `data-*` 속성으로 블록을 표시한다(콜아웃 `aside[data-callout]`은 글쓰기 화면과 같다).
//!   모양은 `frontend/src/public.css`가 정한다.
//!
//! 블록마다 함수 하나다. 블록을 더하면 [`block`]의 match에 팔 하나와 함수 하나를 더한다.

use super::{
    ir::{Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Table, TableCell},
    is_allowed_link,
};

/// 본문 블록들을 HTML로 바꾼다. 블록 사이는 줄바꿈 하나다.
pub fn render(blocks: &[Block]) -> String {
    let mut out = String::new();
    for (i, b) in blocks.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        block(&mut out, b);
    }
    out
}

fn block(out: &mut String, block: &Block) {
    match block {
        Block::Paragraph(text) => paragraph(out, text),
        Block::Heading(level, text) => heading(out, *level, text),
        Block::List(l) => list(out, l),
        Block::Quote(paragraphs) => {
            out.push_str("<blockquote>");
            paragraphs.iter().for_each(|p| paragraph(out, p));
            out.push_str("</blockquote>");
        }
        Block::Callout(paragraphs) => {
            out.push_str("<aside data-callout>");
            paragraphs.iter().for_each(|p| paragraph(out, p));
            out.push_str("</aside>");
        }
        Block::Code(c) => code(out, c),
        Block::Divider => out.push_str("<hr>"),
        Block::Table(t) => table(out, t),
        Block::Image(i) => image(out, i),
    }
}

fn paragraph(out: &mut String, text: &[Inline]) {
    out.push_str("<p>");
    inlines(out, text);
    out.push_str("</p>");
}

fn heading(out: &mut String, level: HeadingLevel, text: &[Inline]) {
    let tag = match level {
        HeadingLevel::One => "h2",
        HeadingLevel::Two => "h3",
        HeadingLevel::Three => "h4",
    };
    out.push_str(&format!("<{tag}>"));
    inlines(out, text);
    out.push_str(&format!("</{tag}>"));
}

/// 목록. 하위 목록은 바깥 항목의 `<li>` 안에 둔다. 번호 목록이 1부터가 아니면 `start`를 단다.
fn list(out: &mut String, list: &List) {
    let close = match list.kind {
        ListKind::Bulleted => {
            out.push_str("<ul>");
            "</ul>"
        }
        ListKind::Numbered { start: 1 } => {
            out.push_str("<ol>");
            "</ol>"
        }
        ListKind::Numbered { start } => {
            out.push_str(&format!("<ol start=\"{start}\">"));
            "</ol>"
        }
    };
    list.items.iter().for_each(|item| list_item(out, item));
    out.push_str(close);
}

fn list_item(out: &mut String, item: &ListItem) {
    out.push_str("<li>");
    inlines(out, &item.text);
    item.children.iter().for_each(|child| list(out, child));
    out.push_str("</li>");
}

/// 코드 블록: 색칠하지 않는다. 언어를 골랐으면 그 이름을 글자로 보인다.
fn code(out: &mut String, code: &Code) {
    out.push_str("<div data-code-block>");
    if let Some(language) = &code.language {
        out.push_str("<div data-code-language>");
        escape_into(out, language);
        out.push_str("</div>");
    }
    out.push_str("<pre><code>");
    escape_into(out, &code.text);
    out.push_str("</code></pre></div>");
}

/// 표. 첫 행이 모두 머리글이면 `<thead>`에 둔다. 머리글 칸은 `<th>`, 칸 안의 문단은 `<p>`다.
/// 휴대폰에서 옆으로 밀어 볼 수 있게 `div[data-table]`로 감싼다.
fn table(out: &mut String, table: &Table) {
    out.push_str("<div data-table><table>");
    let head_row = table
        .rows
        .first()
        .filter(|row| !row.is_empty() && row.iter().all(|c| c.header));
    let body = if let Some(row) = head_row {
        out.push_str("<thead>");
        table_row(out, row);
        out.push_str("</thead>");
        &table.rows[1..]
    } else {
        &table.rows[..]
    };
    if !body.is_empty() {
        out.push_str("<tbody>");
        body.iter().for_each(|row| table_row(out, row));
        out.push_str("</tbody>");
    }
    out.push_str("</table></div>");
}

fn table_row(out: &mut String, cells: &[TableCell]) {
    out.push_str("<tr>");
    for cell in cells {
        let tag = if cell.header { "th" } else { "td" };
        out.push_str(&format!("<{tag}>"));
        cell.paragraphs.iter().for_each(|p| paragraph(out, p));
        out.push_str(&format!("</{tag}>"));
    }
    out.push_str("</tr>");
}

/// 그림: `<figure><img src width height loading="lazy" alt=""><figcaption>캡션</figcaption></figure>`.
///
/// - 올릴 때 받은 가로·세로를 단다. 그림을 받기 전에 자리를 잡아 글이 밀리지 않는다.
/// - `loading="lazy"`: 화면에 보일 때 받는다.
/// - 캡션은 서식 없는 글자다. 비면 `<figcaption>`을 뺀다.
/// - `alt`는 비운다. 캡션이 그림을 설명하므로 화면 낭독기가 같은 말을 두 번 읽지 않게 한다.
fn image(out: &mut String, image: &Image) {
    out.push_str("<figure><img src=\"");
    escape_into(out, &image.file.url());
    out.push_str(&format!(
        "\" width=\"{}\" height=\"{}\" loading=\"lazy\" alt=\"\">",
        image.width, image.height
    ));
    if !image.caption.is_empty() {
        out.push_str("<figcaption>");
        escape_into(out, &image.caption);
        out.push_str("</figcaption>");
    }
    out.push_str("</figure>");
}

/// 글자 토막들. 링크 주소가 같은 토막이 이어지면 `<a>` 하나로 묶는다
/// (Tiptap은 링크 안에서 서식이 바뀌면 글자 노드를 나눈다).
fn inlines(out: &mut String, text: &[Inline]) {
    for chunk in text.chunk_by(|a, b| a.link == b.link) {
        match chunk[0]
            .link
            .as_deref()
            .filter(|href| is_allowed_link(href))
        {
            Some(href) => {
                out.push_str("<a href=\"");
                escape_into(out, href);
                out.push_str("\">");
                chunk.iter().for_each(|inline| marked(out, inline));
                out.push_str("</a>");
            }
            None => chunk.iter().for_each(|inline| marked(out, inline)),
        }
    }
}

/// 서식 있는 글자 한 토막. 서식은 바깥부터 굵게 > 기울임 > 밑줄 > 취소선 > 인라인 코드다. 줄바꿈은 `<br>`다.
fn marked(out: &mut String, inline: &Inline) {
    let marks = inline.marks;
    let tags: Vec<&str> = [
        (marks.bold, "strong"),
        (marks.italic, "em"),
        (marks.underline, "u"),
        (marks.strikethrough, "s"),
        (marks.code, "code"),
    ]
    .into_iter()
    .filter_map(|(on, tag)| on.then_some(tag))
    .collect();
    for tag in &tags {
        out.push_str(&format!("<{tag}>"));
    }
    for (i, line) in inline.text.split('\n').enumerate() {
        if i > 0 {
            out.push_str("<br>");
        }
        escape_into(out, line);
    }
    for tag in tags.iter().rev() {
        out.push_str(&format!("</{tag}>"));
    }
}

/// 글자를 HTML로 이스케이프해 덧붙인다. 속성 값(언제나 `"`로 감싼다)에도 그대로 쓴다.
fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::ir::Marks;

    fn link(text: &str, href: &str) -> Inline {
        Inline {
            text: text.into(),
            marks: Marks::default(),
            link: Some(href.into()),
        }
    }

    /// 저장할 때 거르는 링크가 (옛 데이터 등으로) 발행본에 남아 있어도 렌더러가 다시 거른다.
    #[test]
    fn 허락하지_않은_링크는_글자만_낸다() {
        let blocks = [Block::Paragraph(vec![
            link("위험", "javascript:alert(1)"),
            link("상대", "/posts/1"),
            link("안전", "https://example.com"),
        ])];

        assert_eq!(
            render(&blocks),
            "<p>위험상대<a href=\"https://example.com\">안전</a></p>"
        );
    }
}
