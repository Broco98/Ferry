//! 블로그와 주인 준비.

use sqlx::PgPool;

use crate::{
    clock::Clock,
    error::ApiError,
    repositories::{self, BlogId},
    services::password,
};

/// 서버가 뜰 때 "요청의 블로그"를 정한다.
///
/// - 블로그가 없으면 설정의 이름과 소개로 블로그 하나와 주인 하나를 만든다.
/// - 있으면 새로 만들지 않고, 이름과 소개만 설정에 맞춘다.
pub async fn prepare(
    pool: &PgPool,
    clock: &dyn Clock,
    name: &str,
    description: &str,
    owner_password: &str,
) -> Result<BlogId, ApiError> {
    if let Some(blog) = repositories::blogs::first(pool).await? {
        repositories::blogs::set_profile(pool, blog, name, description).await?;
        return Ok(blog);
    }
    create(pool, clock, name, description, owner_password).await
}

/// 블로그 하나와 그 주인을 만든다.
pub async fn create(
    pool: &PgPool,
    clock: &dyn Clock,
    name: &str,
    description: &str,
    owner_password: &str,
) -> Result<BlogId, ApiError> {
    let password_hash = password::hash(owner_password).await?;
    let now = clock.now();
    let mut tx = pool.begin().await?;
    let blog = repositories::blogs::insert(&mut *tx, name, description, now).await?;
    repositories::owners::insert(&mut *tx, blog, &password_hash, now).await?;
    tx.commit().await?;
    Ok(blog)
}
