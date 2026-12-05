use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::{CardCursor, CardSort};

pub struct CardRow {
    pub id: Uuid,
    pub title: String,
    pub tags: Vec<String>,
    pub memo: Value,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct CardContent<'a> {
    pub title: &'a str,
    pub tags: &'a [String],
    pub memo: &'a Value,
    pub search_text: &'a str,
}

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

pub struct CardSummaryRow {
    pub id: Uuid,
    pub title: String,
    pub tags: Vec<String>,
    pub memo_preview: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub const MEMO_PREVIEW_CHARS: i32 = 200;

#[derive(Debug, Default)]
pub struct CardFilter<'a> {
    pub text: Option<&'a str>,
    pub tags: &'a [String],
}

fn ilike_pattern_containing(text: &str) -> String {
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

pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    filter: &CardFilter<'_>,
    order: CardSort,
    after: Option<CardCursor>,
    limit: i64,
) -> sqlx::Result<Vec<CardSummaryRow>> {
    let text = filter.text.map(ilike_pattern_containing);
    let (after_at, after_id) = (after.map(|c| c.at), after.map(|c| c.id));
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
                MEMO_PREVIEW_CHARS,
                text,
                filter.tags,
            )
            .fetch_all(db)
            .await
        };
    }
    match order {
        CardSort::CreatedDesc => list_query!(
            "(created_at, id) < ($2, $3::uuid)",
            "created_at DESC, id DESC"
        ),
        CardSort::UpdatedDesc => list_query!(
            "(updated_at, id) < ($2, $3::uuid)",
            "updated_at DESC, id DESC"
        ),
        CardSort::CreatedAsc => list_query!(
            "(created_at, id) > ($2, $3::uuid)",
            "created_at ASC, id ASC"
        ),
    }
}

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
