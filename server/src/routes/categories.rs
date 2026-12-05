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

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Category {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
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

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CategoryTree {
    pub categories: Vec<CategoryTreeNode>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CategoryTreeNode {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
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

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct CreateCategoryRequest {
    pub name: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct RenameCategoryRequest {
    pub name: String,
}

async fn tree(State(state): State<AppState>, owner: Owner) -> Result<Json<CategoryTree>, ApiError> {
    let nodes = services::categories::tree(&state.pool, owner.blog).await?;
    Ok(Json(CategoryTree {
        categories: nodes.into_iter().map(CategoryTreeNode::from).collect(),
    }))
}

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

async fn rename(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
    Json(req): Json<RenameCategoryRequest>,
) -> Result<Json<Category>, ApiError> {
    let category = services::categories::rename(&state.pool, owner.blog, id, &req.name).await?;
    Ok(Json(category.into()))
}

async fn remove(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::categories::delete(&state.pool, owner.blog, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
