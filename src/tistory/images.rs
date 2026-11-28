//! 그림 올리기: `POST https://{blog}.tistory.com/manage/post/attach.json`.
//!
//! 공식 문서가 없다. 요청·응답 모양과 참조 만드는 법은 `docs/research/tistory-automation.md` §3과 그 출처
//! (kim-se-hee/tistory-mcp `docs/api.md` §5.1~§5.4와 `docs/samples/publish-with-image-body.json`,
//! yonghyeonjee/test `pipeline/tistory_publish.py` `attachment_ref()`)를 따른다.
//!
//! - 요청은 multipart이고, 필드 이름은 `file`만 동작한다.
//! - 응답은 `{ name, url, key, filename, size }`다. `url`은 `https://blog.kakaocdn.net/dna/{key}/{filename}?{서명}`이다.
//! - 참조는 `kage@{key}/{filename}?{서명}`이고, 서명 query의 `&`는 `&amp;`로 쓴다. 이 참조를 본문 자리표시자와
//!   글 만들기의 `attachments`에 글자 하나까지 같게 넣어야 그림이 글에 붙는다. 서명 없이 `kage@{key}`만 넣으면 깨진다.
//! - 올린 그림을 지우는 요청은 만들지 않는다. 글에 붙지 않은 그림은 어디에도 보이지 않는다.
//! - 티스토리가 받는 그림 형식과 그 MIME도 여기서만 안다. 본체는 [`takes_image_extension`]과
//!   [`accepted_image_format`]으로 묻기만 한다.

use imagesize::ImageType;
use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde::Deserialize;
use url::Url;

use super::{Tistory, TistoryError};

/// 티스토리가 받는 그림 형식의 확장자(2026-11-26 시행 공지). 목록 밖은 모두 막힌다(SVG, HEIC, HEIF, DNG, PSD 등).
/// AVIF는 티스토리 웹 에디터가 바꿔 올려 줄 뿐이라, 직접 올리는 Ferry는 막힌 것으로 본다.
const ACCEPTED_EXTENSIONS: [&str; 11] = [
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "tiff", "tif", "jfif", "jpe", "ico",
];

/// 이 확장자(소문자, `.` 없이)의 그림을 티스토리가 받는가.
pub fn takes_image_extension(extension: &str) -> bool {
    ACCEPTED_EXTENSIONS.contains(&extension)
}

/// 티스토리가 받는 그림의 실제 형식.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageFormat {
    /// 이 형식의 확장자(소문자, `.` 없이)
    pub extension: &'static str,
    /// 올릴 때 붙이는 MIME
    mime: &'static str,
}

/// 파일 머리 바이트로 본 그림의 실제 형식. 티스토리가 받지 않는 형식이거나 알 수 없으면 없다.
/// 티스토리는 확장자가 아니라 이 실제 형식을 본다.
pub fn accepted_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    let (extension, mime) = match imagesize::image_type(bytes).ok()? {
        ImageType::Jpeg => ("jpg", "image/jpeg"),
        ImageType::Png => ("png", "image/png"),
        ImageType::Gif => ("gif", "image/gif"),
        ImageType::Bmp => ("bmp", "image/bmp"),
        ImageType::Webp => ("webp", "image/webp"),
        ImageType::Tiff => ("tiff", "image/tiff"),
        ImageType::Ico => ("ico", "image/x-icon"),
        _ => return None,
    };
    Some(ImageFormat { extension, mime })
}

/// 티스토리에 올린 그림. 본문 자리표시자와 글 만들기의 `attachments`에 같은 참조로 들어간다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedImage {
    /// 그림 올리기가 돌려준 참조(`kage@…`)
    pub reference: String,
    /// 올린 파일의 픽셀 크기(가로, 세로). 읽지 못하면 없다. 자리표시자에 넣는다
    pub size: Option<(u32, u32)>,
}

#[derive(Deserialize)]
struct Attached {
    url: String,
    key: String,
    filename: String,
}

impl Tistory {
    /// 그림 파일 하나를 올린다. `format`은 파일의 실제 형식([`accepted_image_format`])이다. 다시 보내지 않는다.
    pub async fn attach_image(
        &self,
        blog: &str,
        file_name: &str,
        format: ImageFormat,
        bytes: Vec<u8>,
    ) -> Result<AttachedImage, TistoryError> {
        let size = pixel_size(&bytes);
        let part = Part::bytes(bytes)
            .file_name(file_name.to_owned())
            .mime_str(format.mime)
            .map_err(|e| TistoryError::Network(e.to_string()))?;
        let request = self
            .blog(Method::POST, blog, "manage/post/attach.json")?
            .multipart(Form::new().part("file", part));
        let attached: Attached = self.send(request).await?;
        let reference = reference(&attached).ok_or_else(|| {
            TistoryError::Decode(format!(
                "그림 올리기 응답의 주소가 key·filename과 맞지 않는다({})",
                attached.url
            ))
        })?;
        Ok(AttachedImage { reference, size })
    }
}

/// 그림의 픽셀 크기(가로, 세로). 읽지 못하면 없다.
fn pixel_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let size = imagesize::blob_size(bytes).ok()?;
    let width = u32::try_from(size.width).ok()?;
    let height = u32::try_from(size.height).ok()?;
    (width > 0 && height > 0).then_some((width, height))
}

/// 응답 주소의 경로가 `/{key}/{filename}`으로 끝나고 서명 query가 있을 때만 참조를 만든다.
/// 서명은 응답 주소의 글자 그대로 쓴다(다시 인코딩하지 않는다).
fn reference(attached: &Attached) -> Option<String> {
    Url::parse(&attached.url).ok()?;
    let (path, query) = attached.url.split_once('?')?;
    let query = query.split('#').next().filter(|q| !q.is_empty())?;
    let file = format!("{}/{}", attached.key, attached.filename);
    let matches = !attached.key.is_empty()
        && !attached.filename.is_empty()
        && path.ends_with(&format!("/{file}"));
    matches.then(|| format!("kage@{file}?{}", query.replace('&', "&amp;")))
}
