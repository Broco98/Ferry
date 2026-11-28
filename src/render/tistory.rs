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
                Block::Paragraph(inlines) => {
                    format!(r#"<p data-ke-size="size16">{}</p>"#, inlines_html(inlines))
                }
                Block::Heading(level, inlines) => {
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
            });
        }
        out.join("\n")
    }
}

fn inlines_html(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        out.push_str(&inline.text);
    }
    out
}
