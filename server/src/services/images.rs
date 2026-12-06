use sqlx::{PgConnection, PgPool};

use crate::{
    clock::Clock,
    error::{ApiError, ErrorCode},
    models::{BlogId, ImageFile, ImageFormat, ImageUser},
    repositories::{self, images::ImageRow},
    storage::Storage,
};

pub const MAX_BYTES: usize = 10 * 1024 * 1024;

pub const MAX_PIXELS: u64 = 40_000_000;

pub struct Uploaded {
    pub image: ImageRow,
    pub file: ImageFile,
    pub created: bool,
}

pub async fn upload(
    pool: &PgPool,
    storage: &Storage,
    clock: &dyn Clock,
    blog: BlogId,
    bytes: &[u8],
) -> Result<Uploaded, ApiError> {
    let checked = inspect(bytes)?;
    let file = ImageFile::of(bytes, checked.format);
    let name = file.name();
    let mut tx = pool.begin().await?;
    repositories::images::lock_file_until_commit(&mut *tx, blog, &name).await?;
    storage
        .put(blog, &file, bytes)
        .await
        .map_err(|e| ApiError::internal(format!("그림 {name}을 보관하지 못했다: {e}")))?;
    let uploaded = repositories::images::upload(
        &mut *tx,
        blog,
        &name,
        checked.width,
        checked.height,
        clock.now(),
    )
    .await?;
    tx.commit().await?;
    Ok(Uploaded {
        image: uploaded.image,
        file,
        created: uploaded.created,
    })
}

struct Inspected {
    format: ImageFormat,
    width: i32,
    height: i32,
}

fn inspect(bytes: &[u8]) -> Result<Inspected, ApiError> {
    let too_large = |message: &str| ApiError::new(ErrorCode::ImageTooLarge, message);
    let not_allowed = || {
        ApiError::new(
            ErrorCode::ImageTypeNotAllowed,
            "JPEG, PNG, WebP, GIF만 받는다",
        )
    };
    if bytes.len() > MAX_BYTES {
        return Err(too_large("그림은 10MB까지다"));
    }
    let format = match imagesize::image_type(bytes).map_err(|_| not_allowed())? {
        imagesize::ImageType::Jpeg => ImageFormat::Jpeg,
        imagesize::ImageType::Png => ImageFormat::Png,
        imagesize::ImageType::Webp => ImageFormat::Webp,
        imagesize::ImageType::Gif => ImageFormat::Gif,
        _ => return Err(not_allowed()),
    };
    let size = imagesize::blob_size(bytes).map_err(|_| not_allowed())?;
    if size.width == 0 || size.height == 0 {
        return Err(not_allowed());
    }
    let pixels = u64::try_from(size.width)
        .ok()
        .zip(u64::try_from(size.height).ok())
        .and_then(|(w, h)| w.checked_mul(h));
    if pixels.is_none_or(|pixels| pixels > MAX_PIXELS) {
        return Err(too_large("그림은 4천만 픽셀까지다"));
    }
    let width = i32::try_from(size.width).map_err(|_| too_large("그림이 너무 넓다"))?;
    let height = i32::try_from(size.height).map_err(|_| too_large("그림이 너무 높다"))?;
    Ok(Inspected {
        format,
        width,
        height,
    })
}

pub async fn record_uses(
    conn: &mut PgConnection,
    blog: BlogId,
    user: ImageUser,
    files: &[ImageFile],
) -> Result<(), ApiError> {
    let names: Vec<String> = files.iter().map(ImageFile::name).collect();
    let newly_used = repositories::images::set_uses(&mut *conn, blog, user, &names).await?;
    let published_copy_of_saved_body = matches!(user, ImageUser::PostPublished(_));
    if !published_copy_of_saved_body {
        repositories::images::mark_saved(&mut *conn, blog, &newly_used).await?;
    }
    Ok(())
}

pub async fn release_before_delete(
    conn: &mut PgConnection,
    blog: BlogId,
    users: &[ImageUser],
) -> Result<Released, ApiError> {
    let mut used = Vec::new();
    for &user in users {
        used.extend(repositories::images::delete_uses(&mut *conn, blog, user).await?);
    }
    let names = repositories::images::delete_unused(&mut *conn, blog, &used).await?;
    Ok(Released {
        blog,
        files: names
            .iter()
            .filter_map(|name| ImageFile::parse(name))
            .collect(),
    })
}

#[must_use = "커밋한 뒤 remove_files로 파일을 지운다"]
pub struct Released {
    blog: BlogId,
    files: Vec<ImageFile>,
}

impl Released {
    pub async fn remove_files(self, pool: &PgPool, storage: &Storage) {
        for file in self.files {
            if let Err(e) = remove_file(pool, storage, self.blog, &file).await {
                tracing::warn!("그림 파일 {}을 지우지 못했다: {e}", file.name());
            }
        }
    }
}

async fn remove_file(
    pool: &PgPool,
    storage: &Storage,
    blog: BlogId,
    file: &ImageFile,
) -> anyhow::Result<()> {
    let name = file.name();
    let mut tx = pool.begin().await?;
    repositories::images::lock_file_until_commit(&mut *tx, blog, &name).await?;
    if repositories::images::by_file_name(&mut *tx, blog, &name)
        .await?
        .is_none()
    {
        storage.remove(blog, file).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub struct Viewer {
    pub request_blog: BlogId,
    pub owner_blog: Option<BlogId>,
}

pub async fn open(
    pool: &PgPool,
    storage: &Storage,
    viewer: Viewer,
    file: &ImageFile,
) -> Result<Option<Vec<u8>>, ApiError> {
    let name = file.name();
    if let Some(owner_blog) = viewer.owner_blog
        && repositories::images::by_file_name(pool, owner_blog, &name)
            .await?
            .is_some()
    {
        return read(storage, owner_blog, file).await;
    }
    if repositories::images::is_used_by_public_post(pool, viewer.request_blog, &name).await? {
        return read(storage, viewer.request_blog, file).await;
    }
    Ok(None)
}

async fn read(
    storage: &Storage,
    blog: BlogId,
    file: &ImageFile,
) -> Result<Option<Vec<u8>>, ApiError> {
    storage
        .read(blog, file)
        .await
        .map_err(|e| ApiError::internal(format!("그림 {}을 읽지 못했다: {e}", file.name())))
}
