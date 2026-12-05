use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::BlogId;
use crate::models::ImageUser;

#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "image_use_kind", rename_all = "snake_case")]
enum ImageUseKind {
    Card,
    PostBody,
    PostPublished,
}

fn image_use_columns(user: ImageUser) -> (ImageUseKind, Option<Uuid>, Option<Uuid>) {
    match user {
        ImageUser::Card(id) => (ImageUseKind::Card, Some(id), None),
        ImageUser::PostBody(id) => (ImageUseKind::PostBody, None, Some(id)),
        ImageUser::PostPublished(id) => (ImageUseKind::PostPublished, None, Some(id)),
    }
}

pub async fn set_uses(
    conn: &mut PgConnection,
    blog: BlogId,
    user: ImageUser,
    file_names: &[String],
) -> sqlx::Result<Vec<Uuid>> {
    let previously_used = delete_uses(&mut *conn, blog, user).await?;
    let (kind, card_id, post_id) = image_use_columns(user);
    let now_used = sqlx::query_scalar!(
        r#"INSERT INTO image_uses (blog_id, image_id, kind, card_id, post_id)
           SELECT blog_id, id, $2, $3, $4 FROM images WHERE blog_id = $1 AND file_name = ANY($5)
           ON CONFLICT DO NOTHING
           RETURNING image_id"#,
        blog.as_uuid(),
        kind as ImageUseKind,
        card_id,
        post_id,
        file_names,
    )
    .fetch_all(conn)
    .await?;
    Ok(now_used
        .into_iter()
        .filter(|id| !previously_used.contains(id))
        .collect())
}

pub async fn mark_saved(db: impl PgExecutor<'_>, blog: BlogId, ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query!(
        r#"UPDATE images SET unsaved_upload_at = NULL
           WHERE blog_id = $1 AND id = ANY($2) AND unsaved_upload_at IS NOT NULL"#,
        blog.as_uuid(),
        ids,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_uses(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    user: ImageUser,
) -> sqlx::Result<Vec<Uuid>> {
    let (kind, card_id, post_id) = image_use_columns(user);
    sqlx::query_scalar!(
        r#"DELETE FROM image_uses
           WHERE blog_id = $1 AND kind = $2 AND (card_id = $3 OR post_id = $4)
           RETURNING image_id"#,
        blog.as_uuid(),
        kind as ImageUseKind,
        card_id,
        post_id,
    )
    .fetch_all(db)
    .await
}

pub async fn delete_unused(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    ids: &[Uuid],
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"DELETE FROM images AS i
           WHERE i.blog_id = $1 AND i.id = ANY($2) AND i.unsaved_upload_at IS NULL
             AND NOT EXISTS (SELECT 1 FROM image_uses AS u WHERE u.image_id = i.id)
           RETURNING i.file_name"#,
        blog.as_uuid(),
        ids,
    )
    .fetch_all(db)
    .await
}

pub struct ImageRow {
    pub id: Uuid,
    pub width: i32,
    pub height: i32,
}

pub async fn upload(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
    width: i32,
    height: i32,
    now: DateTime<Utc>,
) -> sqlx::Result<Uploaded> {
    let id_if_created = Uuid::now_v7();
    let row = sqlx::query!(
        r#"INSERT INTO images (id, blog_id, file_name, width, height, created_at, unsaved_upload_at)
           VALUES ($1, $2, $3, $4, $5, $6, $6)
           ON CONFLICT (blog_id, file_name) DO UPDATE SET unsaved_upload_at = EXCLUDED.unsaved_upload_at
           RETURNING id, width, height"#,
        id_if_created,
        blog.as_uuid(),
        file_name,
        width,
        height,
        now,
    )
    .fetch_one(db)
    .await?;
    Ok(Uploaded {
        image: ImageRow {
            id: row.id,
            width: row.width,
            height: row.height,
        },
        created: row.id == id_if_created,
    })
}

pub struct Uploaded {
    pub image: ImageRow,
    pub created: bool,
}

pub async fn lock_file_until_commit(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"SELECT 1 AS "locked!"
           FROM pg_advisory_xact_lock(hashtextextended($1::uuid::text || '/' || $2, 0))"#,
        blog.as_uuid(),
        file_name,
    )
    .fetch_one(db)
    .await?;
    Ok(())
}

pub async fn is_used_by_public_post(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
) -> sqlx::Result<bool> {
    let published = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1
               FROM images AS i
               JOIN image_uses AS u ON u.image_id = i.id AND u.kind = 'post_published'
               JOIN posts AS p ON p.id = u.post_id
               WHERE i.blog_id = $1 AND i.file_name = $2 AND p.blog_id = $1 AND p.state = 'public'
           ) AS "published!""#,
        blog.as_uuid(),
        file_name,
    )
    .fetch_one(db)
    .await?;
    Ok(published)
}

pub async fn by_file_name(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
) -> sqlx::Result<Option<ImageRow>> {
    sqlx::query_as!(
        ImageRow,
        r#"SELECT id, width, height FROM images WHERE blog_id = $1 AND file_name = $2"#,
        blog.as_uuid(),
        file_name,
    )
    .fetch_optional(db)
    .await
}
