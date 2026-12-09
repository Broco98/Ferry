use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;
use crate::models::PostState;

pub struct PostRow {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub body: Value,
    pub category_id: Option<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub number: Option<i64>,
    pub published_on: Option<NaiveDate>,
    pub has_changes: bool,
}

pub async fn insert_draft(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    title: &str,
    body: &Value,
    now: DateTime<Utc>,
) -> sqlx::Result<PostRow> {
    sqlx::query_as!(
        PostRow,
        r#"INSERT INTO posts (id, blog_id, state, title, body, version, created_at, updated_at)
           VALUES ($1, $2, 'draft', $3, $4, 1, $5, $5)
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at, number, published_on, has_changes"#,
        Uuid::now_v7(),
        blog.as_uuid(),
        title,
        body,
        now,
    )
    .fetch_one(db)
    .await
}

pub struct PostSummaryRow {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub updated_at: DateTime<Utc>,
    pub number: Option<i64>,
    pub has_changes: bool,
}

pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    state: Option<PostState>,
) -> sqlx::Result<Vec<PostSummaryRow>> {
    sqlx::query_as!(
        PostSummaryRow,
        r#"SELECT id, state AS "state: PostState", title, updated_at, number,
                  has_changes
           FROM posts
           WHERE blog_id = $1 AND ($2::post_state IS NULL OR state = $2)
           ORDER BY updated_at DESC, id DESC"#,
        blog.as_uuid(),
        state as Option<PostState>,
    )
    .fetch_all(db)
    .await
}

pub async fn of_blog(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"SELECT id, state AS "state: PostState", title, body, category_id, version,
                  created_at, updated_at, number, published_on,
                  has_changes
           FROM posts WHERE blog_id = $1 AND id = $2"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

pub async fn lock(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"SELECT id, state AS "state: PostState", title, body, category_id, version,
                  created_at, updated_at, number, published_on,
                  has_changes
           FROM posts WHERE blog_id = $1 AND id = $2
           FOR UPDATE"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

pub async fn publish(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
    number: i64,
    published_on: NaiveDate,
    now: DateTime<Utc>,
) -> sqlx::Result<PostRow> {
    sqlx::query_as!(
        PostRow,
        r#"UPDATE posts
           SET state = 'public',
               number = $3,
               published_on = $4,
               published_title = title,
               published_body = body,
               published_category_id = category_id,
               published_at = $5
           WHERE blog_id = $1 AND id = $2
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at, number, published_on, has_changes"#,
        blog.as_uuid(),
        id,
        number,
        published_on,
        now,
    )
    .fetch_one(db)
    .await
}

pub async fn unpublish(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<PostRow> {
    sqlx::query_as!(
        PostRow,
        r#"UPDATE posts SET state = 'private'
           WHERE blog_id = $1 AND id = $2
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at, number, published_on, has_changes"#,
        blog.as_uuid(),
        id,
    )
    .fetch_one(db)
    .await
}

pub struct PublishedPostRow {
    pub title: String,
    pub body: Value,
    pub published_on: NaiveDate,
    pub published_at: DateTime<Utc>,
    pub category_number: i64,
}

pub async fn published_by_number(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    number: i64,
) -> sqlx::Result<Option<PublishedPostRow>> {
    sqlx::query_as!(
        PublishedPostRow,
        r#"SELECT p.published_title AS "title!", p.published_body AS "body!",
                  p.published_on AS "published_on!", p.published_at AS "published_at!",
                  c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.number = $2 AND p.state = 'public'"#,
        blog.as_uuid(),
        number,
    )
    .fetch_optional(db)
    .await
}

pub struct PublishedSummaryRow {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
}

pub async fn published_list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!"
           FROM posts p
           WHERE p.blog_id = $1 AND p.state = 'public'
           ORDER BY p.published_on DESC, p.number DESC
           LIMIT $2 OFFSET $3"#,
        blog.as_uuid(),
        limit,
        offset,
    )
    .fetch_all(db)
    .await
}

pub struct PublishedBodyRow {
    pub published_on: NaiveDate,
    pub body: Value,
}

pub async fn published_bodies(
    db: impl PgExecutor<'_>,
    blog: BlogId,
) -> sqlx::Result<Vec<PublishedBodyRow>> {
    sqlx::query_as!(
        PublishedBodyRow,
        r#"SELECT published_on AS "published_on!", published_body AS "body!"
           FROM posts
           WHERE blog_id = $1 AND state = 'public'"#,
        blog.as_uuid(),
    )
    .fetch_all(db)
    .await
}

pub async fn published_list_in_category_except(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
    except_number: i64,
    limit: i64,
) -> sqlx::Result<Vec<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!"
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.state = 'public' AND (c.id = $2 OR c.parent_id = $2)
             AND p.number <> $3
           ORDER BY p.published_on DESC, p.number DESC
           LIMIT $4"#,
        blog.as_uuid(),
        category_id,
        except_number,
        limit,
    )
    .fetch_all(db)
    .await
}

