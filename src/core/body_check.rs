//! 티스토리에 나르기 전 글 본문 검사: 지원하지 않는 블록과, 티스토리가 받지 않는 그림 형식.
//! `preview`와 `carry`가 같이 쓴다.

use url::Url;

use super::Problem;
use crate::{
    ir::{Block, Image},
    notion::{Converted, Unsupported},
};

/// 본문에서 걸린 것을 모두 모은다. 첫 번째에서 멈추지 않는다.
pub(super) fn body_problems(body: &Converted) -> Vec<Problem> {
    let mut problems: Vec<Problem> = body
        .unsupported
        .iter()
        .cloned()
        .map(Problem::from)
        .collect();
    problems.extend(body.blocks.iter().filter_map(|block| match block {
        Block::Image(image) => image_problem(image),
        _ => None,
    }));
    problems
}

impl From<Unsupported> for Problem {
    fn from(u: Unsupported) -> Self {
        Problem::UnsupportedBlock {
            block_type: u.kind,
            text: u.text,
            after: u.after,
            inside: u.inside,
        }
    }
}

/// 티스토리가 받는 그림 형식(2026-11-26 시행 공지). 목록 밖은 모두 막힌다(SVG, HEIC, HEIF, DNG, PSD 등).
/// AVIF는 티스토리 웹 에디터가 바꿔 올려 줄 뿐이라, 직접 올리는 Ferry는 막힌 것으로 본다.
const TISTORY_IMAGE_FORMATS: [&str; 11] = [
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "tiff", "tif", "jfif", "jpe", "ico",
];

/// 형식은 주소 경로의 확장자로 본다. 서명된 주소의 query에 확장자처럼 보이는 글자가 섞일 수 있어
/// query는 보지 않는다. 확장자가 없으면 주소로 형식을 알 수 없으므로 그것도 알린다.
fn image_problem(image: &Image) -> Option<Problem> {
    let file_name = file_name(&image.url);
    let format = file_name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty());
    if format
        .as_deref()
        .is_some_and(|f| TISTORY_IMAGE_FORMATS.contains(&f))
    {
        return None;
    }
    let caption: String = image.caption.iter().map(|i| i.text.as_str()).collect();
    let caption = caption.trim();
    Some(Problem::UnsupportedImageFormat {
        format,
        file_name,
        caption: (!caption.is_empty()).then(|| caption.to_owned()),
    })
}

/// 주소 경로의 마지막 조각을 퍼센트 디코딩한 것. 경로가 비었거나 주소가 아니면 받은 그대로다.
fn file_name(url: &str) -> String {
    let last = Url::parse(url)
        .ok()
        .and_then(|u| u.path_segments()?.next_back().map(str::to_owned));
    match last {
        Some(segment) if !segment.is_empty() => percent_decode(&segment),
        _ => url.to_owned(),
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], escaped) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
