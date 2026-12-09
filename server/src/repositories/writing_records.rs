use chrono::NaiveDate;
use sqlx::PgExecutor;

use super::BlogId;

pub async fn add(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    written_on: NaiveDate,
    amount: i64,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO writing_records (blog_id, written_on, amount) VALUES ($1, $2, $3)
         ON CONFLICT (blog_id, written_on)
         DO UPDATE SET amount = writing_records.amount + EXCLUDED.amount",
        blog.as_uuid(),
        written_on,
        amount,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct WritingRecordRow {
    pub written_on: NaiveDate,
    pub amount: i64,
}

pub async fn between(
    db: impl PgExecutor<'_>,
    blog: BlogId,
    first_day: NaiveDate,
    last_day: NaiveDate,
) -> sqlx::Result<Vec<WritingRecordRow>> {
    sqlx::query_as!(
        WritingRecordRow,
        "SELECT written_on, amount FROM writing_records
         WHERE blog_id = $1 AND written_on BETWEEN $2 AND $3
         ORDER BY written_on",
        blog.as_uuid(),
        first_day,
        last_day,
    )
    .fetch_all(db)
    .await
}
