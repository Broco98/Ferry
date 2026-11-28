//! 티스토리에 나르기 전 글 본문 검사: 지원하지 않는 블록과, 티스토리가 받지 않는 그림 형식.
//! `preview`와 `carry`가 나르기 전 검사([`Ferry::check_body`])로 같이 쓴다.
//!
//! 그림 형식은 그림 주소의 확장자로 본다. 확장자가 없는 그림은 그것만 내려받아 파일의 실제 형식으로 본다.
//! `carry`는 나를 때 그림을 모두 내려받아 실제 형식으로 한 번 더 본다([`downloaded_image_format`]).
//! 티스토리는 확장자가 아니라 실제 형식을 본다.

use imagesize::ImageType;
use reqwest::header::CONTENT_TYPE;
use url::Url;

use super::{Ferry, Problem};
use crate::{
    ir::{Block, Image},
    notion::{Converted, Unsupported},
};

/// 검사한 본문.
pub(super) struct Body {
    pub blocks: Vec<Block>,
    /// 본문 그림마다 차례대로, 검사에서 내려받은 파일. 주소에 확장자가 없는 그림만 있다.
    /// `carry`는 이 파일을 다시 내려받지 않고 그대로 올린다
    pub downloaded: Vec<Option<Downloaded>>,
}

/// 내려받은 그림 파일.
pub(super) struct Downloaded {
    pub bytes: Vec<u8>,
    pub content_type: Option<String>,
}

/// 본문 그림들(차례대로).
pub(super) fn images(blocks: &[Block]) -> impl Iterator<Item = &Image> {
    blocks.iter().filter_map(|b| match b {
        Block::Image(image) => Some(image),
        _ => None,
    })
}

impl Ferry {
    /// 본문에서 걸린 것을 모두 모은다. 첫 번째에서 멈추지 않는다: 지원하지 않는 블록, 그다음 그림 차례대로.
    /// 주소에 확장자가 없는 그림은 내려받아 실제 형식으로 보고, 내려받지 못하면 형식을 알 수 없다고 알린다.
    pub(super) async fn check_body(&self, body: Converted) -> (Body, Vec<Problem>) {
        let mut problems: Vec<Problem> = body.unsupported.into_iter().map(Problem::from).collect();
        let mut downloaded = Vec::new();
        for image in images(&body.blocks) {
            let file_name = file_name(&image.url);
            let file = match extension(&file_name) {
                Some(format) if is_tistory_format(&format) => None,
                Some(format) => {
                    problems.push(unsupported_image(image, Some(format), file_name));
                    None
                }
                None => match self.download(&image.url).await {
                    Ok(file) => {
                        match downloaded_image_format(
                            image,
                            &file.bytes,
                            file.content_type.as_deref(),
                        ) {
                            Ok(_) => Some(file),
                            Err(problem) => {
                                problems.push(problem);
                                None
                            }
                        }
                    }
                    Err(_) => {
                        problems.push(unsupported_image(image, None, file_name));
                        None
                    }
                },
            };
            downloaded.push(file);
        }
        (
            Body {
                blocks: body.blocks,
                downloaded,
            },
            problems,
        )
    }

    /// 그림 주소에서 파일을 한 번 받는다. Notion에 올린 그림의 주소는 서명된 주소라 토큰을 보내지 않는다.
    /// 받지 못하면 그 까닭(예: "그림 주소가 404을(를) 돌려줬다")이다.
    pub(super) async fn download(&self, url: &str) -> Result<Downloaded, String> {
        let response = self.http.get(url).send().await.map_err(download_error)?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("그림 주소가 {}을(를) 돌려줬다", status.as_u16()));
        }
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|t| t.to_str().ok())
            .map(str::to_owned);
        let bytes = response.bytes().await.map_err(download_error)?;
        Ok(Downloaded {
            bytes: bytes.to_vec(),
            content_type,
        })
    }
}

