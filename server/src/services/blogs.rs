//! 블로그와 주인 준비.

use sqlx::PgPool;

use crate::{
    clock::Clock,
    error::ApiError,
    repositories::{self, BlogId, blogs::BlogProfile},
    services::password,
};

/// 블로그의 이름과 블로그 소개.
pub async fn profile(pool: &PgPool, blog: BlogId) -> Result<BlogProfile, ApiError> {
    Ok(repositories::blogs::profile(pool, blog).await?)
}

/// 서버가 뜰 때 "요청의 블로그"를 정한다.
///
/// - 블로그가 없으면 설정의 이름과 소개로 블로그 하나와 주인 하나를 만든다.
/// - 있으면 새로 만들지 않고, 이름과 소개를 설정에 맞추고, 주인 비밀번호를 맞춘다([`set_owner_password`]).
pub async fn prepare(
    pool: &PgPool,
    clock: &dyn Clock,
    name: &str,
    description: &str,
    owner_password: &str,
) -> Result<BlogId, ApiError> {
    if let Some(blog) = repositories::blogs::first(pool).await? {
        repositories::blogs::set_profile(pool, blog, name, description).await?;
        set_owner_password(pool, blog, owner_password).await?;
        return Ok(blog);
    }
    create(pool, clock, name, description, owner_password).await
}

/// 설정의 비밀번호가 DB의 해시와 맞지 않으면, 해시를 바꾸고 그 블로그의 세션을 모두 지운다.
/// 비밀번호가 새었을 때 `.env`의 비밀번호를 바꾸고 다시 띄우면 모든 기기가 로그아웃된다.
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
