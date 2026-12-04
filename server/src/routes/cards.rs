//! 영감 카드 API(`/api/cards`)와 태그 목록(`/api/tags`). 로그인한 주인만 부른다.

use axum::{Router, extract::State, http::StatusCode, routing::get};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use crate::repositories::cards::CardOrder;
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
        .route("/tags", get(tags))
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

/// 카드 목록의 차례(`GET /api/cards?sort=`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardSort {
    /// 최근 만든 순(기본)
    #[default]
    CreatedDesc,
    /// 최근 고친 순
    UpdatedDesc,
    /// 오래된 순
    CreatedAsc,
}

impl From<CardSort> for CardOrder {
    fn from(sort: CardSort) -> Self {
        match sort {
            CardSort::CreatedDesc => Self::CreatedDesc,
            CardSort::UpdatedDesc => Self::UpdatedDesc,
            CardSort::CreatedAsc => Self::CreatedAsc,
        }
    }
}

/// `GET /api/cards?q=&tags=&sort=&cursor=`의 쿼리. 태그는 `tags=a&tags=b`처럼 이름을 되풀이해 여러 개 보낸다.
#[derive(Debug, Default)]
struct ListParams {
    /// 검색어. 제목이나 메모에 이 글자가 든 카드만.
    q: Option<String>,
    /// 고른 태그. 이 태그를 모두 가진 카드만.
    tags: Vec<String>,
    sort: CardSort,
    /// 앞 쪽 응답의 `next_cursor`. 없으면 첫 쪽. 앞 쪽과 같은 `q`, `tags`, `sort`로 보낸다.
    cursor: Option<String>,
}

impl ListParams {
    /// 쿼리 문자열의 (이름, 값) 쌍에서 읽는다. 모르는 이름은 넘어간다. 모르는 정렬은 `validation`.
    fn from_pairs(pairs: Vec<(String, String)>) -> Result<Self, ApiError> {
        use serde::de::{IntoDeserializer, value::Error};

        let mut params = Self::default();
        for (name, value) in pairs {
            match name.as_str() {
                "q" => params.q = Some(value),
                "tags" => params.tags.push(value),
                "sort" => {
                    params.sort = CardSort::deserialize(value.as_str().into_deserializer())
                        .map_err(|_: Error| {
                            ApiError::validation(format!("모르는 정렬: {value}"))
                        })?;
                }
                "cursor" => params.cursor = Some(value),
                _ => {}
            }
        }
        Ok(params)
    }
}

/// 카드 목록 한 쪽.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CardList {
    /// 고른 차례(`sort`)로 50개까지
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

/// `GET /api/cards?q=&tags=&sort=&cursor=`: 거른 카드를 고른 차례로 50개씩.
/// 모르는 정렬이나 읽지 못하는 커서는 `validation`.
async fn list(
    State(state): State<AppState>,
    owner: Owner,
    Query(pairs): Query<Vec<(String, String)>>,
) -> Result<Json<CardList>, ApiError> {
    let params = ListParams::from_pairs(pairs)?;
    let query = ListQuery {
        search: params.q,
        tags: params.tags,
        order: params.sort.into(),
        after: params.cursor.as_deref().map(str::parse).transpose()?,
    };
    let page = services::cards::list(&state.pool, owner.blog, query).await?;
    Ok(Json(CardList {
        cards: page.cards.into_iter().map(CardSummary::from).collect(),
        next_cursor: page.next.map(|cursor| cursor.to_string()),
    }))
}

/// 태그 목록(전에 쓴 태그).
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct TagList {
    /// 지금 카드들이 가진 태그를 하나씩. 많은 카드가 가진 태그부터, 같으면 이름 차례.
    pub tags: Vec<String>,
}

/// `GET /api/tags`: 지금 카드들이 가진 태그. 어느 카드에도 없는 태그는 나오지 않는다.
async fn tags(State(state): State<AppState>, owner: Owner) -> Result<Json<TagList>, ApiError> {
    let tags = services::cards::tags(&state.pool, owner.blog).await?;
    Ok(Json(TagList { tags }))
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
