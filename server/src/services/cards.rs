//! 영감 카드: 만들기, 읽기, 고치기(자동 저장), 지우기, 카드 목록.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    content::memo,
    error::{ApiError, Edited},
    models::{CardSort, ImageFile, ImageUser},
    repositories::{
        self, BlogId,
        cards::{CardContent, CardFilter, CardRow, CardSummaryRow},
    },
    services,
    storage::Storage,
};

/// 주인이 적은 카드 내용. 새 카드 화면과 자동 저장이 보낸다.
pub struct CardEdit {
    pub title: String,
    pub tags: Vec<String>,
    /// ProseMirror JSON
    pub memo: Value,
}

/// 검사하고 다듬은 카드 내용.
struct Checked {
    title: String,
    tags: Vec<String>,
    memo: Value,
    search_text: String,
    /// 메모가 쓰는 그림
    images: Vec<ImageFile>,
}

impl Checked {
    fn content(&self) -> CardContent<'_> {
        CardContent {
            title: &self.title,
            tags: &self.tags,
            memo: &self.memo,
            search_text: &self.search_text,
        }
    }
}

/// 카드 내용을 검사하고 다듬는다. 만들기와 고치기가 같이 쓴다.
fn check(edit: CardEdit) -> Result<Checked, ApiError> {
    if edit.title.trim().is_empty() {
        return Err(ApiError::validation("제목이 비었다"));
    }
    let memo = memo::read(&edit.memo).map_err(|e| ApiError::validation(format!("메모: {e}")))?;
    Ok(Checked {
        title: edit.title,
        tags: tidy_tags(edit.tags),
        memo: edit.memo,
        search_text: memo.text,
        images: memo.images,
    })
}

/// 태그의 앞뒤 공백을 지우고, 빈 태그를 버리고, 겹치는 태그는 처음 것만 남긴다(붙인 차례는 그대로).
/// 대소문자가 다르면 다른 태그다.
fn tidy_tags(tags: Vec<String>) -> Vec<String> {
    let mut tidy: Vec<String> = Vec::with_capacity(tags.len());
    for tag in tags {
        let tag = tag.trim();
        if !tag.is_empty() && !tidy.iter().any(|t| t == tag) {
            tidy.push(tag.to_owned());
        }
    }
    tidy
}

/// 카드를 만든다. 제목이 비었거나 메모에 허락하지 않는 것이 있으면 `validation`.
pub async fn create(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    edit: CardEdit,
) -> Result<CardRow, ApiError> {
    let checked = check(edit)?;
    let mut tx = pool.begin().await?;
    let card = repositories::cards::insert(&mut *tx, blog, checked.content(), clock.now()).await?;
    services::images::record_uses(&mut tx, blog, ImageUser::Card(card.id), &checked.images).await?;
    tx.commit().await?;
    Ok(card)
}

/// 카드를 고친다(자동 저장). 카드가 이 블로그에 없으면 `not_found`.
/// 제목이 비었거나 메모에 허락하지 않는 것이 있으면 `validation`이고 카드는 그대로다.
///
/// `version`은 이 기기가 마지막으로 받은 것이다. 지금 카드의 것과 다르면(그 사이 다른 기기가 고쳤으면)
/// 고치지 않고 [`Edited::Conflict`]로 지금 카드를 준다. 같으면 고치고 `version`을 올린다.
pub async fn update(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    id: Uuid,
    version: i64,
    edit: CardEdit,
) -> Result<Edited<CardRow>, ApiError> {
    let checked = check(edit)?;
    let mut tx = pool.begin().await?;
    let current = repositories::cards::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if current.version != version {
        return Ok(Edited::Conflict(current));
    }
    let card = repositories::cards::update(&mut *tx, blog, id, checked.content(), clock.now())
        .await?
        .ok_or_else(ApiError::not_found)?;
    // 메모에서 빠진 그림은 다른 카드나 글이 쓰지 않아도 지우지 않는다(스펙: 지울 때만 정리한다).
    services::images::record_uses(&mut tx, blog, ImageUser::Card(id), &checked.images).await?;
    tx.commit().await?;
    Ok(Edited::Saved(card))
}

/// 카드 목록 한 쪽의 카드 수.
pub const PAGE_SIZE: usize = 50;

