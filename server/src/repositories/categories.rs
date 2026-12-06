use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::BlogId;

pub struct CategoryRow {
    pub id: Uuid,
    pub number: i64,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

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

pub async fn lock_for_delete(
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

pub async fn has_children(db: impl PgExecutor<'_>, blog: BlogId, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM categories WHERE blog_id = $1 AND parent_id = $2) AS "exists!""#,
        blog.as_uuid(),
        id,
    )
    .fetch_one(db)
    .await
}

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

pub fn is_name_taken(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .is_some_and(|c| c == "categories_sibling_name")
}
