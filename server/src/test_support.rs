use anyhow::Context;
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
