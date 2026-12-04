---
status: accepted
---

# DB는 ORM 대신 sqlx로 다룬다

서버는 PostgreSQL을 sqlx로 다룬다. SQL을 직접 쓰고, 빌드할 때 쿼리를 실제 스키마에 대고 검사한다.

"DB 의존성을 줄이려면 ORM이 낫지 않나"를 따져 봤다. 하지만 Ferry는 본문을 `jsonb`에 두고(ADR 0015) 블로그 ID를 막는 데 PostgreSQL의 행 수준 보안을 쓸 수 있어서(ADR 0017), 어느 라이브러리를 골라도 PostgreSQL에 묶인다. ORM은 DB 엔진 종속을 조금 줄이는 대신 그 ORM에 대한 종속을 늘린다. 그래서 DB 의존은 라이브러리가 아니라 구조로 줄인다. SQL은 서버의 `repositories` 계층 밖에 두지 않는다. 근거는 [Rust DB 접근 조사](../research/rust-db-access.md)에 있다.

## Considered Options

- SeaORM: 반복되는 CRUD 코드가 줄고 엔티티 코드를 만들어 준다. sqlx 위에서 돌아서 나중에 옮겨 가기도 쉽다. 하지만 DB와 대조하는 컴파일 검사가 없고, `jsonb` 컬럼은 SeaORM에서도 PostgreSQL 전용이다.
- Diesel: `schema.rs`를 기준으로 타입 시스템이 쿼리를 검사하고 빌드에 DB가 필요 없다. 하지만 타입 에러가 어렵고, 비동기는 `diesel-async`를 따로 써야 한다.

## Consequences

- 빌드하려면 살아 있는 DB나 커밋해 둔 `.sqlx` 캐시가 필요하다. CI는 캐시로 빌드한다.
- 실행 중에 조립하는 쿼리(`QueryBuilder`)는 컴파일할 때 검사받지 못한다. 그런 쿼리는 테스트로 막는다.
- 테스트는 `#[sqlx::test]`로 테스트마다 새 DB를 만들어 실제 PostgreSQL에 대고 돌린다.
- broco가 SQL을 직접 익힌다. Rust를 고른 것(ADR 0011)과 같은 이유다.
