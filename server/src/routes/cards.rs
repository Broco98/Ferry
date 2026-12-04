//! 영감 카드 API(`/api/cards`). 로그인한 주인만 부른다.

use axum::{Router, extract::State, http::StatusCode, routing::get};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    error::ApiError,
    models::Owner,
    repositories::cards::{CardRow, CardSummaryRow},
    routes::{AppState, json::Json, path::Path, query::Query},
    services::{
        self,
        cards::{CardEdit, ListQuery},
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/cards", get(list).post(create))
        .route("/cards/{id}", get(read).put(update).delete(remove))
}

/// 영감 카드 하나.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Card {
    pub id: Uuid,
    /// 비어 있지 않다.
    pub title: String,
    /// 앞뒤 공백을 지우고 겹치지 않게 한 태그들(붙인 차례).
    pub tags: Vec<String>,
    /// 메모(ProseMirror JSON). 메모 에디터의 Tiptap 문서 그대로다.
    #[ts(type = "Record<string, unknown>")]
    pub memo: Value,
    /// 고칠 때마다 오른다. 고칠 때 마지막으로 받은 값을 함께 보낸다.
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CardRow> for Card {
    fn from(row: CardRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            tags: row.tags,
            memo: row.memo,
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `GET /api/cards?cursor=`의 쿼리. 검색(`q`), 태그(`tags`), 정렬(`sort`)은 카드 목록 티켓(#18)이 더한다.
#[derive(Debug, Deserialize)]
struct ListParams {
    /// 앞 쪽 응답의 `next_cursor`. 없으면 첫 쪽.
    cursor: Option<String>,
}

/// 카드 목록 한 쪽.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CardList {
    /// 최근 만든 순으로 50개까지
    pub cards: Vec<CardSummary>,
    /// 다음 쪽을 받을 커서(`GET /api/cards?cursor=…`에 그대로 넣는다). 마지막 쪽이면 `null`.
    pub next_cursor: Option<String>,
}

/// 카드 목록의 한 줄.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CardSummary {
    pub id: Uuid,
    pub title: String,
    pub tags: Vec<String>,
    /// 메모의 글자 앞부분(200자까지). 문단 사이와 줄바꿈은 `\n`이다.
    pub memo_preview: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CardSummaryRow> for CardSummary {
    fn from(row: CardSummaryRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            tags: row.tags,
            memo_preview: row.memo_preview,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `POST /api/cards`의 본문. 새 카드 화면이 첫 내용이 생길 때 보낸다.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct CreateCardRequest {
    /// 비어 있으면 안 된다. 제목 칸이 비었으면 관리 화면이 그 기기의 시각(`YYYY-MM-DD HH:mm`)을 넣어 보낸다.
    pub title: String,
    /// 앞뒤 공백을 지우고, 겹치는 것은 하나만 남긴다.
    pub tags: Vec<String>,
    /// 메모(ProseMirror JSON). 문단, 글자, 줄바꿈만 받는다.
    #[ts(type = "Record<string, unknown>")]
    pub memo: Value,
}

/// `PUT /api/cards/{id}`의 본문. 자동 저장이 보낸다.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct UpdateCardRequest {
    /// 비어 있으면 안 된다.
    pub title: String,
    /// 앞뒤 공백을 지우고, 겹치는 것은 하나만 남긴다.
    pub tags: Vec<String>,
    /// 메모(ProseMirror JSON). 문단, 글자, 줄바꿈만 받는다.
    #[ts(type = "Record<string, unknown>")]
    pub memo: Value,
    /// 마지막으로 받은 `version`. 서버의 것과 다르면 고치지 않고 409 `version_conflict`와
    /// 지금 카드(`error.current`, [`Card`])를 준다.
    pub version: i64,
}

/// `GET /api/cards?cursor=`: 최근 만든 순으로 50개씩. 읽지 못하는 커서는 `validation`.
async fn list(
    State(state): State<AppState>,
    owner: Owner,
    Query(params): Query<ListParams>,
) -> Result<Json<CardList>, ApiError> {
    let query = ListQuery {
        after: params.cursor.as_deref().map(str::parse).transpose()?,
    };
    let page = services::cards::list(&state.pool, owner.blog, query).await?;
    Ok(Json(CardList {
        cards: page.cards.into_iter().map(CardSummary::from).collect(),
        next_cursor: page.next.map(|cursor| cursor.to_string()),
    }))
}

/// `POST /api/cards {title, tags, memo}`: 카드를 만들고, 만든 카드를 준다.
async fn create(
    State(state): State<AppState>,
    owner: Owner,
    Json(req): Json<CreateCardRequest>,
) -> Result<(StatusCode, Json<Card>), ApiError> {
    let edit = CardEdit {
        title: req.title,
        tags: req.tags,
        memo: req.memo,
    };
    let card = services::cards::create(&state.pool, state.clock.as_ref(), owner.blog, edit).await?;
    Ok((StatusCode::CREATED, Json(card.into())))
}

/// `GET /api/cards/{id}`
async fn read(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<Json<Card>, ApiError> {
    let card = services::cards::get(&state.pool, owner.blog, id).await?;
    Ok(Json(card.into()))
}

/// `PUT /api/cards/{id} {title, tags, memo, version}`: 카드를 저장하고, 저장한 카드를 준다.
/// `version`이 서버의 것과 다르면 409 `version_conflict`와 지금 카드.
async fn update(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCardRequest>,
) -> Result<Json<Card>, ApiError> {
    let edit = CardEdit {
        title: req.title,
        tags: req.tags,
        memo: req.memo,
    };
    let card = services::cards::update(
        &state.pool,
        state.clock.as_ref(),
        owner.blog,
        id,
        req.version,
        edit,
    )
    .await?
    .into_result::<Card>()?;
    Ok(Json(card))
}

/// `DELETE /api/cards/{id}`: 카드를 지운다. 되돌릴 수 없다.
async fn remove(
    State(state): State<AppState>,
    owner: Owner,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::cards::delete(&state.pool, &state.storage, owner.blog, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
