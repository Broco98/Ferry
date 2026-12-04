//! 테스트 준비 전용. 통합 테스트(`server/tests`)가 API로 할 수 없는 준비를 한다.
//! 서버 코드는 부르지 않는다.

use anyhow::Context;
use sqlx::PgPool;

use crate::{clock::Clock, repositories, services};

/// 블로그를 하나 더 만들고, 그 블로그 주인의 세션 쿠키 값을 돌려준다.
///
/// 로그인 API는 "요청의 블로그" 하나만 보므로, 둘째 블로그의 주인은 이 세션으로만 요청할 수 있다.
pub async fn another_blog(
    pool: &PgPool,
    clock: &dyn Clock,
    name: &str,
    description: &str,
) -> anyhow::Result<String> {
    let unused_password = hex::encode(rand::random::<[u8; 16]>());
    let blog = services::blogs::create(pool, clock, name, description, &unused_password).await?;
    let owner = repositories::owners::of_blog(pool, blog)
        .await?
        .context("방금 만든 블로그의 주인")?;
    Ok(services::sessions::start(pool, clock, blog, owner.id).await?)
}
