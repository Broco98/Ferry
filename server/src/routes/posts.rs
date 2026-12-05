use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    error::ApiError,
    models::{Owner, PostState},
    repositories::posts::{PostRow, PostSummaryRow},
    routes::{AppState, json::Json, path::Path, query::Query},
    services::{self, posts::PostEdit},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/posts", get(list).post(create))
        .route("/posts/{id}", get(read).put(update).delete(remove))
        .route("/posts/{id}/publish", post(publish))
        .route("/posts/{id}/unpublish", post(unpublish))
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    state: Option<PostState>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct PostList {
    pub posts: Vec<PostSummary>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct PostSummary {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub updated_at: DateTime<Utc>,
    pub number: Option<i64>,
    pub has_changes: bool,
}

impl From<PostSummaryRow> for PostSummary {
    fn from(row: PostSummaryRow) -> Self {
        Self {
            id: row.id,
            state: row.state,
            title: row.title,
            updated_at: row.updated_at,
            number: row.number,
            has_changes: row.has_changes,
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Post {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    #[ts(type = "Record<string, unknown>")]
    pub body: Value,
    pub category_id: Option<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub number: Option<i64>,
    pub published_on: Option<NaiveDate>,
    pub has_changes: bool,
}

impl From<PostRow> for Post {
    fn from(row: PostRow) -> Self {
        Self {
            id: row.id,
            state: row.state,
            title: row.title,
            body: row.body,
            category_id: row.category_id,
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
            number: row.number,
            published_on: row.published_on,
            has_changes: row.has_changes,
        }
    }
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct UpdatePostRequest {
    pub title: String,
    #[ts(type = "Record<string, unknown>")]
    pub body: Value,
    pub category_id: Option<Uuid>,
    pub version: i64,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct PublishRequest {
    pub version: i64,
}

async fn list(
    State(state): State<AppState>,
    owner: Owner,
    Query(query): Query<ListQuery>,
) -> Result<Json<PostList>, ApiError> {
    let posts = services::posts::list(&state.pool, owner.blog, query.state).await?;
    Ok(Json(PostList {
        posts: posts.into_iter().map(PostSummary::from).collect(),
    }))
}

async fn create(
    State(state): State<AppState>,
    owner: Owner,
) -> Result<(StatusCode, Json<Post>), ApiError> {
    let post = services::posts::create(&state.pool, state.clock.as_ref(), owner.blog).await?;
    Ok((StatusCode::CREATED, Json(post.into())))
}

async fn read(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<Json<Post>, ApiError> {
    let post = services::posts::get(&state.pool, owner.blog, id).await?;
    Ok(Json(post.into()))
}

async fn update(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePostRequest>,
) -> Result<Json<Post>, ApiError> {
    let edit = PostEdit {
        title: req.title,
        body: req.body,
        category_id: req.category_id,
    };
    let post = services::posts::update(
        &state.pool,
        state.clock.as_ref(),
        owner.blog,
        id,
        req.version,
        edit,
    )
    .await?
    .into_result::<Post>()?;
    Ok(Json(post))
}

async fn remove(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::posts::delete(&state.pool, &state.storage, owner.blog, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn publish(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
    Json(req): Json<PublishRequest>,
) -> Result<Json<Post>, ApiError> {
    let post = services::posts::publish(
        &state.pool,
        state.clock.as_ref(),
        owner.blog,
        id,
        req.version,
    )
    .await?
    .into_result::<Post>()?;
    Ok(Json(post))
}

async fn unpublish(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<Json<Post>, ApiError> {
    let post = services::posts::unpublish(&state.pool, owner.blog, id).await?;
    Ok(Json(post.into()))
}
