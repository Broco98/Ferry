//! 그림 나르기: 본문 그림을 내려받아 실제 형식을 보고 티스토리에 올린다. 티스토리 나르기가 글을 만들기 바로 전에 한다.
//!
//! Notion에 올린 그림의 주소는 1시간이면 만료된다. 그래서 그림은 한 번의 나르기 안에서 내려받아 곧바로 올린다.
//!
//! 1. 그림을 모두 내려받는다. 하나라도 받지 못하면 아무것도 올리지 않는다.
//! 2. 내려받은 그림의 실제 형식을 모두 본다. 티스토리가 받지 않는 형식이 있으면 아무것도 올리지 않고 걸린 것을 모두 돌려준다.
//! 3. 하나씩 올린다. 하나라도 실패하면 거기서 멈추고 글을 만들지 않는다. 이미 올린 그림은 그대로 둔다
//!    (티스토리에서 그림을 지우는 요청은 만들지 않는다. 글에 붙지 않은 그림은 어디에도 보이지 않는다).

use reqwest::header::CONTENT_TYPE;

use super::{
    Ferry, Problem,
    body_check::{ImageFormat, downloaded_image_format, file_name},
    carry_tistory::LOG_IN_AGAIN,
};
use crate::{
    ir::{Block, Image},
    render::UploadedImage,
    tistory::{Tistory, TistoryError},
};

/// 그림을 티스토리에 올리지 못했다.
pub(super) enum ImagesNotCarried {
    /// 내려받은 그림 가운데 티스토리가 받지 않는 형식이 있다. 아무것도 올리지 않았다.
    Problems(Vec<Problem>),
    /// 내려받거나 올리지 못했다. 이유와 할 일.
    Failed(String),
}

/// 내려받은 그림 파일.
struct Downloaded {
    bytes: Vec<u8>,
    content_type: Option<String>,
}

impl Ferry {
    /// 본문 그림을 차례대로 티스토리 `blog`에 올린다. 돌려준 것은 본문 그림과 같은 차례다.
    pub(super) async fn carry_images(
        &self,
        tistory: &Tistory,
        blog: &str,
        body: &[Block],
    ) -> Result<Vec<UploadedImage>, ImagesNotCarried> {
        let images: Vec<&Image> = body
            .iter()
            .filter_map(|b| match b {
                Block::Image(image) => Some(image),
                _ => None,
            })
            .collect();

        let mut downloaded = Vec::with_capacity(images.len());
        for image in &images {
            let file = self.download(&image.url).await.map_err(|why| {
                ImagesNotCarried::Failed(format!(
                    "그림 `{}`을(를) 내려받지 못해 티스토리에 아무것도 올리지 않았다({why}). 다시 부탁하면 다시 내려받는다. 바깥 주소 그림이면 그 주소가 살아 있는지 보고, 살아 있지 않으면 그림을 Notion에 직접 올려라.",
                    file_name(&image.url)
                ))
            })?;
            downloaded.push(file);
        }

        let mut formats: Vec<ImageFormat> = Vec::with_capacity(images.len());
        let mut problems = Vec::new();
        for (image, file) in images.iter().zip(&downloaded) {
            match downloaded_image_format(image, &file.bytes, file.content_type.as_deref()) {
                Ok(format) => formats.push(format),
                Err(problem) => problems.push(problem),
            }
        }
        if !problems.is_empty() {
            return Err(ImagesNotCarried::Problems(problems));
        }

        let mut uploaded = Vec::with_capacity(images.len());
        for ((image, file), format) in images.iter().zip(downloaded).zip(formats) {
            let size = pixel_size(&file.bytes);
            let name = format.upload_name(image);
            let attached = tistory
                .attach_image(blog, &name, format.mime, file.bytes)
                .await
                .map_err(|e| ImagesNotCarried::Failed(upload_failed(&name, uploaded.len(), e)))?;
            uploaded.push(UploadedImage {
                reference: attached.reference,
                size,
            });
        }
        Ok(uploaded)
    }

    /// 그림 주소에서 파일을 한 번 받는다. Notion에 올린 그림의 주소는 서명된 주소라 토큰을 보내지 않는다.
    /// 받지 못하면 그 까닭(예: "그림 주소가 404을(를) 돌려줬다")이다.
    async fn download(&self, url: &str) -> Result<Downloaded, String> {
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

/// 그림의 픽셀 크기(가로, 세로). 읽지 못하면 없다.
fn pixel_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let size = imagesize::blob_size(bytes).ok()?;
    let width = u32::try_from(size.width).ok()?;
    let height = u32::try_from(size.height).ok()?;
    (width > 0 && height > 0).then_some((width, height))
}

/// 그림 올리기가 실패한 이유와 할 일. 앞서 올린 그림은 티스토리에 남는다.
fn upload_failed(name: &str, already: usize, e: TistoryError) -> String {
    let left = if already == 0 {
        String::new()
    } else {
        format!(
            " 앞서 올린 그림 {already}개는 티스토리에 그대로 남는다(글에 붙지 않아 보이는 곳은 없다)."
        )
    };
    let then = match e {
        TistoryError::SessionExpired => LOG_IN_AGAIN,
        _ => "다시 부탁하면 그림을 처음부터 다시 올린다.",
    };
    format!("그림 `{name}`을(를) 티스토리에 올리지 못해 글을 만들지 않았다({e}).{left} {then}")
}
