//! 그림: 블로그에 보관한 그림의 목록과 크기, 그림 사용 기록(어느 문서가 어느 그림을 쓰는지).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::BlogId;
use crate::models::ImageUser;

/// `image_uses.kind`
#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "image_use_kind", rename_all = "snake_case")]
enum ImageUseKind {
    Card,
    PostBody,
    PostPublished,
}

/// 문서를 `image_uses`의 열(kind, card_id, post_id)로.
fn columns(user: ImageUser) -> (ImageUseKind, Option<Uuid>, Option<Uuid>) {
    match user {
        ImageUser::Card(id) => (ImageUseKind::Card, Some(id), None),
        ImageUser::PostBody(id) => (ImageUseKind::PostBody, None, Some(id)),
        ImageUser::PostPublished(id) => (ImageUseKind::PostPublished, None, Some(id)),
    }
}

/// 이 문서의 그림 사용 기록을 이 파일 이름의 그림들로 바꾸고, 이 문서가 새로 쓰게 된 그림의 id들을 돌려준다
/// (전에 이 문서의 사용 기록에 없던 그림).
/// 이 블로그에 없는 파일 이름(올리지 않았거나 다른 블로그의 그림)은 적지 않는다.
pub async fn set_uses(
    conn: &mut PgConnection,
    blog: BlogId,
    user: ImageUser,
    file_names: &[String],
) -> sqlx::Result<Vec<Uuid>> {
    let before = delete_uses(&mut *conn, blog, user).await?;
    let (kind, card_id, post_id) = columns(user);
    let after = sqlx::query_scalar!(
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
    Ok(after
        .into_iter()
        .filter(|id| !before.contains(id))
        .collect())
}

/// 이 그림들을 "올렸지만 아직 어느 문서에도 저장하지 않은 그림"에서 뺀다.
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

/// 이 문서의 그림 사용 기록을 지우고, 그 문서가 쓰던 그림의 id들을 돌려준다.
pub async fn delete_uses(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    user: ImageUser,
) -> sqlx::Result<Vec<Uuid>> {
    let (kind, card_id, post_id) = columns(user);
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

/// 이 그림들 가운데 사용 기록이 하나도 없고, 올렸지만 아직 저장하지 않은 그림도 아닌 그림의 행을 지운다.
/// 지운 그림의 파일 이름을 돌려준다.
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

/// 올린 그림을 적는다: 없으면 더하고, 이 블로그에 같은 파일 이름의 그림이 이미 있으면 그 그림을 준다.
/// 어느 쪽이든 "올렸지만 아직 어느 문서에도 저장하지 않은 그림"으로 적는다(`now`).
pub async fn upload(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
    width: i32,
    height: i32,
    now: DateTime<Utc>,
) -> sqlx::Result<Uploaded> {
    let new_id = Uuid::now_v7();
    let row = sqlx::query!(
        r#"INSERT INTO images (id, blog_id, file_name, width, height, created_at, unsaved_upload_at)
           VALUES ($1, $2, $3, $4, $5, $6, $6)
           ON CONFLICT (blog_id, file_name) DO UPDATE SET unsaved_upload_at = EXCLUDED.unsaved_upload_at
           RETURNING id, width, height"#,
        new_id,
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
        // 이미 있던 그림이면 그 그림의 id가 돌아온다.
        created: row.id == new_id,
    })
}

/// 올린 그림. `created`는 새로 더했는지다(같은 그림이 이미 있었으면 `false`).
pub struct Uploaded {
    pub image: ImageRow,
    pub created: bool,
}

/// 이 블로그의 이 그림 파일을 두거나 지우는 일을 트랜잭션이 끝날 때까지 혼자 한다(advisory lock).
/// 그림 올리기와, 행을 지운 그림의 파일 지우기가 서로 끼어들지 않게 한다.
pub async fn lock_file(db: impl PgExecutor<'_>, blog: BlogId, file_name: &str) -> sqlx::Result<()> {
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

/// 이 블로그의 공개 글 가운데 발행본이 이 파일 이름의 그림을 쓰는 글이 있는가.
pub async fn is_published(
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

/// 이 블로그의 이 파일 이름의 그림.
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
