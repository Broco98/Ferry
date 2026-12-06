use anyhow::Context;
use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{clock::Clock, models::BlogProfile, repositories, services};

pub async fn another_blog_owner_session(
    pool: &PgPool,
    clock: &dyn Clock,
    profile: &BlogProfile,
) -> anyhow::Result<String> {
    let unused_password = hex::encode(rand::random::<[u8; 16]>());
    let blog = services::blogs::create(pool, clock, profile, &unused_password).await?;
    let owner = repositories::owners::of_blog(pool, blog)
        .await?
        .context("방금 만든 블로그의 주인")?;
    Ok(services::sessions::start(pool, clock, blog, owner.id).await?)
}

pub async fn writing_record(
    pool: &PgPool,
    clock: &dyn Clock,
    owner_session_token: &str,
    first_day: NaiveDate,
    last_day: NaiveDate,
) -> anyhow::Result<Vec<(NaiveDate, i64)>> {
    let session = repositories::sessions::owner_by_token(
        pool,
        &services::sessions::token_hash(owner_session_token),
        clock.now(),
    )
    .await?
    .context("세션의 주인")?;
    let rows =
        repositories::writing_records::between(pool, session.owner.blog, first_day, last_day)
            .await?;
    Ok(rows.into_iter().map(|r| (r.written_on, r.amount)).collect())
}
