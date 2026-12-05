use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageUser {
    Card(Uuid),
    PostBody(Uuid),
    PostPublished(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Gif,
}

impl ImageFormat {
    const ALL: [Self; 4] = [Self::Jpeg, Self::Png, Self::Webp, Self::Gif];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Gif => "gif",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Gif => "image/gif",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImageFile {
    hash: String,
    format: ImageFormat,
}

impl ImageFile {
    pub const URL_PREFIX: &str = "/media/";

    pub fn of(bytes: &[u8], format: ImageFormat) -> Self {
        Self {
            hash: hex::encode(Sha256::digest(bytes)),
            format,
        }
    }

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

    pub fn from_url(url: &str) -> Option<Self> {
        Self::parse(url.strip_prefix(Self::URL_PREFIX)?)
    }

    pub fn format(&self) -> ImageFormat {
        self.format
    }

    pub fn name(&self) -> String {
        format!("{}.{}", self.hash, self.format.extension())
    }

    pub fn url(&self) -> String {
        format!("{}{}", Self::URL_PREFIX, self.name())
    }
}