/// 카드 목록의 커서: 앞 쪽의 마지막 카드. 그 카드 다음부터 받는다.
///
/// 글자로는 `<정렬 열의 시각(유닉스 마이크로초)>_<카드 id>`다(주소에 그대로 넣을 수 있다).
/// 관리 화면은 이 글자를 읽지 않고 받은 그대로 돌려보낸다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// 정렬 열의 값: 최근 고친 순이면 고친 때, 아니면 만든 때.
    pub at: DateTime<Utc>,
    pub id: Uuid,
}

impl fmt::Display for Cursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.at.timestamp_micros(), self.id)
    }
}

impl FromStr for Cursor {
    type Err = ApiError;

    /// 읽지 못하면 `validation`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ApiError::validation(format!("읽지 못하는 커서: {s}"));
        let (micros, id) = s.split_once('_').ok_or_else(invalid)?;
        let at = micros
            .parse()
            .ok()
            .and_then(DateTime::from_timestamp_micros)
            .ok_or_else(invalid)?;
        let id = id.parse().map_err(|_| invalid())?;
        Ok(Self { at, id })
    }
}

/// 카드 목록을 어떻게 받을지.
#[derive(Debug, Default)]
pub struct ListQuery {
    /// 검색어: 제목이나 메모에 이 글자가 든 카드만(대소문자 무시, 부분 일치). 앞뒤 공백은 지우고, 비면 거르지 않는다.
    pub search: Option<String>,
    /// 고른 태그: 이 태그를 모두 가진 카드만. 카드의 태그처럼 앞뒤 공백을 지우고 빈 것은 버린다.
    pub tags: Vec<String>,
    /// 차례. 기본은 최근 만든 순.
    pub order: CardSort,
    /// 이 커서 다음부터. 없으면 처음부터. 앞 쪽과 같은 차례와 거르기로 받은 커서여야 한다.
    pub after: Option<Cursor>,
}

/// 카드 목록 한 쪽.
pub struct CardPage {
    /// 고른 차례로 [`PAGE_SIZE`]개까지
    pub cards: Vec<CardSummaryRow>,
    /// 다음 쪽을 받을 커서. 마지막 쪽이면 `None`.
    pub next: Option<Cursor>,
}

/// 카드 목록: 검색과 태그로 거른 카드를 고른 차례로 [`PAGE_SIZE`]개씩.
pub async fn list(pool: &PgPool, blog: BlogId, query: ListQuery) -> Result<CardPage, ApiError> {
    // 하나 더 받아 보고 다음 쪽이 있는지 안다.
    let limit = i64::try_from(PAGE_SIZE + 1).expect("작은 수");
    let after = query.after.map(|c| (c.at, c.id));
    let tags = tidy_tags(query.tags);
    let filter = CardFilter {
        text: query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty()),
        tags: &tags,
    };
    let mut cards =
        repositories::cards::list(pool, blog, &filter, query.order, after, limit).await?;
    let next = if cards.len() > PAGE_SIZE {
        cards.truncate(PAGE_SIZE);
        cards.last().map(|last| Cursor {
            at: match query.order {
                CardSort::CreatedDesc | CardSort::CreatedAsc => last.created_at,
                CardSort::UpdatedDesc => last.updated_at,
            },
            id: last.id,
        })
    } else {
        None
    };
    Ok(CardPage { cards, next })
}

/// 태그 목록: 지금 카드들이 가진 태그를 하나씩, 많이 쓴 것부터. 어느 카드에도 없는 태그는 없다.
pub async fn tags(pool: &PgPool, blog: BlogId) -> Result<Vec<String>, ApiError> {
    Ok(repositories::cards::tags(pool, blog).await?)
}

/// 카드를 지운다. 되돌릴 수 없다. 이 블로그에 없으면 `not_found`.
///
/// 이 카드가 쓰던 그림 가운데 다른 카드나 글이 쓰지 않는 그림도 함께 지운다.
pub async fn delete(
    pool: &PgPool,
    storage: &Storage,
    blog: BlogId,
    id: Uuid,
) -> Result<(), ApiError> {
    let mut tx = pool.begin().await?;
    // 카드 행을 지우면 사용 기록도 함께 지워지므로, 그림을 먼저 정리한다.
    let released = services::images::release(&mut tx, blog, &[ImageUser::Card(id)]).await?;
    if !repositories::cards::delete(&mut *tx, blog, id).await? {
        return Err(ApiError::not_found());
    }
    tx.commit().await?;
    released.remove_files(pool, storage).await;
    Ok(())
}

/// 카드 하나. 이 블로그에 없으면 `not_found`.
pub async fn get(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<CardRow, ApiError> {
    repositories::cards::of_blog(pool, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)
}
