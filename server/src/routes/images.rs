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

const MULTIPART_OVERHEAD_BYTES: usize = 64 * 1024;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/images",
        post(upload).layer(DefaultBodyLimit::max(MAX_BYTES + MULTIPART_OVERHEAD_BYTES)),
    )
}

pub fn media_router() -> Router<AppState> {
    Router::new().route("/media/{file}", get(media))
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct UploadedImage {
    pub id: Uuid,
    pub url: String,
    pub width: i32,
    pub height: i32,
}

const FILE_FIELD: &str = "file";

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

fn read_error(e: MultipartError) -> ApiError {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::new(ErrorCode::ImageTooLarge, "그림은 10MB까지다")
    } else {
        ApiError::validation(format!("multipart를 읽지 못했다: {}", e.body_text()))
    }
}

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
        request_blog: request_blog.0,
        owner_blog: match owner {
            Ok(owner) => owner.map(|owner| owner.blog),
            Err(e) => return e.into_response(),
        },
    };
    match services::images::open(&state.pool, &state.storage, viewer, &file).await {
        Ok(Some(bytes)) => (
            [
                (header::CONTENT_TYPE, file.format().mime()),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (header::CACHE_CONTROL, "private, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        Ok(None) => pages::not_found(State(state), request_blog).await,
        Err(e) => e.into_response(),
    }
}
