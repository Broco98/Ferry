//! 카테고리.

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;

pub struct CategoryRow {
    pub id: Uuid,
    /// 카테고리 번호. 블로그마다 1부터 만든 차례로 매긴다(ADR 0018).
    pub number: i64,
    pub name: String,
    /// 비어 있으면 맨 위 카테고리
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// 블로그의 모든 카테고리. 카테고리 번호 순(만든 순)이다.
pub async fn list(db: impl PgExecutor<'_>, blog: BlogId) -> sqlx::Result<Vec<CategoryRow>> {
    sqlx::query_as!(
        CategoryRow,
        "SELECT id, number, name, parent_id, created_at
         FROM categories WHERE blog_id = $1
         ORDER BY number",
        blog.as_uuid(),
    )
    .fetch_all(db)
    .await
}

/// 카테고리를 만든다. 블로그의 다음 카테고리 번호를 매기고, 다음 번호를 하나 올린다.
/// 문장 하나라서, 만들지 못하면(이름이 겹치면 [`is_name_taken`]) 번호도 올라가지 않는다.
pub async fn insert(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    name: &str,
    parent_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> sqlx::Result<CategoryRow> {
    sqlx::query_as!(
        CategoryRow,
        "WITH next AS (
             UPDATE blogs SET next_category_number = next_category_number + 1
             WHERE id = $1
             RETURNING next_category_number - 1 AS number
         )
         INSERT INTO categories (id, blog_id, number, name, parent_id, created_at)
         SELECT $2, $1, next.number, $3, $4, $5 FROM next
         RETURNING id, number, name, parent_id, created_at",
        blog.as_uuid(),
        Uuid::now_v7(),
        name,
        parent_id,
        now,
    )
    .fetch_one(db)
    .await
}

/// 카테고리 이름을 바꾼다. 카테고리가 없으면 `None`.
pub async fn rename(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
    name: &str,
) -> sqlx::Result<Option<CategoryRow>> {
    sqlx::query_as!(
        CategoryRow,
        "UPDATE categories SET name = $3
         WHERE blog_id = $1 AND id = $2
         RETURNING id, number, name, parent_id, created_at",
        blog.as_uuid(),
        id,
        name,
    )
    .fetch_optional(db)
    .await
}

/// 지우려는 카테고리를 잠그고 읽는다. 트랜잭션이 끝날 때까지 다른 요청이 그 아래에 카테고리를 만들거나
/// 글의 카테고리로 고르지 못한다(참조 검사가 이 잠금을 기다린다). 없으면 `None`.
pub async fn lock(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    id: Uuid,
) -> sqlx::Result<Option<CategoryRow>> {
    sqlx::query_as!(
        CategoryRow,
        "SELECT id, number, name, parent_id, created_at
         FROM categories WHERE blog_id = $1 AND id = $2
         FOR UPDATE",
        blog.as_uuid(),
        id,
    )
    .fetch_optional(db)
    .await
}

/// 하위 카테고리가 있는가.
pub async fn has_children(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM categories WHERE blog_id = $1 AND parent_id = $2) AS "exists!""#,
        blog.as_uuid(),
        id,
    )
    .fetch_one(db)
    .await
}

/// 카테고리를 지운다. 지운 번호는 다시 쓰지 않는다(블로그의 다음 번호는 그대로다).
pub async fn delete(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM categories WHERE blog_id = $1 AND id = $2",
        blog.as_uuid(),
        id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// 같은 상위 카테고리 아래에 같은 이름이 있어서 만들거나 이름을 바꾸지 못했는가.
pub fn is_name_taken(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .is_some_and(|c| c == "categories_sibling_name")
}
