//! 글.
//!
//! "고친 내용"(`has_changes`)은 읽을 때마다 SQL에서 센다: 상태가 공개이고, 지금의 제목, 본문, 카테고리 중
//! 하나라도 발행본과 다르다. 본문(jsonb)은 키 차례와 상관없이 비교한다.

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
    /// ProseMirror JSON
    pub body: Value,
    pub category_id: Option<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// 글 번호. 처음 발행할 때 매긴다.
    pub number: Option<i64>,
    /// 발행일: 처음 발행한 날(블로그 시간대).
    pub published_on: Option<NaiveDate>,
    /// 공개 글의 지금 제목, 본문, 카테고리 중 하나라도 발행본과 다르다.
    pub has_changes: bool,
}

/// 초안을 만든다.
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
                     created_at, updated_at, number, published_on, false AS "has_changes!""#,
        Uuid::now_v7(),
        blog.as_uuid(),
        title,
        body,
        now,
    )
    .fetch_one(db)
    .await
}

/// 글 목록의 한 줄.
pub struct PostSummaryRow {
    pub id: Uuid,
    pub state: PostState,
    pub title: String,
    pub updated_at: DateTime<Utc>,
    pub number: Option<i64>,
    pub has_changes: bool,
}

/// 블로그의 글을 최근 고친 순으로. `state`가 있으면 그 상태의 글만.
pub async fn list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    state: Option<PostState>,
) -> sqlx::Result<Vec<PostSummaryRow>> {
    sqlx::query_as!(
        PostSummaryRow,
        r#"SELECT id, state AS "state: PostState", title, updated_at, number,
                  (state = 'public' AND (title, body, category_id)
                      IS DISTINCT FROM (published_title, published_body, published_category_id))
                      AS "has_changes!"
           FROM posts
           WHERE blog_id = $1 AND ($2::post_state IS NULL OR state = $2)
           ORDER BY updated_at DESC, id DESC"#,
        blog.as_uuid(),
        state as Option<PostState>,
    )
    .fetch_all(db)
    .await
}

