//! 그림: 올리기(검사하고 보관하기), 그림 요청 판정.
//!
//! - 올리기([`upload`]): 서버는 올라온 파일을 믿지 않는다. 다시 인코딩하지 않고 검사만 한다.
//! - 보관: 파일은 [`Storage`] 경계 뒤에, 목록과 크기는 `images` 표에 둔다. 파일 이름은 내용 해시다([`ImageFile`]).
//! - 그림 사용 기록: 어느 문서([`ImageUser`]: 카드, 글의 지금 본문, 글의 발행본)가 어느 그림을 쓰는지.
//!   문서를 저장(발행)할 때 [`record_uses`]로 다시 적고, 문서를 지울 때 [`release`]로 정리한다.
//! - 그림 요청 판정([`open`]): 누가 어떤 그림을 열 수 있는지는 여기 한 곳에서 정한다.

use sqlx::{PgConnection, PgPool};

use crate::{
    clock::Clock,
    error::{ApiError, ErrorCode},
    models::{BlogId, ImageFile, ImageFormat, ImageUser},
    repositories::{self, images::ImageRow},
    storage::Storage,
};

/// 그림 파일 크기 한도: 10MB. 처음 정한 값이라 바꿀 수 있다.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// 픽셀 수 한도: 헤더의 가로×세로가 4천만까지. 처음 정한 값이라 바꿀 수 있다.
pub const MAX_PIXELS: u64 = 40_000_000;

/// 올린 그림. `created`는 이번에 새로 보관했는지다(같은 그림이 이미 있었으면 `false`).
pub struct Uploaded {
    pub image: ImageRow,
    pub file: ImageFile,
    pub created: bool,
}

/// 그림을 검사하고 이 블로그에 보관한다. 블로그에 같은 그림이 이미 있으면 그 그림을 준다.
///
/// 어느 쪽이든 그림은 "올렸지만 아직 어느 문서에도 저장하지 않은 그림"이 되어, 문서에 저장하기 전에는
/// 정리([`release`])하지 않는다. 이미 다른 문서가 쓰는 그림을 새 문서에 다시 올린 뒤, 새 문서를 저장하기 전에
/// 옛 문서를 지워도 그림이 남는다.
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
    // 행을 지운 그림의 파일 지우기([`Released::remove_files`])와 끼어들지 않게 한다.
    repositories::images::lock_file(&mut *tx, blog, &name).await?;
    // 파일을 먼저 둔다. 행을 적다 실패하면 아무도 가리키지 않는 파일만 남는다(행만 있고 파일이 없는 것보다 낫다).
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

/// 검사를 거친 그림의 형식과 크기(헤더에서 읽은 것).
struct Inspected {
    format: ImageFormat,
    width: i32,
    height: i32,
}

/// 올라온 파일을 검사한다. 디코딩하지 않고 파일 크기와 헤더만 본다.
///
/// - 크기: [`MAX_BYTES`]까지. 넘으면 `image_too_large`
/// - 형식: 파일 앞부분(매직 바이트)으로 JPEG, PNG, WebP, GIF만. 올린 쪽이 말한 형식은 보지 않는다.
///   아니거나 헤더를 읽지 못하면 `image_type_not_allowed`
/// - 픽셀 수: 헤더의 가로×세로가 [`MAX_PIXELS`]까지. 넘으면 `image_too_large`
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
    // usize 곱은 넘칠 수 있다. u64로 곱한다(넘으면 한도를 넘은 것이다).
    let pixels = u64::try_from(size.width)
        .ok()
        .zip(u64::try_from(size.height).ok())
        .and_then(|(w, h)| w.checked_mul(h));
    if pixels.is_none_or(|pixels| pixels > MAX_PIXELS) {
        return Err(too_large("그림은 4천만 픽셀까지다"));
    }
    // 4천만 픽셀 안이면 한 변도 4천만 안이라 i32에 든다.
    let width = i32::try_from(size.width).map_err(|_| too_large("그림이 너무 넓다"))?;
    let height = i32::try_from(size.height).map_err(|_| too_large("그림이 너무 높다"))?;
    Ok(Inspected {
        format,
        width,
        height,
    })
}

