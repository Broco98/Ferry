//! 그림 보관(`storage` 경계). 그림 파일의 바이트를 블로그마다 두고, 읽고, 지운다.
//!
//! 첫 버전은 서버 디스크다: `<그림 보관 폴더>/<블로그 ID>/<내용 해시>.<확장자>`.
//! 나중에 S3 호환 저장소로 바꿀 때 이 파일만 바꾼다. 밖에서는 블로그와 [`ImageFile`]로만 부르고,
//! 경로나 디스크를 모른다.
//!
//! 무엇을 보관하고 누가 여는지는 그림 서비스(`services::images`)가 정한다. 여기는 바이트만 다룬다.

use std::{
    io,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::models::{BlogId, ImageFile};

#[derive(Debug, Clone)]
pub struct Storage {
    root: PathBuf,
}

impl Storage {
    /// 서버 디스크의 이 폴더에 블로그별 폴더를 두고 보관한다.
    pub fn on_disk(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn blog_dir(&self, blog: BlogId) -> PathBuf {
        self.root.join(blog.as_uuid().to_string())
    }

    fn path(&self, blog: BlogId, file: &ImageFile) -> PathBuf {
        self.blog_dir(blog).join(file.name())
    }

    /// 이 블로그에 그림 파일을 둔다. 이미 있으면 그대로 둔다(이름이 내용 해시라 같은 이름은 같은 내용이다).
    ///
    /// 임시 파일에 다 쓴 뒤 이름을 바꾼다. 그래서 반쯤 쓴 파일이 그 이름으로 보이지 않는다.
    pub async fn put(&self, blog: BlogId, file: &ImageFile, bytes: &[u8]) -> io::Result<()> {
        let path = self.path(blog, file);
        if tokio::fs::try_exists(&path).await? {
            return Ok(());
        }
        let dir = self.blog_dir(blog);
        tokio::fs::create_dir_all(&dir).await?;
        let temp = dir.join(format!(".{}.{}.tmp", file.name(), Uuid::now_v7()));
        if let Err(e) = write_then_rename(&temp, &path, bytes).await {
            let _ = tokio::fs::remove_file(&temp).await;
            return Err(e);
        }
        Ok(())
    }

    /// 이 블로그의 그림 파일. 없으면 `None`.
    pub async fn read(&self, blog: BlogId, file: &ImageFile) -> io::Result<Option<Vec<u8>>> {
        match tokio::fs::read(self.path(blog, file)).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// 이 블로그의 그림 파일을 지운다. 이미 없으면 그대로 둔다.
    pub async fn remove(&self, blog: BlogId, file: &ImageFile) -> io::Result<()> {
        match tokio::fs::remove_file(self.path(blog, file)).await {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

async fn write_then_rename(temp: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    tokio::fs::write(temp, bytes).await?;
    tokio::fs::rename(temp, path).await
}
