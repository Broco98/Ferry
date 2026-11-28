//! 티스토리 에디터 HTML 렌더러. 에디터가 쓰는 `data-ke-*` 속성을 그대로 붙여야
//! 블로그의 `content.css`가 에디터로 쓴 글과 같게 보여 준다.

use super::Renderer;
use crate::ir::{Block, Code, HeadingLevel, Image, Inline, List, ListKind, Table};

pub struct TistoryRenderer<'a> {
    /// 본문 그림마다 차례대로, 티스토리에 올린 그림. 없으면(미리보기) 글쓰기 쪽 그림 주소를 그대로 쓴다.
    uploaded: Option<&'a [UploadedImage]>,
}

/// 티스토리에 올린 그림 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedImage {
    /// 그림 올리기가 돌려준 참조(`kage@…`). 글 만들기의 `attachments`에도 글자 하나까지 같게 넣는다.
    pub reference: String,
    /// 픽셀 크기(가로, 세로). 모르면 없다.
    pub size: Option<(u32, u32)>,
}

impl TistoryRenderer<'static> {
    /// 미리보기: 그림을 올리지 않으므로 글쓰기 쪽 그림 주소를 `img`에 그대로 쓴다.
    pub const PREVIEW: Self = Self { uploaded: None };
}

impl<'a> TistoryRenderer<'a> {
    /// 나르기: 본문 그림을 차례대로 `uploaded`의 그림 자리표시자로 쓴다. `uploaded`는 본문 그림 수만큼 있어야 한다.
    pub fn with_uploaded(uploaded: &'a [UploadedImage]) -> Self {
        Self {
            uploaded: Some(uploaded),
        }
    }
}

impl Renderer for TistoryRenderer<'_> {
    fn render(&self, blocks: &[Block]) -> String {
        let mut out = Vec::with_capacity(blocks.len());
        let mut images = 0;
        for block in blocks {
            out.push(match block {
                Block::Paragraph(inlines) => paragraph(inlines),
                Block::Heading(level, inlines) => heading(*level, inlines),
                Block::List(list) => {
                    let mut html = String::new();
                    list_html(&mut html, list, 1);
                    html
                }
                // Notion 인용은 왼쪽 세로줄 모양이라 슬라이스형(style2)이 가장 가깝다.
                Block::Quote(lines) => quote("style2", lines),
                Block::BoxQuote(lines) => quote("style3", lines),
                Block::Code(c) => code(c),
                Block::Table(t) => table(t),
                Block::Image(i) => {
                    let uploaded = self.uploaded.and_then(|u| u.get(images));
                    images += 1;
                    match uploaded {
                        Some(uploaded) => image_placeholder(uploaded, &i.caption),
                        None => image(i),
                    }
                }
                Block::Divider => {
                    r#"<hr contenteditable="false" data-ke-type="horizontalRule" data-ke-style="style1">"#
                        .to_owned()
                }
            });
        }
        out.join("\n")
    }
}

/// 하이라이트용 span은 넣지 않는다. 티스토리가 공개 화면에서 highlight.js로 칠한다.
/// 에디터는 `pre`에 `id="code_{시각}"`도 붙이지만, 보이는 모양과 상관없어 넣지 않는다.
/// 코드 캡션은 티스토리 코드 블록에 자리가 없어서 바로 아래 문단으로 둔다.
fn code(c: &Code) -> String {
    let lang = code_language(c.language.as_deref());
    let mut html = format!(
        r#"<pre class="{lang}" data-ke-language="{lang}" data-ke-type="codeblock"><code>{}</code></pre>"#,
        escape_text(&c.text)
    );
    if !c.caption.iter().all(|i| i.text.is_empty()) {
        html.push('\n');
        html.push_str(&paragraph(&c.caption));
    }
    html
}

/// 글쓰기 쪽(지금은 Notion) 언어 이름 → 티스토리(highlight.js) 언어 이름.
/// 모르는 이름은 언어 없음(`plaintext`)으로 낮춘다.
fn code_language(notion: Option<&str>) -> &str {
    let Some(name) = notion else {
        return "plaintext";
    };
    match name {
        "c++" => "cpp",
        "c#" => "csharp",
        "f#" => "fsharp",
        "objective-c" => "objectivec",
        "vb.net" | "visual basic" => "vbnet",
        "llvm ir" => "llvm",
        "docker" => "dockerfile",
        "markup" => "xml",
        "webassembly" => "wasm",
        // `rust`, `python`처럼 이름이 같은 것은 그대로 쓴다.
        // `java/c/c++/c#`, `ascii art`처럼 하나로 정할 수 없는 이름은 언어 없음으로 둔다.
        _ if name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') =>
        {
            name
        }
        _ => "plaintext",
    }
}

