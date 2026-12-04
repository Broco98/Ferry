//! 그림 API와 그림 주소.
//!
//! - 그림 올리기 `POST /api/images`: 로그인한 주인만 부른다([`router`]를 `owner_api`에 더한다).
//! - 그림 주소 `GET /media/<내용 해시>.<확장자>`: 로그인하지 않아도 부른다([`media_router`]를 루트에 더한다).
//!   누가 어떤 그림을 여는지는 `services::images::open`이 정한다. 열 수 없거나 없는 그림은
//!   모르는 주소와 같은 404 페이지다(숨긴 그림이 있다는 사실도 드러나지 않게).

use axum::{
    Router,
    extract::{
        DefaultBodyLimit, Multipart, Path, State,
        multipart::{MultipartError, MultipartRejection},
    },
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    error::{ApiError, ErrorCode},
    models::{ImageFile, Owner},
    routes::{AppState, blog::RequestBlog, json::Json, pages},
    services::{
        self,
        images::{MAX_BYTES, Viewer},
    },
};

/// `/api` 아래의 그림 API.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/images",
        // axum의 본문 한도(기본 2MB)를 그림 한도에 multipart 머리 몫을 더해 늘린다.
        // 한도를 넘은 본문은 읽다가 끊기고 `image_too_large`가 된다([`read_error`]).
        post(upload).layer(DefaultBodyLimit::max(MAX_BYTES + 64 * 1024)),
    )
}

/// 그림 주소. 루트 라우터에 더한다(안 그러면 모르는 주소의 404 페이지가 된다).
pub fn media_router() -> Router<AppState> {
    Router::new().route("/media/{file}", get(media))
}

/// 올린 그림. 메모나 본문의 그림 노드에 `url`, `width`, `height`를 넣는다.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct UploadedImage {
    pub id: Uuid,
    /// 그림 주소 `/media/<내용 해시>.<확장자>`
    pub url: String,
    /// 그림 헤더에서 읽은 가로·세로(픽셀)
    pub width: i32,
    pub height: i32,
}

/// 본문(multipart)에서 그림을 담는 칸의 이름.
const FILE_FIELD: &str = "file";

/// `POST /api/images`(multipart, `file` 칸 하나): 그림을 검사하고 보관한다.
///
/// - 새로 보관했으면 201, 블로그에 같은 그림이 이미 있었으면 200과 그 그림.
/// - 10MB 넘음, 4천만 픽셀 넘음 `image_too_large`. JPEG, PNG, WebP, GIF가 아님 `image_type_not_allowed`.
/// - multipart가 아니거나 `file` 칸이 없으면 `validation`.
async fn upload(
    State(state): State<AppState>,
    owner: Owner,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<UploadedImage>), ApiError> {
    let mut multipart =
        multipart.map_err(|_| ApiError::validation("multipart/form-data 본문이 아니다"))?;
    let bytes = loop {
        let Some(field) = multipart.next_field().await.map_err(read_error)? else {
            return Err(ApiError::validation(format!(
                "그림을 담은 {FILE_FIELD} 칸이 없다"
            )));
        };
        if field.name() == Some(FILE_FIELD) {
            break field.bytes().await.map_err(read_error)?;
        }
    };
    let uploaded = services::images::upload(
        &state.pool,
        &state.storage,
        state.clock.as_ref(),
        owner.blog,
        &bytes,
    )
    .await?;
    let status = if uploaded.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(UploadedImage {
            id: uploaded.image.id,
            url: uploaded.file.url(),
            width: uploaded.image.width,
            height: uploaded.image.height,
        }),
    ))
}

/// multipart를 읽다 난 오류. 본문 한도를 넘었으면 `image_too_large`, 그 밖은 `validation`.
fn read_error(e: MultipartError) -> ApiError {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::new(ErrorCode::ImageTooLarge, "그림은 10MB까지다")
    } else {
        ApiError::validation(format!("multipart를 읽지 못했다: {}", e.body_text()))
    }
}

/// `GET /media/<내용 해시>.<확장자>`
async fn media(
    State(state): State<AppState>,
    request_blog: RequestBlog,
    owner: Result<Option<Owner>, ApiError>,
    Path(name): Path<String>,
) -> Response {
    let Some(file) = ImageFile::parse(&name) else {
        return pages::not_found(State(state), request_blog).await;
    };
    let viewer = Viewer {
        blog: request_blog.0,
        owner: match owner {
            Ok(owner) => owner.map(|owner| owner.blog),
            Err(e) => return e.into_response(),
        },
    };
    match services::images::open(&state.pool, &state.storage, viewer, &file).await {
        Ok(Some(bytes)) => (
            [
                (header::CONTENT_TYPE, file.format().mime()),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                // 주인과 독자 모두 그 브라우저만 들고 있게 한다. 공용 캐시(프록시, CDN)는 두지 않는다:
                // 글을 비공개로 바꾸거나 지우면 독자에게 바로 404여야 하고, 같은 주소가 로그인에 따라 다르게 답한다.
                (header::CACHE_CONTROL, "private, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        Ok(None) => pages::not_found(State(state), request_blog).await,
        Err(e) => e.into_response(),
    }
}
