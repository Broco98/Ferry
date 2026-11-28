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

use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde::Deserialize;
use url::Url;

use super::{Tistory, TistoryError};

/// 티스토리에 올린 그림의 참조(`kage@…`). 본문 자리표시자와 글 만들기의 `attachments`에 그대로 넣는다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedImage {
    pub reference: String,
}

#[derive(Deserialize)]
struct Attached {
    url: String,
    key: String,
    filename: String,
}

impl Tistory {
    /// 그림 파일 하나를 올린다. `mime`은 파일의 실제 형식(예: `image/png`)이다. 다시 보내지 않는다.
    pub async fn attach_image(
        &self,
        blog: &str,
        file_name: &str,
        mime: &str,
        bytes: Vec<u8>,
    ) -> Result<AttachedImage, TistoryError> {
        let part = Part::bytes(bytes)
            .file_name(file_name.to_owned())
            .mime_str(mime)
            .map_err(|e| TistoryError::Network(e.to_string()))?;
        let request = self
            .blog(Method::POST, blog, "manage/post/attach.json")?
            .multipart(Form::new().part("file", part));
        let attached: Attached = self.send(request).await?;
        reference(&attached).ok_or_else(|| {
            TistoryError::Decode(format!(
                "그림 올리기 응답의 주소가 key·filename과 맞지 않는다({})",
                attached.url
            ))
        })
    }
}

/// 응답 주소의 경로가 `/{key}/{filename}`으로 끝나고 서명 query가 있을 때만 참조를 만든다.
/// 서명은 응답 주소의 글자 그대로 쓴다(다시 인코딩하지 않는다).
fn reference(attached: &Attached) -> Option<AttachedImage> {
    Url::parse(&attached.url).ok()?;
    let (path, query) = attached.url.split_once('?')?;
    let query = query.split('#').next().filter(|q| !q.is_empty())?;
    let file = format!("{}/{}", attached.key, attached.filename);
    let matches = !attached.key.is_empty()
        && !attached.filename.is_empty()
        && path.ends_with(&format!("/{file}"));
    matches.then(|| AttachedImage {
        reference: format!("kage@{file}?{}", query.replace('&', "&amp;")),
    })
}