pub async fn published_just_before(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    published_on: NaiveDate,
    number: i64,
) -> sqlx::Result<Option<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!"
           FROM posts p
           WHERE p.blog_id = $1 AND p.state = 'public'
             AND (p.published_on, p.number) < ($2::date, $3::bigint)
           ORDER BY p.published_on DESC, p.number DESC
           LIMIT 1"#,
        blog.as_uuid(),
        published_on,
        number,
    )
    .fetch_optional(db)
    .await
}

pub async fn published_just_after(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    published_on: NaiveDate,
    number: i64,
) -> sqlx::Result<Option<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!"
           FROM posts p
           WHERE p.blog_id = $1 AND p.state = 'public'
             AND (p.published_on, p.number) > ($2::date, $3::bigint)
           ORDER BY p.published_on, p.number
           LIMIT 1"#,
        blog.as_uuid(),
        published_on,
        number,
    )
    .fetch_optional(db)
    .await
}

pub struct PublishedCardRow {
    pub number: i64,
    pub title: String,
    pub body: Value,
    pub published_on: NaiveDate,
    pub category_name: String,
    pub category_number: i64,
}

pub async fn published_cards(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    newest_first: bool,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublishedCardRow>> {
    sqlx::query_as!(
        PublishedCardRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!", p.published_body AS "body!",
                  p.published_on AS "published_on!", c.name AS category_name, c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.state = 'public'
           ORDER BY (CASE WHEN $2 THEN 1 ELSE -1 END) * (p.published_on - DATE '1970-01-01') DESC,
                    (CASE WHEN $2 THEN 1 ELSE -1 END) * p.number DESC
           LIMIT $3 OFFSET $4"#,
        blog.as_uuid(),
        newest_first,
        limit,
        offset,
    )
    .fetch_all(db)
    .await
}

pub async fn published_cards_in_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
    newest_first: bool,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublishedCardRow>> {
    sqlx::query_as!(
        PublishedCardRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!", p.published_body AS "body!",
                  p.published_on AS "published_on!", c.name AS category_name, c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.state = 'public' AND (c.id = $2 OR c.parent_id = $2)
           ORDER BY (CASE WHEN $3 THEN 1 ELSE -1 END) * (p.published_on - DATE '1970-01-01') DESC,
                    (CASE WHEN $3 THEN 1 ELSE -1 END) * p.number DESC
           LIMIT $4 OFFSET $5"#,
        blog.as_uuid(),
        category_id,
        newest_first,
        limit,
        offset,
    )
    .fetch_all(db)
    .await
}

pub async fn public_count_by_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
) -> sqlx::Result<Vec<(Uuid, i64)>> {
    let rows = sqlx::query!(
        r#"SELECT published_category_id AS "category_id!", count(*) AS "count!"
           FROM posts
           WHERE blog_id = $1 AND state = 'public'
           GROUP BY published_category_id"#,
        blog.as_uuid(),
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.category_id, r.count)).collect())
}

pub async fn delete(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM posts WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn update(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
    title: &str,
    body: &Value,
    category_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"UPDATE posts
           SET title = $3, body = $4, category_id = $5, version = version + 1, updated_at = $6
           WHERE blog_id = $1 AND id = $2
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at, number, published_on,
                     has_changes"#,
        blog.as_uuid(),
        id,
        title,
        body,
        category_id,
        now,
    )
    .fetch_optional(db)
    .await
}

pub async fn clear_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE posts SET category_id = NULL, version = version + 1
         WHERE blog_id = $1 AND category_id = $2",
        blog.as_uuid(),
        category_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn clear_private_published_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE posts SET published_category_id = NULL
         WHERE blog_id = $1 AND published_category_id = $2 AND state = 'private'",
        blog.as_uuid(),
        category_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn has_public_in_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM posts
               WHERE blog_id = $1 AND published_category_id = $2 AND state = 'public'
           ) AS "exists!""#,
        blog.as_uuid(),
        category_id,
    )
    .fetch_one(db)
    .await
}

pub fn is_unknown_category(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .is_some_and(|c| c == "posts_category")
}
