use sqlx::PgPool;

use crate::{
    clock::Clock,
    error::ApiError,
    models::BlogProfile,
    repositories::{self, BlogId},
    services::password,
};

pub async fn profile(pool: &PgPool, blog: BlogId) -> Result<BlogProfile, ApiError> {
    Ok(repositories::blogs::profile(pool, blog).await?)
}

pub async fn prepare(
    pool: &PgPool,
    clock: &dyn Clock,
    profile: &BlogProfile,
    owner_password: &str,
) -> Result<BlogId, ApiError> {
    if let Some(blog) = repositories::blogs::first(pool).await? {
        repositories::blogs::set_profile(pool, blog, profile).await?;
        set_owner_password(pool, blog, owner_password).await?;
        return Ok(blog);
    }
    create(pool, clock, profile, owner_password).await
}

async fn set_owner_password(
    pool: &PgPool,
    blog: BlogId,
    owner_password: &str,
) -> Result<(), ApiError> {
    let owner = repositories::owners::of_blog(pool, blog)
        .await?
        .ok_or_else(|| ApiError::internal("블로그에 주인이 없다"))?;
    if password::matches(owner_password, &owner.password_hash).await? {
        return Ok(());
    }
    let password_hash = password::hash(owner_password).await?;
    let mut tx = pool.begin().await?;
    repositories::owners::set_password_hash(&mut *tx, blog, &password_hash).await?;
    repositories::sessions::delete_all(&mut *tx, blog).await?;
    tx.commit().await?;
    tracing::info!("주인 비밀번호가 바뀌어 모든 기기를 로그아웃했다");
    Ok(())
}

pub async fn create(
    pool: &PgPool,
    clock: &dyn Clock,
    profile: &BlogProfile,
    owner_password: &str,
) -> Result<BlogId, ApiError> {
    let password_hash = password::hash(owner_password).await?;
    let now = clock.now();
    let mut tx = pool.begin().await?;
    let blog = repositories::blogs::insert(&mut *tx, profile, now).await?;
    repositories::owners::insert(&mut *tx, blog, &password_hash, now).await?;
    tx.commit().await?;
    Ok(blog)
}