/// 블로그의 글 하나.
pub async fn of_blog(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"SELECT id, state AS "state: PostState", title, body, category_id, version,
                  created_at, updated_at, number, published_on,
                  (state = 'public' AND (title, body, category_id)
                      IS DISTINCT FROM (published_title, published_body, published_category_id))
                      AS "has_changes!"
           FROM posts WHERE blog_id = $1 AND id = $2"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

/// 글을 잠그고 읽는다. 트랜잭션이 끝날 때까지 다른 요청이 이 글을 고치거나 발행하지 못한다. 없으면 `None`.
pub async fn lock(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<PostRow>> {
    sqlx::query_as!(
        PostRow,
        r#"SELECT id, state AS "state: PostState", title, body, category_id, version,
                  created_at, updated_at, number, published_on,
                  (state = 'public' AND (title, body, category_id)
                      IS DISTINCT FROM (published_title, published_body, published_category_id))
                      AS "has_changes!"
           FROM posts WHERE blog_id = $1 AND id = $2
           FOR UPDATE"#,
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

/// 글을 발행한다: 글 번호와 발행일을 적고, 지금의 제목, 본문, 카테고리를 발행본으로 굳히고, 상태를 공개로 바꾼다.
///
/// 고친 때와 `version`은 그대로다(발행은 글의 내용을 바꾸지 않는다).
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
                     created_at, updated_at, number, published_on, false AS "has_changes!""#,
        blog.as_uuid(),
        id,
        number,
        published_on,
        now,
    )
    .fetch_one(db)
    .await
}

/// 글을 비공개로 바꾼다. 글 번호, 발행일, 발행본은 그대로 둔다(다시 발행하면 같은 글 주소로 돌아온다).
///
/// 고친 때와 `version`은 그대로다(글의 내용을 바꾸지 않는다).
pub async fn unpublish(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<PostRow> {
    sqlx::query_as!(
        PostRow,
        r#"UPDATE posts SET state = 'private'
           WHERE blog_id = $1 AND id = $2
           RETURNING id, state AS "state: PostState", title, body, category_id, version,
                     created_at, updated_at, number, published_on, false AS "has_changes!""#,
        blog.as_uuid(),
        id,
    )
    .fetch_one(db)
    .await
}

/// 독자가 보는 공개 글 하나: 발행본과 그 카테고리 이름.
pub struct PublishedPostRow {
    pub title: String,
    /// ProseMirror JSON
    pub body: Value,
    pub published_on: NaiveDate,
    pub category_name: String,
    pub category_number: i64,
}

/// 이 글 번호의 공개 글. 공개가 아니거나 없는 번호면 `None`.
pub async fn published_by_number(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    number: i64,
) -> sqlx::Result<Option<PublishedPostRow>> {
    sqlx::query_as!(
        PublishedPostRow,
        r#"SELECT p.published_title AS "title!", p.published_body AS "body!",
                  p.published_on AS "published_on!", c.name AS category_name, c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.number = $2 AND p.state = 'public'"#,
        blog.as_uuid(),
        number,
    )
    .fetch_optional(db)
    .await
}

/// 공개 글 목록의 한 줄(발행본).
pub struct PublishedSummaryRow {
    pub number: i64,
    pub title: String,
    pub published_on: NaiveDate,
    pub category_name: String,
    pub category_number: i64,
}

/// 블로그의 공개 글을 발행일 최신순으로(같은 날이면 나중에 처음 발행한 글이 먼저). `offset`부터 `limit`개.
pub async fn published_list(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!", c.name AS category_name, c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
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

/// [`published_list`]에서 발행본의 카테고리가 이 카테고리이거나 그 바로 아래 하위 카테고리인 글만.
/// 카테고리는 2단계까지라 하위 카테고리의 하위는 없다.
pub async fn published_list_in_category(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    category_id: Uuid,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublishedSummaryRow>> {
    sqlx::query_as!(
        PublishedSummaryRow,
        r#"SELECT p.number AS "number!", p.published_title AS "title!",
                  p.published_on AS "published_on!", c.name AS category_name, c.number AS category_number
           FROM posts p
           JOIN categories c ON c.blog_id = p.blog_id AND c.id = p.published_category_id
           WHERE p.blog_id = $1 AND p.state = 'public' AND (c.id = $2 OR c.parent_id = $2)
           ORDER BY p.published_on DESC, p.number DESC
           LIMIT $3 OFFSET $4"#,
        blog.as_uuid(),
        category_id,
        limit,
        offset,
    )
    .fetch_all(db)
    .await
}

/// 카테고리마다 공개 글 수(발행본의 카테고리 기준, 하위 카테고리는 따로). 공개 글이 없는 카테고리는 빠진다.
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

/// 글을 지운다. 지웠으면 `true`, 없었으면 `false`.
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

/// 글의 제목, 본문, 카테고리를 바꾸고 `version`을 올린다. 글이 없으면 `None`.
/// 카테고리가 이 블로그에 없으면 오류다([`is_unknown_category`]).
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
                     (state = 'public' AND (title, body, category_id)
                         IS DISTINCT FROM (published_title, published_body, published_category_id))
                         AS "has_changes!""#,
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

/// 이 카테고리를 가리키던 글의 카테고리를 비운다(카테고리를 지울 때).
///
/// 글의 내용이 바뀌었으므로 `version`을 올린다. 주인이 글을 고친 것은 아니므로 고친 때는 그대로 둔다.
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

/// 발행본의 카테고리가 이 카테고리인 비공개 글의 발행본 카테고리를 비운다(카테고리를 지울 때).
///
/// 발행본은 주인이 고치는 내용이 아니므로 `version`과 고친 때는 그대로다.
/// 다시 발행하면 그때의 카테고리가 발행본의 카테고리가 된다.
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

/// 발행본의 카테고리가 이 카테고리인 공개 글이 있는가.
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

/// 글의 카테고리가 이 블로그에 없어서(다른 블로그의 것이거나 지웠거나) 저장하지 못했는가.
pub fn is_unknown_category(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .is_some_and(|c| c == "posts_category")
}
