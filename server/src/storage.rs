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
    pub fn on_disk(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn blog_dir(&self, blog: BlogId) -> PathBuf {
        self.root.join(blog.as_uuid().to_string())
    }

    fn path(&self, blog: BlogId, file: &ImageFile) -> PathBuf {
        self.blog_dir(blog).join(file.name())
    }

    pub async fn put(&self, blog: BlogId, file: &ImageFile, bytes: &[u8]) -> io::Result<()> {
        let path = self.path(blog, file);
        let same_content_already_stored = tokio::fs::try_exists(&path).await?;
        if same_content_already_stored {
            return Ok(());
        }
        let dir = self.blog_dir(blog);
        tokio::fs::create_dir_all(&dir).await?;
        let temp = dir.join(format!(".{}.{}.tmp", file.name(), Uuid::now_v7()));
        if let Err(e) = write_whole_then_rename(&temp, &path, bytes).await {
            let _ = tokio::fs::remove_file(&temp).await;
            return Err(e);
        }
        Ok(())
    }

    pub async fn read(&self, blog: BlogId, file: &ImageFile) -> io::Result<Option<Vec<u8>>> {
        match tokio::fs::read(self.path(blog, file)).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn remove(&self, blog: BlogId, file: &ImageFile) -> io::Result<()> {
        match tokio::fs::remove_file(self.path(blog, file)).await {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

async fn write_whole_then_rename(temp: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    tokio::fs::write(temp, bytes).await?;
    tokio::fs::rename(temp, path).await
}
