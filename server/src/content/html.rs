use std::collections::HashSet;

use super::{
    highlight,
    ir::{
        self, Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Table, TableCell,
    },
    is_allowed_link,
};

pub struct RenderedBody {
    pub html: String,
    pub sections: Vec<Section>,
}

pub struct Section {
    pub id: String,
    pub title: String,
    pub level: HeadingLevel,
}

const UNNAMED_SECTION_ID: &str = "제목";
const UNNAMED_CODE_LABEL: &str = "code";

pub fn render(blocks: &[Block], taken_ids: &[&str]) -> RenderedBody {
    let mut used_ids: HashSet<String> = taken_ids.iter().map(|id| (*id).to_owned()).collect();
    let mut sections = Vec::new();
    let mut html = String::new();
    for (i, b) in blocks.iter().enumerate() {
        if i > 0 {
            html.push('\n');
        }
        match b {
            Block::Heading(level, text) if is_section(*level) => {
                let title = ir::plain_text(text);
                let id = unused_id(section_slug(&title), &mut used_ids);
                heading(&mut html, *level, text, Some(id.as_str()));
                sections.push(Section {
                    id,
                    title,
                    level: *level,
                });
            }
            _ => block(&mut html, b),
        }
    }
    RenderedBody { html, sections }
}

fn is_section(level: HeadingLevel) -> bool {
    matches!(level, HeadingLevel::One | HeadingLevel::Two)
}

fn section_slug(title: &str) -> String {
    let mut slug = String::new();
    for c in title.to_lowercase().chars() {
        if c.is_alphanumeric() || c == '_' {
            slug.push(c);
        } else if (c.is_whitespace() || c == '-') && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() {
        UNNAMED_SECTION_ID.to_owned()
    } else {
        slug.to_owned()
    }
}

fn unused_id(slug: String, used: &mut HashSet<String>) -> String {
    let mut id = slug.clone();
    let mut suffix = 2;
    while used.contains(&id) {
        id = format!("{slug}-{suffix}");
        suffix += 1;
    }
    used.insert(id.clone());
    id
}

fn block(out: &mut String, block: &Block) {
    match block {
        Block::Paragraph(text) => paragraph(out, text),
        Block::Heading(level, text) => heading(out, *level, text, None),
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

fn heading(out: &mut String, level: HeadingLevel, text: &[Inline], id: Option<&str>) {
    let tag = match level {
        HeadingLevel::One => "h2",
        HeadingLevel::Two => "h3",
        HeadingLevel::Three => "h4",
    };
    match id {
        Some(id) => {
            out.push_str(&format!("<{tag} id=\""));
            escape_into(out, id);
            out.push_str("\"><a data-anchor href=\"#");
            escape_into(out, id);
            out.push_str("\" aria-hidden=\"true\" tabindex=\"-1\">#</a>");
        }
        None => out.push_str(&format!("<{tag}>")),
    }
    inlines(out, text);
    out.push_str(&format!("</{tag}>"));
}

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

fn code(out: &mut String, code: &Code) {
    out.push_str("<div data-code-block><div data-code-head>");
    match &code.language {
        Some(language) => {
            out.push_str("<span data-code-language>");
            escape_into(out, language);
            out.push_str("</span>");
        }
        None => out.push_str(&format!("<span>{UNNAMED_CODE_LABEL}</span>")),
    }
    out.push_str("<button type=\"button\" class=\"needs-js\" data-copy-code>복사</button></div>");
    out.push_str("<pre><code>");
    code_text(out, code);
    out.push_str("</code></pre></div>");
}

fn code_text(out: &mut String, code: &Code) {
    for token in highlight::tokens(code.language.as_deref(), &code.text) {
        match token.kind {
            Some(kind) => {
                out.push_str("<span class=\"");
                out.push_str(kind.class());
                out.push_str("\">");
                escape_into(out, token.text);
                out.push_str("</span>");
            }
            None => escape_into(out, token.text),
        }
    }
}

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
