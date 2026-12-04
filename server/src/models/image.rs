//! 그림 형식, 그림 파일 이름, 그림을 쓰는 문서.

use sha2::{Digest, Sha256};
use uuid::Uuid;

/// 그림을 쓰는 문서. 그림 사용 기록은 문서마다 따로 적는다(`services::images::record_uses`).
/// 같은 글이라도 지금 본문과 발행본은 다른 문서다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageUser {
    /// 영감 카드의 메모
    Card(Uuid),
    /// 글의 지금 본문. 글에 그림 넣기 티켓(#25)이 저장할 때 적는다.
    #[allow(dead_code)]
    PostBody(Uuid),
    /// 글의 발행본. 글에 그림 넣기(#25)·독자 그림 접근(#30) 티켓이 발행할 때 적는다.
    #[allow(dead_code)]
    PostPublished(Uuid),
}

/// 서버가 받는 그림 형식. 이 넷 밖의 형식은 `image_type_not_allowed`로 거절한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Gif,
}

impl ImageFormat {
    const ALL: [Self; 4] = [Self::Jpeg, Self::Png, Self::Webp, Self::Gif];

    /// 그림 파일 이름의 확장자.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Gif => "gif",
        }
    }

    /// 그림 응답의 `Content-Type`.
    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Gif => "image/gif",
        }
    }
}

/// 보관한 그림 파일. 이름이 `<내용 해시>.<확장자>`다. 내용 해시는 SHA-256(소문자 hex 64자)이다.
///
/// - 같은 내용은 같은 이름이다. 그래서 블로그 안에서 같은 그림은 하나로 보관한다.
/// - 그림 주소는 `/media/<이름>`이다. 메모와 본문의 그림 노드가 이 주소를 가리키고,
///   서버는 [`ImageFile::from_url`]로 문서가 어떤 그림을 쓰는지 안다.
/// - 이름은 [`ImageFile::of`]로 만들거나 [`ImageFile::parse`]로 읽은 것만 있다. 그래서 보관 경로에 넣어도 안전하다.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImageFile {
    hash: String,
    format: ImageFormat,
}

impl ImageFile {
    /// 그림 주소의 앞부분.
    pub const URL_PREFIX: &str = "/media/";

    /// 이 내용의 그림 파일.
    pub fn of(bytes: &[u8], format: ImageFormat) -> Self {
        Self {
            hash: hex::encode(Sha256::digest(bytes)),
            format,
        }
    }

    /// 파일 이름(`<내용 해시>.<확장자>`)을 읽는다. 그런 모양이 아니면 `None`.
    pub fn parse(name: &str) -> Option<Self> {
        let (hash, extension) = name.split_once('.')?;
        let is_hash = hash.len() == 64
            && hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let format = ImageFormat::ALL
            .into_iter()
            .find(|format| format.extension() == extension)?;
        is_hash.then(|| Self {
            hash: hash.to_owned(),
            format,
        })
    }

    /// 그림 주소(`/media/<이름>`)를 읽는다. 그런 모양이 아니면 `None`.
    pub fn from_url(url: &str) -> Option<Self> {
        Self::parse(url.strip_prefix(Self::URL_PREFIX)?)
    }

    pub fn format(&self) -> ImageFormat {
        self.format
    }

    /// 파일 이름: `<내용 해시>.<확장자>`
    pub fn name(&self) -> String {
        format!("{}.{}", self.hash, self.format.extension())
    }

    /// 그림 주소: `/media/<내용 해시>.<확장자>`
    pub fn url(&self) -> String {
        format!("{}{}", Self::URL_PREFIX, self.name())
    }
}
