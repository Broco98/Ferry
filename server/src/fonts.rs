include!(concat!(env!("OUT_DIR"), "/font_files.rs"));

pub struct FontFile {
    pub bytes: &'static [u8],
    pub content_type: &'static str,
}

pub fn find(path: &str) -> Option<FontFile> {
    let bytes = FONT_FILES
        .iter()
        .find(|(served, _)| *served == path)
        .map(|(_, bytes)| *bytes)?;
    let content_type = match path.rsplit_once('.')?.1 {
        "woff2" => "font/woff2",
        "css" => "text/css; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        _ => return None,
    };
    Some(FontFile {
        bytes,
        content_type,
    })
}
