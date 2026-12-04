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

/// 카드 목록을 거르는 조건.
#[derive(Debug, Default)]
pub struct CardFilter<'a> {
    /// 제목이나 검색용 글자에 이 글자가 그대로 든 카드만(대소문자 무시, 부분 일치). `%`와 `_`도 글자다.
    pub text: Option<&'a str>,
    /// 이 태그를 모두 가진 카드만. 비었으면 거르지 않는다.
    pub tags: &'a [String],
}

/// `text`가 어디든 들어 있으면 맞는 ILIKE 무늬. `%`, `_`, `\`는 글자 그대로 찾게 앞에 `\`를 붙인다.
fn contains_pattern(text: &str) -> String {
    let mut pattern = String::with_capacity(text.len() + 2);
    pattern.push('%');
    for c in text.chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('%');
    pattern
}

/// 카드 목록의 차례. 같은 때의 카드는 id로 가른다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CardOrder {
    /// 최근 만든 순(`created_at`, `id` 내림차순)
    #[default]
    CreatedDesc,
    /// 최근 고친 순(`updated_at`, `id` 내림차순)
    UpdatedDesc,
    /// 오래된 순(`created_at`, `id` 오름차순)
    CreatedAsc,
}

impl CardOrder {
    /// 이 차례가 따르는 카드의 시각(만든 때나 고친 때). 커서에 넣는다.
    pub fn at(self, card: &CardSummaryRow) -> DateTime<Utc> {
        match self {
            Self::CreatedDesc | Self::CreatedAsc => card.created_at,
            Self::UpdatedDesc => card.updated_at,
        }
    }
}

/// 블로그의 카드 가운데 `filter`에 맞는 것을 `order` 차례로 `limit`개까지.
/// `after`(정렬 열의 시각, id)가 있으면 그 카드 다음부터 준다.
pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    filter: &CardFilter<'_>,
    order: CardOrder,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> sqlx::Result<Vec<CardSummaryRow>> {
    let text = filter.text.map(contains_pattern);
    let (after_at, after_id) = (after.map(|(at, _)| at), after.map(|(_, id)| id));
    // 정렬마다 커서 비교와 ORDER BY만 다르다. 나머지는 한 쿼리다.
    macro_rules! list_query {
        ($after:literal, $order_by:literal) => {
            sqlx::query_as!(
                CardSummaryRow,
                r#"SELECT id, title, tags, left(search_text, $5) AS "memo_preview!", created_at, updated_at
                   FROM cards
                   WHERE blog_id = $1
                     AND ($6::text IS NULL OR title ILIKE $6 OR search_text ILIKE $6)
                     AND tags @> $7
                     AND ($2::timestamptz IS NULL OR "#
                    + $after
                    + r#")
                   ORDER BY "#
                    + $order_by
                    + r#"
                   LIMIT $4"#,
                blog.as_uuid(),
                after_at,
                after_id,
                limit,
                PREVIEW_CHARS,
                text,
                filter.tags,
            )
            .fetch_all(db)
            .await
        };
    }
    match order {
        CardOrder::CreatedDesc => list_query!(
            "(created_at, id) < ($2, $3::uuid)",
            "created_at DESC, id DESC"
        ),
        CardOrder::UpdatedDesc => list_query!(
            "(updated_at, id) < ($2, $3::uuid)",
            "updated_at DESC, id DESC"
        ),
        CardOrder::CreatedAsc => list_query!(
            "(created_at, id) > ($2, $3::uuid)",
            "created_at ASC, id ASC"
        ),
    }
}

/// 블로그의 카드들이 가진 태그를 하나씩. 많은 카드가 가진 태그부터, 같으면 이름(글자 코드) 차례로.
pub async fn tags(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"SELECT tag AS "tag!"
           FROM cards, unnest(tags) AS tag
           WHERE blog_id = $1
           GROUP BY tag
           ORDER BY count(*) DESC, tag COLLATE "C""#,
        blog.as_uuid(),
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
