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

/// 이 문서의 그림 사용 기록을 이 파일 이름의 그림들로 바꾼다.
/// 이 블로그에 없는 파일 이름(올리지 않았거나 다른 블로그의 그림)은 적지 않는다.
pub async fn set_uses(
    conn: &mut PgConnection,
    blog: BlogId,
    user: ImageUser,
    file_names: &[String],
) -> sqlx::Result<()> {
    delete_uses(&mut *conn, blog, user).await?;
    let (kind, card_id, post_id) = columns(user);
    sqlx::query!(
        r#"INSERT INTO image_uses (blog_id, image_id, kind, card_id, post_id)
           SELECT blog_id, id, $2, $3, $4 FROM images WHERE blog_id = $1 AND file_name = ANY($5)
           ON CONFLICT DO NOTHING"#,
        blog.as_uuid(),
        kind as ImageUseKind,
        card_id,
        post_id,
        file_names,
    )
    .execute(conn)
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

/// 이 그림들 가운데 사용 기록이 하나도 없는 그림의 행을 지우고, 지운 그림의 파일 이름을 돌려준다.
pub async fn delete_unused(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    ids: &[Uuid],
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"DELETE FROM images AS i
           WHERE i.blog_id = $1 AND i.id = ANY($2)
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

/// 그림을 더한다. 이 블로그에 같은 파일 이름의 그림이 이미 있으면 더하지 않고 `None`.
pub async fn insert(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    file_name: &str,
    width: i32,
    height: i32,
    now: DateTime<Utc>,
) -> sqlx::Result<Option<ImageRow>> {
    sqlx::query_as!(
        ImageRow,
        r#"INSERT INTO images (id, blog_id, file_name, width, height, created_at)
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT (blog_id, file_name) DO NOTHING
           RETURNING id, width, height"#,
        Uuid::now_v7(),
        blog.as_uuid(),
        file_name,
        width,
        height,
        now,
    )
    .fetch_optional(db)
    .await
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
