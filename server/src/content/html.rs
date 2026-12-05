use super::{
    ir::{Block, Code, HeadingLevel, Image, Inline, List, ListItem, ListKind, Table, TableCell},
    is_allowed_link,
};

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
