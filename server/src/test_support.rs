//! 테스트 준비 전용. 통합 테스트(`server/tests`)가 API로 할 수 없는 준비를 한다.

use sqlx::PgPool;

use crate::clock::Clock;

/// 블로그를 하나 더 만들고, 그 블로그 주인의 세션 쿠키 값을 돌려준다.
pub async fn another_blog(
    _pool: &PgPool,
    _clock: &dyn Clock,
    _name: &str,
    _description: &str,
) -> anyhow::Result<String> {
    anyhow::bail!("아직 없다")
}