/// 이 문서의 그림 사용 기록을 다시 적는다: 문서가 지금 쓰는 그림들로 바꾼다.
/// 문서를 저장(발행)하는 트랜잭션에서 부른다. 문서에서 빠진 그림은 지우지 않는다(문서를 지울 때만 정리한다).
///
/// 이 블로그에 없는 그림(올리지 않았거나 다른 블로그의 그림)은 적지 않는다. 그런 그림은 주인도 열 수 없다.
///
/// 카드나 글의 지금 본문이 새로 쓰게 된 그림은 "올렸지만 아직 어느 문서에도 저장하지 않은 그림"에서 뺀다
/// (이제 문서를 지울 때 정리한다). 발행본은 이미 저장한 본문을 굳힌 것이라 빼지 않는다.
pub async fn record_uses(
    conn: &mut PgConnection,
    blog: BlogId,
    user: ImageUser,
    files: &[ImageFile],
) -> Result<(), ApiError> {
    let names: Vec<String> = files.iter().map(ImageFile::name).collect();
    let newly_used = repositories::images::set_uses(&mut *conn, blog, user, &names).await?;
    if !matches!(user, ImageUser::PostPublished(_)) {
        repositories::images::mark_saved(&mut *conn, blog, &newly_used).await?;
    }
    Ok(())
}

/// 문서를 지울 때, 지우는 트랜잭션에서 부른다. 그 문서들의 그림 사용 기록을 지우고,
/// 사용 기록이 하나도 남지 않은 그림(다른 카드나 글이 쓰지 않는 그림)의 행을 지운다.
/// 올렸지만 아직 어느 문서에도 저장하지 않은 그림([`upload`])은 지우지 않는다.
///
/// 문서 행을 지우기 전에 부른다(문서 행을 지우면 사용 기록도 함께 지워져 어느 그림을 썼는지 모른다).
/// 파일은 커밋한 뒤에 [`Released::remove_files`]로 지운다. 커밋이 실패해도 파일은 남는다.
pub async fn release(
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

/// 행을 지운 그림. 트랜잭션을 커밋한 뒤 파일을 지운다.
#[must_use = "커밋한 뒤 remove_files로 파일을 지운다"]
pub struct Released {
    blog: BlogId,
    files: Vec<ImageFile>,
}

impl Released {
    /// 그림 파일을 지운다. 지우지 못한 파일은 로그만 남긴다(행은 이미 없으니 아무도 열 수 없다).
    ///
    /// 커밋한 뒤 파일을 지우기 전에 같은 그림을 다시 올렸으면(행이 다시 생겼으면) 그 파일은 지우지 않는다.
    /// 올리기([`upload`])와 같은 잠금을 잡고 행을 보므로, 다시 올린 그림의 파일을 지우는 일이 없다.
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
    repositories::images::lock_file(&mut *tx, blog, &name).await?;
    if repositories::images::by_file_name(&mut *tx, blog, &name)
        .await?
        .is_none()
    {
        storage.remove(blog, file).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// 그림을 여는 사람.
pub struct Viewer {
    /// 요청의 블로그(`routes::blog::RequestBlog`): 그림 주소가 가리키는 블로그.
    pub blog: BlogId,
    /// 로그인한 주인의 블로그. 로그인하지 않았으면 `None`(독자).
    pub owner: Option<BlogId>,
}

/// 그림 요청 판정. 열 수 있으면 그 그림의 바이트, 아니면 `None`(404)이다.
///
/// - 로그인한 주인: 자기 블로그의 그림을 모두 연다.
/// - 독자: 요청의 블로그에서 공개 글의 발행본이 쓰는 그림만 연다. 영감 카드, 초안, 글의 지금 본문
///   (아직 다시 발행하지 않은 그림), 비공개 글의 발행본이 쓰는 그림은 열지 못한다.
///   로그인한 주인이 다른 블로그의 공개 글을 볼 때도 이 규칙을 탄다.
pub async fn open(
    pool: &PgPool,
    storage: &Storage,
    viewer: Viewer,
    file: &ImageFile,
) -> Result<Option<Vec<u8>>, ApiError> {
    let name = file.name();
    // 로그인한 주인: 자기 블로그에 있는 그림
    if let Some(blog) = viewer.owner
        && repositories::images::by_file_name(pool, blog, &name)
            .await?
            .is_some()
    {
        return read(storage, blog, file).await;
    }
    // 독자: 요청의 블로그에서 공개 글의 발행본이 쓰는 그림
    if repositories::images::is_published(pool, viewer.blog, &name).await? {
        return read(storage, viewer.blog, file).await;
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
