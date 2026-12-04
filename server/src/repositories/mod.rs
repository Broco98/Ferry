//! 저장소 계층. SQL은 여기에만 둔다(ADR 0019).
//!
//! 블로그의 데이터에 닿는 함수는 [`BlogId`]를 반드시 받고, 쿼리를 그 블로그로 거른다(ADR 0017).
//! `BlogId`는 이 모듈 밖에서 만들 수 없다. 그래서 경로나 본문에서 읽은 UUID로는 다른 블로그에 닿을 수 없다.
//! `BlogId`가 저장소 밖으로 나가는 곳은 두 판정뿐이다.
//!
//! - "요청의 주인": [`sessions::owner_by_token`] (세션 쿠키 → 주인과 블로그)
//! - "요청의 블로그": [`blogs::first`]·[`blogs::insert`] (서버가 뜰 때 정한 블로그)
//!
//! 함수 모양: `pub async fn 이름(db: impl PgExecutor<'_>, blog: BlogId, …) -> sqlx::Result<T>`.
//! 쿼리 하나는 `&PgPool`과 트랜잭션(`&mut *tx`)을 둘 다 받도록 `impl PgExecutor<'_>`로,
//! 쿼리 여럿을 부르는 함수는 `&mut PgConnection`으로 받는다.

pub mod blogs;
pub mod cards;
pub mod categories;
pub mod images;
pub mod owners;
pub mod posts;
pub mod sessions;

use uuid::Uuid;

/// 블로그 ID. 저장소에서 읽거나 만든 값만 있다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlogId(Uuid);

impl BlogId {
    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}