/// 티스토리에 올린 그림: 에디터가 쓰는 자리표시자 `[##_Image|{참조}|CDM|1.3|{json}_##]`. 티스토리가 공개 화면에서
/// 이것을 그림으로 바꾼다. 모양은 kim-se-hee/tistory-mcp `docs/api.md` §5.3의 에디터 실측 캡처를 따른다.
/// 자리표시자는 문단으로 감싸지 않는다(에디터 캡처가 그렇다). 참조는 받은 그대로 넣는다(`&amp;`가 이미 들어 있다).
/// 크기를 모르면 `widthOrigin`으로 둔다.
///
/// 캡션을 자리표시자 안에 넣는 방법은 알려진 것이 없다. 그래서 오픈소스(kyuob/postrail `src/tistory-format.js`,
/// yonghyeonjee/test `pipeline/tistory_publish.py` `image_html()`)처럼 자리표시자 바깥, 그림 바로 아래에 둔다.
/// 코드 캡션처럼 문단으로 둔다.
fn image_placeholder(uploaded: &UploadedImage, caption: &[Inline]) -> String {
    let (width, height, style) = match uploaded.size {
        Some((w, h)) => (w, h, "alignCenter"),
        None => (0, 0, "widthOrigin"),
    };
    let mut html = format!(
        r#"[##_Image|{}|CDM|1.3|{{"originWidth":{width},"originHeight":{height},"style":"{style}"}}_##]"#,
        uploaded.reference
    );
    if !caption.iter().all(|i| i.text.is_empty()) {
        html.push('\n');
        html.push_str(&paragraph(caption));
    }
    html
}

/// 그림과 캡션. 미리보기에서는 글쓰기 쪽 그림 주소를 그대로 쓴다.
fn image(i: &Image) -> String {
    let caption = if i.caption.iter().all(|c| c.text.is_empty()) {
        String::new()
    } else {
        format!("<figcaption>{}</figcaption>", inlines_html(&i.caption))
    };
    format!(
        r#"<figure><img src="{}">{caption}</figure>"#,
        escape_attr(&i.url)
    )
}

/// 첫 행 머리글은 `thead`의 `th`로, 첫 열 머리글은 행마다 첫 칸의 `th`로 둔다.
fn table(t: &Table) -> String {
    let mut html = String::from(
        r#"<table style="border-collapse: collapse; width: 100%;" data-ke-align="alignLeft" data-ke-style="style1">"#,
    );
    let (head, body) = match t.rows.split_first() {
        Some((first, rest)) if t.column_header => (Some(first), rest),
        _ => (None, t.rows.as_slice()),
    };
    if let Some(row) = head {
        html.push_str("<thead>");
        table_row(&mut html, row, |_| true);
        html.push_str("</thead>");
    }
    if !body.is_empty() {
        html.push_str("<tbody>");
        for row in body {
            table_row(&mut html, row, |i| t.row_header && i == 0);
        }
        html.push_str("</tbody>");
    }
    html.push_str("</table>");
    html
}

fn table_row(out: &mut String, cells: &[Vec<Inline>], is_header: impl Fn(usize) -> bool) {
    out.push_str("<tr>");
    for (i, cell) in cells.iter().enumerate() {
        let tag = if is_header(i) { "th" } else { "td" };
        out.push_str(&format!("<{tag}>{}</{tag}>", inlines_html(cell)));
    }
    out.push_str("</tr>");
}

/// 인용 상자. 줄은 `<br>`로 잇는다.
fn quote(style: &str, lines: &[Vec<Inline>]) -> String {
    let lines: Vec<String> = lines.iter().map(|l| inlines_html(l)).collect();
    format!(
        r#"<blockquote data-ke-style="{style}">{}</blockquote>"#,
        lines.join("<br>")
    )
}

/// 중첩 목록은 표준 HTML처럼 하위 목록을 바깥 항목의 `li` 안에 둔다.
/// 글머리 모양은 깊이(글머리·번호 목록을 함께 센다)에 따라 disc → circle → square다.
fn list_html(out: &mut String, list: &List, depth: usize) {
    let close = match list.kind {
        ListKind::Bulleted => {
            let kind = ["disc", "circle", "square"][depth.min(3) - 1];
            out.push_str(&format!(r#"<ul data-ke-list-type="{kind}">"#));
            "</ul>"
        }
        ListKind::Numbered { start } => {
            if start == 1 {
                out.push_str(r#"<ol data-ke-list-type="decimal">"#);
            } else {
                out.push_str(&format!(
                    r#"<ol start="{start}" data-ke-list-type="decimal">"#
                ));
            }
            "</ol>"
        }
    };
    for item in &list.items {
        out.push_str("<li>");
        out.push_str(&inlines_html(&item.text));
        for child in &item.children {
            list_html(out, child, depth + 1);
        }
        out.push_str("</li>");
    }
    out.push_str(close);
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

/// 링크가 같은 토막이 이어지면 `a` 하나로 묶는다. Notion은 링크 안에서 서식이 바뀌면 토막을 나눈다.
fn inlines_html(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for run in inlines.chunk_by(|a, b| a.link == b.link) {
        let link = &run[0].link;
        if let Some(href) = link {
            out.push_str(&format!(r#"<a href="{}">"#, escape_attr(href)));
        }
        for inline in run {
            marked_html(&mut out, inline);
        }
        if link.is_some() {
            out.push_str("</a>");
        }
    }
    out
}

/// 바깥부터 `strong > em > u > s > code` 차례로 감싼다. 링크는 그 바깥에 둔다.
fn marked_html(out: &mut String, inline: &Inline) {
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

    for tag in &tags {
        out.push_str(&format!("<{tag}>"));
    }
    out.push_str(&escape_text(&inline.text).replace('\n', "<br>"));
    for tag in tags.iter().rev() {
        out.push_str(&format!("</{tag}>"));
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
