use serde::Deserialize;
use serde_json::{Map, Value};

use super::{
    ContentError,
    from_prosemirror::{PmMark, PmNode},
};
use crate::models::ImageFile;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Memo {
    pub search_text: String,
    pub images: Vec<ImageFile>,
}

pub fn read(doc: &Value) -> Result<Memo, ContentError> {
    let doc = PmNode::deserialize(doc).map_err(|e| ContentError::NotADocument(e.to_string()))?;
    if doc.kind != "doc" {
        return Err(ContentError::NotADocument(format!(
            "맨 위 노드가 {}이다",
            doc.kind
        )));
    }
    let mut memo = Memo::default();
    for (i, node) in doc.content.iter().enumerate() {
        if i > 0 {
            memo.search_text.push('\n');
        }
        block(node, &mut memo)?;
    }
    memo.search_text = memo.search_text.trim().to_owned();
    Ok(memo)
}

fn block(node: &PmNode, memo: &mut Memo) -> Result<(), ContentError> {
    match node.kind.as_str() {
        "paragraph" => node
            .content
            .iter()
            .try_for_each(|child| inline(child, memo)),
        "linkPreview" => link_preview(node, memo),
        "image" => {
            let file = image_file(node)?;
            if !memo.images.contains(&file) {
                memo.images.push(file);
            }
            Ok(())
        }
        other => Err(ContentError::UnsupportedNode {
            name: other.to_owned(),
            place: "메모",
        }),
    }
}

fn image_file(node: &PmNode) -> Result<ImageFile, ContentError> {
    let src = node.attrs.get("src").cloned().unwrap_or(Value::Null);
    src.as_str()
        .and_then(ImageFile::from_url)
        .ok_or(ContentError::InvalidAttr {
            node: "image",
            attr: "src",
            value: src,
        })
}

fn inline(node: &PmNode, memo: &mut Memo) -> Result<(), ContentError> {
    node.marks.iter().try_for_each(mark)?;
    match node.kind.as_str() {
        "text" => {
            let text = node
                .text
                .as_deref()
                .ok_or_else(|| ContentError::NotADocument("글자 노드에 text가 없다".into()))?;
            memo.search_text.push_str(text);
        }
        "hardBreak" => memo.search_text.push('\n'),
        other => {
            return Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "메모 문단 안",
            });
        }
    }
    Ok(())
}

fn mark(mark: &PmMark) -> Result<(), ContentError> {
    match mark.kind.as_str() {
        "link" => web_address(&mark.attrs, "link", "href").map(drop),
        other => Err(ContentError::UnsupportedMark(other.to_owned())),
    }
}

fn link_preview(node: &PmNode, memo: &mut Memo) -> Result<(), ContentError> {
    const NODE: &str = "linkPreview";
    let url = web_address(&node.attrs, NODE, "url")?;
    if !matches!(node.attrs.get("image_url"), None | Some(Value::Null)) {
        web_address(&node.attrs, NODE, "image_url")?;
    }
    let title = optional_text(&node.attrs, NODE, "title")?;
    optional_text(&node.attrs, NODE, "site_name")?;
    memo.search_text.push_str(title.unwrap_or(url));
    Ok(())
}

fn web_address<'a>(
    attrs: &'a Map<String, Value>,
    node: &'static str,
    attr: &'static str,
) -> Result<&'a str, ContentError> {
    match attrs.get(attr) {
        Some(Value::String(address))
            if url::Url::parse(address)
                .is_ok_and(|url| matches!(url.scheme(), "http" | "https")) =>
        {
            Ok(address)
        }
        other => Err(ContentError::InvalidAttr {
            node,
            attr,
            value: other.cloned().unwrap_or(Value::Null),
        }),
    }
}

fn optional_text<'a>(
    attrs: &'a Map<String, Value>,
    node: &'static str,
    attr: &'static str,
) -> Result<Option<&'a str>, ContentError> {
    match attrs.get(attr) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(ContentError::InvalidAttr {
            node,
            attr,
            value: other.clone(),
        }),
    }
}
