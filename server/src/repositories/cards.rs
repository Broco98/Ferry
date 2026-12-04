//! 영감 카드.

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;

pub struct CardRow {
    pub id: Uuid,
    pub title: String,
    pub tags: Vec<String>,
    /// ProseMirror JSON
    pub memo: Value,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 저장할 카드 내용. 서비스가 검사하고 다듬은 값이다.
pub struct CardContent<'a> {
    pub title: &'a str,
    pub tags: &'a [String],
    pub memo: &'a Value,
    /// 메모에서 뽑은 검색용 글자
    pub search_text: &'a str,
}

/// 카드를 만든다.
pub async fn insert(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    content: CardContent<'_>,
    now: DateTime<Utc>,
) -> sqlx::Result<CardRow> {
    sqlx::query_as!(
        CardRow,
        r#"INSERT INTO cards (id, blog_id, title, tags, memo, search_text, version, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, 1, $7, $7)
           RETURNING id, title, tags, memo, version, created_at, updated_at"#,
        Uuid::now_v7(),
        blog.as_uuid(),
        content.title,
        content.tags,
        content.memo,
        content.search_text,
        now,
    )
    .fetch_one(db)
    .await
}

/// 블로그의 카드 하나를 트랜잭션이 끝날 때까지 잠그고(`SELECT … FOR UPDATE`) 읽는다. 없으면 `None`.
/// 고치기 전에 `version`을 견줄 때 쓴다(그 사이 다른 저장이 끼어들지 못한다).
pub async fn lock(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<CardRow>> {
    sqlx::query_as!(
        CardRow,
        r#"SELECT id, title, tags, memo, version, created_at, updated_at
           FROM cards WHERE blog_id = $1 AND id = $2
           FOR UPDATE"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

/// 카드의 제목, 태그, 메모를 바꾸고 `version`을 올린다. 카드가 없으면 `None`.
pub async fn update(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
    content: CardContent<'_>,
    now: DateTime<Utc>,
) -> sqlx::Result<Option<CardRow>> {
    sqlx::query_as!(
        CardRow,
        r#"UPDATE cards
           SET title = $3, tags = $4, memo = $5, search_text = $6, version = version + 1, updated_at = $7
           WHERE blog_id = $1 AND id = $2
           RETURNING id, title, tags, memo, version, created_at, updated_at"#,
        blog.as_uuid(),
        id,
        content.title,
        content.tags,
        content.memo,
        content.search_text,
        now,
    )
    .fetch_optional(db)
    .await
}

/// 카드 목록의 한 줄.
pub struct CardSummaryRow {
    pub id: Uuid,
    pub title: String,
    pub tags: Vec<String>,
    /// 메모의 글자 앞부분([`PREVIEW_CHARS`]자까지)
    pub memo_preview: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 카드 목록에 보이는 메모 글자 수.
pub const PREVIEW_CHARS: i32 = 200;

/// 블로그의 카드를 최근 만든 순(`created_at`, `id` 내림차순)으로 `limit`개까지.
/// `after`(만든 때, id)가 있으면 그 카드 다음부터 준다.
///
/// 검색, 태그 거르기, 다른 정렬(#18)은 이 쿼리에 조건과 정렬을 더한다. 커서의 열은 정렬 열을 따른다
/// (최근 고친 순이면 `updated_at`, 오래된 순이면 `created_at` 오름차순과 `>`).
pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> sqlx::Result<Vec<CardSummaryRow>> {
    sqlx::query_as!(
        CardSummaryRow,
        r#"SELECT id, title, tags, left(search_text, $5) AS "memo_preview!", created_at, updated_at
           FROM cards
           WHERE blog_id = $1
             AND ($2::timestamptz IS NULL OR (created_at, id) < ($2, $3::uuid))
           ORDER BY created_at DESC, id DESC
           LIMIT $4"#,
        blog.as_uuid(),
        after.map(|(at, _)| at),
        after.map(|(_, id)| id),
        limit,
        PREVIEW_CHARS,
    )
    .fetch_all(db)
    .await
}

/// 카드를 지운다. 지웠으면 `true`, 없었으면 `false`.
pub async fn delete(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM cards WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// 블로그의 카드 하나.
pub async fn of_blog(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<CardRow>> {
    sqlx::query_as!(
        CardRow,
        r#"SELECT id, title, tags, memo, version, created_at, updated_at
           FROM cards WHERE blog_id = $1 AND id = $2"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}
