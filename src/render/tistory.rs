//! 티스토리 에디터 HTML 렌더러. 에디터가 쓰는 `data-ke-*` 속성을 그대로 붙여야
//! 블로그의 `content.css`가 에디터로 쓴 글과 같게 보여 준다.

use super::Renderer;
use crate::ir::{Block, HeadingLevel, Inline};

pub struct TistoryRenderer;

impl Renderer for TistoryRenderer {
    fn render(&self, blocks: &[Block]) -> String {
        let mut out = Vec::with_capacity(blocks.len());
        for block in blocks {
            out.push(match block {
                Block::Paragraph(inlines) => paragraph(inlines),
                Block::Heading(level, inlines) => heading(*level, inlines),
            });
        }
        out.join("\n")
    }
}

fn paragraph(inlines: &[Inline]) -> String {
    let inner = if inlines.iter().all(|i| i.text.is_empty()) {
        // 에디터가 빈 줄을 쓰는 방식
        "&nbsp;".to_owned()
    } else {
        inlines_html(inlines)
    };
    format!(r#"<p data-ke-size="size16">{inner}</p>"#)
}

fn heading(level: HeadingLevel, inlines: &[Inline]) -> String {
    // 에디터의 제목1·2·3. h1은 글 제목 자리라 본문에 쓰지 않는다.
    let (tag, size) = match level {
        HeadingLevel::One => ("h2", "size26"),
        HeadingLevel::Two => ("h3", "size23"),
        HeadingLevel::Three => ("h4", "size20"),
    };
    format!(
        r#"<{tag} data-ke-size="{size}">{}</{tag}>"#,
        inlines_html(inlines)
    )
}

fn inlines_html(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        inline_html(&mut out, inline);
    }
    out
}

/// 바깥부터 `a > strong > em > u > s > code` 차례로 감싼다.
fn inline_html(out: &mut String, inline: &Inline) {
    let m = inline.marks;
    let tags: Vec<&str> = [
        (m.bold, "strong"),
        (m.italic, "em"),
        (m.underline, "u"),
        (m.strikethrough, "s"),
        (m.code, "code"),
    ]
    .into_iter()
    .filter_map(|(on, tag)| on.then_some(tag))
    .collect();

    if let Some(href) = &inline.link {
        out.push_str(&format!(r#"<a href="{}">"#, escape_attr(href)));
    }
    for tag in &tags {
        out.push_str(&format!("<{tag}>"));
    }
    out.push_str(&escape_text(&inline.text).replace('\n', "<br>"));
    for tag in tags.iter().rev() {
        out.push_str(&format!("</{tag}>"));
    }
    if inline.link.is_some() {
        out.push_str("</a>");
    }
}

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_attr(s: &str) -> String {
    escape_text(s).replace('"', "&quot;")
}
