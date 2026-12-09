mod from_prosemirror;
mod highlight;
pub mod html;
pub mod ir;
pub mod memo;

pub use from_prosemirror::{ContentError, from_prosemirror};

pub fn is_allowed_link(href: &str) -> bool {
    url::Url::parse(href).is_ok_and(|url| matches!(url.scheme(), "http" | "https" | "mailto"))
}
