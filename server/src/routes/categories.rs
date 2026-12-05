//! 카테고리 API(`/api/categories`). 로그인한 주인만 부른다.

use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get, patch},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    error::ApiError,
    models::Owner,
    repositories::categories::CategoryRow,
    routes::{AppState, json::Json, path::Path},
    services::{self, categories::CategoryNode},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", get(tree).post(create))
        .route("/categories/{id}", patch(rename).delete(remove))
}

/// 카테고리 하나.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Category {
    pub id: Uuid,
    /// 카테고리 번호. 블로그마다 1부터 만든 차례로 매기고 바뀌지 않는다. 카테고리 주소에 쓴다.
    pub number: i64,
    pub name: String,
    /// 상위 카테고리. 비어 있으면 맨 위 카테고리다.
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl From<CategoryRow> for Category {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            number: row.number,
            name: row.name,
            parent_id: row.parent_id,
            created_at: row.created_at,
        }
    }
}

/// 카테고리 트리.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CategoryTree {
    /// 맨 위 카테고리들. 형제 사이는 만든 순이다.
    pub categories: Vec<CategoryTreeNode>,
}

/// 트리의 카테고리 하나와 그 하위 카테고리들.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CategoryTreeNode {
    pub id: Uuid,
    /// 카테고리 번호
    pub number: i64,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    /// 하위 카테고리들. 만든 순이다.
    pub children: Vec<CategoryTreeNode>,
}

impl From<CategoryNode> for CategoryTreeNode {
    fn from(node: CategoryNode) -> Self {
        let CategoryNode { category, children } = node;
        Self {
            id: category.id,
            number: category.number,
            name: category.name,
            parent_id: category.parent_id,
            created_at: category.created_at,
            children: children.into_iter().map(Self::from).collect(),
        }
    }
}

/// `POST /api/categories`의 본문.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct CreateCategoryRequest {
    pub name: String,
    /// 이 카테고리 아래에 만든다. 없으면 맨 위에 만든다.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub parent_id: Option<Uuid>,
}

/// `PATCH /api/categories/{id}`의 본문.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct RenameCategoryRequest {
    pub name: String,
}

/// `GET /api/categories`: 카테고리 트리.
async fn tree(State(state): State<AppState>, owner: Owner) -> Result<Json<CategoryTree>, ApiError> {
    let nodes = services::categories::tree(&state.pool, owner.blog).await?;
    Ok(Json(CategoryTree {
        categories: nodes.into_iter().map(CategoryTreeNode::from).collect(),
    }))
}

/// `POST /api/categories {name, parent_id?}`: 카테고리를 만든다.
async fn create(
    State(state): State<AppState>,
    owner: Owner,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<Category>), ApiError> {
    let category = services::categories::create(
        &state.pool,
        state.clock.as_ref(),
        owner.blog,
        &req.name,
        req.parent_id,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(category.into())))
}

/// `PATCH /api/categories/{id} {name}`: 이름을 바꾼다. 카테고리 번호는 그대로다.
async fn rename(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
    Json(req): Json<RenameCategoryRequest>,
) -> Result<Json<Category>, ApiError> {
    let category = services::categories::rename(&state.pool, owner.blog, id, &req.name).await?;
    Ok(Json(category.into()))
}

/// `DELETE /api/categories/{id}`: 카테고리를 지운다. 되돌릴 수 없다.
async fn remove(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::categories::delete(&state.pool, owner.blog, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
