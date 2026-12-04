//! IR → 공개 페이지 HTML.

use super::ir::Block;

/// 본문 블록들을 HTML로 바꾼다. 블록 사이는 줄바꿈 하나다.
pub fn render(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        if !out.is_empty() {
            out.push('\n');
        }
        match block {
            Block::Paragraph(inlines) => {
                out.push_str("<p>");
                for inline in inlines {
                    escape_into(&mut out, &inline.text);
                }
                out.push_str("</p>");
            }
            _ => todo!("나머지 블록"),
        }
    }
    out
}

/// 글자를 HTML로 이스케이프해 덧붙인다. 속성 값에도 그대로 쓴다(`"`와 `'`도 바꾼다).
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
