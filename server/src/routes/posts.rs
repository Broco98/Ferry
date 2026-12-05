//! 글 API(`/api/posts`). 로그인한 주인만 부른다.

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

/// `GET /api/posts?state=`의 쿼리.
#[derive(Debug, Deserialize)]
struct ListQuery {
    /// 이 상태의 글만. 없으면 모든 글.
    state: Option<PostState>,
}

/// 글 목록.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct PostList {
    /// 최근 고친 순
    pub posts: Vec<PostSummary>,
}

/// 글 목록의 한 줄.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct PostSummary {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub updated_at: DateTime<Utc>,
    /// 글 번호. 한 번이라도 발행한 글만 있다.
    pub number: Option<i64>,
    /// 고친 내용이 있다(공개 글만). [`Post::has_changes`]와 같다.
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

/// 글 하나.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Post {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    /// 본문(ProseMirror JSON). 글쓰기 화면의 Tiptap 문서 그대로다.
    #[ts(type = "Record<string, unknown>")]
    pub body: Value,
    /// 카테고리. 쓰는 동안에는 비어 있어도 된다.
    pub category_id: Option<Uuid>,
    /// 고칠 때마다 오른다. 고칠 때 마지막으로 받은 값을 함께 보낸다.
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// 글 번호. 처음 발행할 때 생긴다. 글 주소는 `/posts/<글 번호>`다.
    pub number: Option<i64>,
    /// 발행일(`YYYY-MM-DD`, 블로그 시간대): 처음 발행한 날. 다시 발행해도 그대로다.
    pub published_on: Option<NaiveDate>,
    /// 고친 내용이 있다: 공개 글의 지금 제목, 본문, 카테고리 중 하나라도 발행본과 다르다.
    /// 독자는 다시 발행할 때까지 발행본을 본다.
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

/// `PUT /api/posts/{id}`의 본문. 자동 저장이 보낸다.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct UpdatePostRequest {
    pub title: String,
    /// 본문(ProseMirror JSON). 서버가 아는 노드와 마크만 받는다.
    #[ts(type = "Record<string, unknown>")]
    pub body: Value,
    /// 글의 카테고리. 비우려면 `null`. 이 블로그에 없는 카테고리면 `not_found`다.
    pub category_id: Option<Uuid>,
    /// 마지막으로 받은 `version`. 서버의 것과 다르면 고치지 않고 409 `version_conflict`(`error.current`에 지금 글)다.
    pub version: i64,
}

/// `POST /api/posts/{id}/publish`의 본문.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct PublishRequest {
    /// 마지막으로 받은 `version`. 주인이 본 것과 다른 내용이 발행되지 않게 한다.
    pub version: i64,
}

/// `GET /api/posts?state=`: 최근 고친 순.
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

/// `POST /api/posts`: 빈 초안을 만든다.
async fn create(
    State(state): State<AppState>,
    owner: Owner,
) -> Result<(StatusCode, Json<Post>), ApiError> {
    let post = services::posts::create(&state.pool, state.clock.as_ref(), owner.blog).await?;
    Ok((StatusCode::CREATED, Json(post.into())))
}

/// `GET /api/posts/{id}`
async fn read(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<Json<Post>, ApiError> {
    let post = services::posts::get(&state.pool, owner.blog, id).await?;
    Ok(Json(post.into()))
}

/// `PUT /api/posts/{id} {title, body, category_id, version}`: 제목, 본문, 카테고리를 저장하고, 저장한 글을 준다.
/// `version`이 서버의 것과 다르면 고치지 않고 409 `version_conflict`와 지금 글을 준다.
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

/// `DELETE /api/posts/{id}`: 글을 지운다. 되돌릴 수 없다.
async fn remove(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::posts::delete(&state.pool, &state.storage, owner.blog, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/posts/{id}/publish {version}`: 글을 발행하고, 발행한 글을 준다.
/// `version`이 서버의 것과 다르면 발행하지 않고 409 `version_conflict`와 지금 글을 준다.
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

/// `POST /api/posts/{id}/unpublish`: 공개 글을 비공개로 바꾸고, 바꾼 글을 준다.
async fn unpublish(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<Json<Post>, ApiError> {
    let post = services::posts::unpublish(&state.pool, owner.blog, id).await?;
    Ok(Json(post.into()))
}
