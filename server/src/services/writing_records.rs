use sqlx::PgConnection;

use crate::{
    clock::Clock,
    content::{self, ir::Block},
    error::ApiError,
    models::BlogId,
    repositories,
};

#[derive(PartialEq)]
pub struct PostText<'a> {
    pub title: &'a str,
    pub body: &'a [Block],
}

impl PostText<'_> {
    fn characters(&self) -> usize {
        self.title.chars().count() + content::ir::characters(self.body)
    }
}

pub async fn record_edit(
    conn: &mut PgConnection,
    clock: &dyn Clock,
    blog: BlogId,
    before: PostText<'_>,
    after: PostText<'_>,
) -> Result<(), ApiError> {
    if before == after {
        return Ok(());
    }
    let amount = before.characters().abs_diff(after.characters());
    let amount = i64::try_from(amount).map_err(ApiError::internal)?;
    repositories::writing_records::add(conn, blog, clock.today(), amount).await?;
    Ok(())
}

pub async fn record_publish(
    conn: &mut PgConnection,
    clock: &dyn Clock,
    blog: BlogId,
) -> Result<(), ApiError> {
    repositories::writing_records::add(conn, blog, clock.today(), 0).await?;
    Ok(())
}