fn download_error(e: reqwest::Error) -> String {
    if e.is_timeout() {
        "그림 주소가 응답하지 않았다(시간 초과)".into()
    } else {
        format!("그림 주소에 닿지 못했다: {e}")
    }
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

/// 티스토리가 받는 그림의 실제 형식.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ImageFormat {
    /// 이 형식의 확장자(소문자, `.` 없이)
    pub extension: &'static str,
    pub mime: &'static str,
}

impl ImageFormat {
    /// 티스토리에 올릴 파일 이름. 그림 주소의 파일 이름을 쓰되, 받는 형식의 확장자가 없으면 실제 형식의 확장자를 붙인다.
    pub(super) fn upload_name(self, image: &Image) -> String {
        let name = file_name(&image.url);
        let name = if name.is_empty() || name.contains('/') {
            "image".to_owned()
        } else {
            name
        };
        if extension(&name).as_deref().is_some_and(is_tistory_format) {
            name
        } else {
            format!("{name}.{}", self.extension)
        }
    }
}

/// 내려받은 그림 파일의 실제 형식. 파일 머리 바이트가 티스토리가 받는 형식의 것이 아니면 걸린 것으로 돌려준다.
/// 걸린 그림의 형식 이름은 응답 `Content-Type`(예: `image/svg+xml`이면 `svg`)에서, 그것이 없으면 주소의 확장자에서
/// 읽는다. 받는 형식의 이름은 실제 형식이 아니므로 쓰지 않는다. 둘 다 없으면 `format`이 없다.
pub(super) fn downloaded_image_format(
    image: &Image,
    bytes: &[u8],
    content_type: Option<&str>,
) -> Result<ImageFormat, Problem> {
    let (extension, mime) = match imagesize::image_type(bytes) {
        Ok(ImageType::Jpeg) => ("jpg", "image/jpeg"),
        Ok(ImageType::Png) => ("png", "image/png"),
        Ok(ImageType::Gif) => ("gif", "image/gif"),
        Ok(ImageType::Bmp) => ("bmp", "image/bmp"),
        Ok(ImageType::Webp) => ("webp", "image/webp"),
        Ok(ImageType::Tiff) => ("tiff", "image/tiff"),
        Ok(ImageType::Ico) => ("ico", "image/x-icon"),
        _ => {
            let file_name = file_name(&image.url);
            let format = content_type
                .and_then(format_of_content_type)
                .or_else(|| extension(&file_name))
                .filter(|f| !is_tistory_format(f));
            return Err(unsupported_image(image, format, file_name));
        }
    };
    Ok(ImageFormat { extension, mime })
}

/// 응답 `Content-Type`이 말하는 그림 형식: `image/svg+xml` → `svg`, `image/heic` → `heic`, `image/x-xcf` → `xcf`.
/// 그림이 아니면(예: `application/octet-stream`) 없다.
fn format_of_content_type(content_type: &str) -> Option<String> {
    let mime = content_type.split(';').next()?.trim().to_ascii_lowercase();
    let subtype = mime.strip_prefix("image/")?;
    let subtype = subtype.strip_prefix("x-").unwrap_or(subtype);
    let subtype = subtype.split('+').next()?;
    (!subtype.is_empty()).then(|| subtype.to_owned())
}

fn is_tistory_format(format: &str) -> bool {
    TISTORY_IMAGE_FORMATS.contains(&format)
}

/// 파일 이름의 확장자(소문자). 없으면 없다.
fn extension(file_name: &str) -> Option<String> {
    file_name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
}

fn unsupported_image(image: &Image, format: Option<String>, file_name: String) -> Problem {
    let caption: String = image.caption.iter().map(|i| i.text.as_str()).collect();
    let caption = caption.trim();
    Problem::UnsupportedImageFormat {
        format,
        file_name,
        caption: (!caption.is_empty()).then(|| caption.to_owned()),
    }
}

/// 주소 경로의 마지막 조각을 퍼센트 디코딩한 것. 경로가 비었거나 주소가 아니면 받은 그대로다.
pub(super) fn file_name(url: &str) -> String {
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
