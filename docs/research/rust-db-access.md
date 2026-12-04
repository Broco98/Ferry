# Rust 서버의 PostgreSQL 접근 방식 조사: sqlx · SeaORM · Diesel

- 조사 날짜: **2026-12-02** (아래 모든 출처의 접속일도 같다)
- 범위: Ferry 서버(axum 바이너리 하나 + PostgreSQL, ADR 0014)가 DB에 닿는 방법으로 sqlx, SeaORM, Diesel(+ `diesel-async`) 중 무엇을 고를지에 필요한 사실과 의견. 본문은 ProseMirror JSON을 `jsonb`로 두고(ADR 0015), 모든 표에 블로그 ID가 있다(ADR 0017). 사실 절(1~8)의 근거는 1차 출처만 썼다(crates.io API, docs.rs, 공식 문서, 각 프로젝트 GitHub 저장소의 README·CHANGELOG·릴리스, PostgreSQL 공식 문서). 의견 절(9)은 메인테이너 글과 이름이 알려진 실무자 글을 썼고 따로 떼어 두었다. 이 문서는 결정을 내리지 않는다.
- 표기
  - 각 답 끝의 `[출처]`가 근거다. crates.io 날짜는 API의 `created_at`(UTC)이다. docs.rs는 조사 시점의 latest 버전을 적었다. GitHub 활동은 2026-12-02에 GitHub API로 본 값이다.
  - **[의견]**: 사실이 아니라 누군가의 판단이다. 누가, 언제 썼는지 함께 적었다.
  - **[추론]**: 1차 출처 여러 개를 이어서 내가 내린 결론이다. 문서에 그대로 적힌 문장은 아니다.
  - **[미확인]**: 1차 출처로 확인하지 못했다.
  - PostgreSQL 문서의 `current`는 조사 시점에 **PostgreSQL 19**(2026-11-19 출시)다.

## 설계에 바로 영향을 주는 사실 (요약)

1. **최신 버전.** sqlx **0.9.1**(2026-11-18), sea-orm **2.0.4**(2026-09-27), diesel **2.4.0**(2026-11-13), diesel-async **0.10.0**(2026-11-13). 셋 다 지금도 활발히 커밋된다. diesel-async는 2026-11-24에 별도 저장소를 보관(archive)하고 diesel 본 저장소로 들어갔다. sqlx 저장소는 `launchbadge/sqlx`에서 `transact-rs/sqlx`로 옮겨졌다.
2. **SeaORM은 sqlx 위에 있다.** sea-orm 2.0.4는 `sqlx ^0.9.0`과 `sea-query ~1.0.0`에 의존한다. SeaORM이 SQL을 만들고(SeaQuery), 실제 연결·풀·드라이버는 sqlx다. `get_postgres_connection_pool()`로 밑의 sqlx `PgPool`을 꺼내 쓸 수도 있다.
3. **"컴파일 타임 검사"는 셋이 서로 다른 것을 검사한다.**
   - sqlx `query!` 매크로: 빌드할 때 **실제 DB에 SQL을 prepare 시켜** 문법·의미·인자 개수와 타입·결과 컬럼 타입을 확인한다. 빌드에는 `DATABASE_URL`(살아 있는 DB) 또는 커밋해 둔 `.sqlx` 오프라인 캐시가 필요하다. 런타임에 조립하는 쿼리(`QueryBuilder`)는 검사하지 않는다.
   - Diesel: `schema.rs`(`table!` 매크로)를 기준으로 **Rust 타입 시스템이** 쿼리 DSL을 검사한다. 컴파일할 때 DB는 필요 없다. `schema.rs`는 마이그레이션을 돌릴 때 diesel_cli가 DB에서 다시 만든다.
   - SeaORM: SQL은 런타임에 만들어지고 DB와 대조하지 않는다. 2.0의 "strongly-typed column"이 컬럼 타입과 값 타입이 안 맞는 것 정도를 컴파일 때 잡는다.
4. **`jsonb`는 셋 다 된다. 다만 쓰는 방식이 모두 Postgres 전용이다.** sqlx는 `json` feature와 `Json<T>`를 쓴다. SeaORM은 `column_type = "JsonBinary"`를 쓰고, 문서가 이를 "Postgres only"라고 적는다. Diesel은 `Jsonb` SQL 타입이 `serde_json::Value`와 짝지어지고, jsonb 연산자(`@>`, `?`, `||` 등)는 `postgres_backend` 전용 트레이트에 있다.
5. **RLS용 트랜잭션 설정은 셋 다 "원시 SQL 한 줄"로 한다. 셋 다 이를 위한 전용 기능은 없다.** PostgreSQL에서 `SET LOCAL`은 트랜잭션 밖에서는 경고만 내고 효과가 없고, 값 자리에 바인드 파라미터를 쓸 수 없다. 대신 `SELECT set_config('app.blog_id', $1, true)`를 쓰면 값을 바인드하면서 트랜잭션 범위로 설정할 수 있다. 세 라이브러리 모두 트랜잭션 안에서 바인드 파라미터가 있는 원시 SQL을 실행할 수 있다. SeaORM 2.0의 RBAC는 **표 단위, 애플리케이션 계층** 권한이라 행 단위 RLS가 아니다.
6. **RLS를 우회하는 역할이 있다.** 슈퍼유저와 `BYPASSRLS` 역할은 늘 우회한다. 표 소유자도 기본으로 우회하고, `ALTER TABLE ... FORCE ROW LEVEL SECURITY`를 해야 정책을 받는다. 정책이 하나도 없으면 기본 거부(default-deny)다.
7. **동적 쿼리.** sqlx는 `QueryBuilder`(검사 없음, `push`는 이스케이프하지 않음)를 쓴다. SeaORM은 `Condition::all()/any()`와 `apply_if`를 쓴다. Diesel은 `into_boxed()`를 쓴다(백엔드가 고정되고, 인라인되지 않아 약간 느리다).
8. **테스트.** `#[sqlx::test]`는 테스트마다 **새 DB를 만들고 마이그레이션을 적용**해 실제 Postgres로 돌린다. Diesel(sync·async 모두)은 커밋하지 않는 `begin_test_transaction`을 준다. SeaORM은 `MockDatabase`(정해 둔 결과를 돌려주고 실행된 SQL을 기록할 뿐, DB에서 SQL을 검증하지 않는다)를 주고, 프로덕션은 Postgres로 두고 테스트는 SQLite로 돌릴 수 있다고 내세운다.
9. **마이그레이션.** sqlx-cli는 평범한 `.sql` 파일을 쓴다(`-r`로 up/down). diesel_cli는 `up.sql`/`down.sql`을 쓰고, 2.4부터 Rust로도 마이그레이션을 쓸 수 있다. sea-orm-cli는 Rust 마이그레이션 크레이트를 만든다(SeaQuery 또는 원시 SQL). SeaORM 2.0에는 엔티티에서 스키마를 맞추는 `schema-sync`도 있다. 다만 SeaORM 블로그는 이것이 프로덕션에 맞지 않을 수 있다고 적는다.
10. **드라이버.** sqlx의 Postgres 드라이버는 순수 Rust다. Diesel의 동기 Postgres 연결과 diesel_cli는 libpq(C)가 필요하다(번들 빌드 옵션은 있다). diesel-async의 Postgres는 `tokio-postgres`(순수 Rust) 위에 있다. 필요한 Rust 버전(MSRV)은 sqlx 0.9와 sea-orm 2.0이 1.94, diesel 2.4가 1.88이다.

---

## (1) 버전, 출시일, 유지보수 활동

| 크레이트 | 최신 | 출시일(crates.io) | 직전 주요 버전 | MSRV | 누적 다운로드 |
|---|---|---|---|---|---|
| `sqlx` | 0.9.1 | 2026-11-18 | 0.9.0(2026-05-21), 0.8.6(2025-05-19) | 1.94.0 | 약 2.05억 |
| `sea-orm` | 2.0.4 | 2026-09-27 | 2.0.0(2026-07-19), 그 전에 2.0.0-rc.43까지 | 1.94.0 | 약 3,100만 |
| `diesel` | 2.4.0 | 2026-11-13 | 2.3.14(2026-10-07), 2.3.x는 거의 매달 패치 | 1.88.0 | 약 4,870만 |
| `diesel-async` | 0.10.0 | 2026-11-13 | 0.9.2(2026-06-19) | 1.88.0 | 약 1,960만 |
| `sea-query` | 1.0.2 | 2026-08-12 | 1.0.0(2026-05-28) | 1.88.0 | 약 4,290만 |

[출처] https://crates.io/api/v1/crates/sqlx, https://crates.io/api/v1/crates/sea-orm, https://crates.io/api/v1/crates/diesel, https://crates.io/api/v1/crates/diesel-async, https://crates.io/api/v1/crates/sea-query

- 다운로드 수는 생태계 규모를 대충 보여 줄 뿐이다. sea-orm이 sqlx에 의존하므로 SeaORM 사용자의 빌드도 sqlx 다운로드에 잡힌다 **[추론]**.
- **sqlx**
  - 0.9.0 CHANGELOG는 저장소를 새 GitHub 조직 `transact-rs`로 옮긴다고 적었다. 이유는 SQLx가 몇 년째 LaunchBadge 회사가 아니라 주요 저자들이 함께 유지하고 있다는 것이다. 지금 `launchbadge/sqlx`로 접근하면 `transact-rs/sqlx`로 연결된다.
  - 최근 커밋은 2026-11-25다. 기여 상위는 mehcode(963), abonander(423)다. 열린 이슈와 PR은 796개다.
  - GitHub Releases는 쓰지 않고 `CHANGELOG.md`로 릴리스를 알린다. CHANGELOG의 0.9.0 날짜(2026-05-06)는 crates.io 게시일(2026-05-21)과 다르다.
  - 0.9.1 CHANGELOG에는 `AI_POLICY.md`가 들어갔다. 에이전트가 주로 작성한 이슈·PR이나 Claude 등에 귀속된 커밋은 받지 않는다는 내용이다. Ferry가 sqlx에 기여할 일이 생기면 알아 둘 점이다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md (0.9.0, 0.9.1 절), https://github.com/transact-rs/sqlx/commits/main, https://api.github.com/repos/launchbadge/sqlx
- **SeaORM**
  - 최근 커밋은 2026-11-30이다(예: "Make concurrent migrations safe on PostgreSQL"). 기여 상위는 tyt2y3(2,146), billy1624(921)이다. 열린 이슈와 PR은 226개다.
  - 2.0은 긴 RC 기간(rc.43까지)을 거쳐 2026-07-19에 2.0.0이 나왔다. README에는 아직 "2.0이 RC 단계"라는 문장이 남아 있어 crates.io와 어긋난다.

  [출처] https://github.com/SeaQL/sea-orm/commits/master, https://github.com/SeaQL/sea-orm/releases, https://github.com/SeaQL/sea-orm/blob/master/README.md ("Releases" 절)
- **Diesel / diesel-async**
  - 2.4.0 릴리스 노트에는 14개월 동안 76명이 기여했다고 적혀 있다. 주요 기능은 뷰 지원, 별도 MariaDB 백엔드, Rust로 쓰는 마이그레이션, `#[derive(MultiConnection)]`의 diesel-async 지원이다. 발표 글은 Rust Foundation이 최근 유지보수를 후원했다고 밝힌다.
  - 최근 커밋은 2026-12-01이다. 기여 상위는 weiznich(3,127), sgrif(1,865)다. 열린 이슈와 PR은 202개다.
  - diesel-async의 별도 저장소 `weiznich/diesel_async`는 2026-11-24에 "코드가 diesel 본 저장소로 옮겨졌다"는 공지를 달고 보관됐다. 지금은 `diesel-rs/diesel/diesel_async`에서 개발된다(마지막 커밋 2026-11-27).

  [출처] https://github.com/diesel-rs/diesel/releases/tag/v2.4.0, https://diesel.rs/news/2_4_0_release/, https://github.com/weiznich/diesel_async (README 상단 공지), https://github.com/diesel-rs/diesel/tree/main/diesel_async

## (2) 지원 DB와 비동기

- **sqlx**
  - 지원 DB는 PostgreSQL, MySQL, MariaDB, SQLite다. MSSQL은 0.7부터 빠졌다.
  - 런타임은 tokio, async-std, actix 등을 고를 수 있고 TLS는 native-tls와 rustls 중에서 고른다.
  - Postgres와 MySQL 드라이버는 순수 Rust로, unsafe 코드가 없다. SQLite만 libsqlite3를 쓴다.
  - URL scheme을 보고 런타임에 드라이버를 고르는 `Any` 드라이버(`AnyPool`)가 있다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/README.md
- **SeaORM**
  - DB 지원은 feature로 고른다: `sqlx-postgres`, `sqlx-mysql`, `sqlx-sqlite`, `rusqlite`. 의존성은 `sqlx ^0.9.0`(optional), `sea-query ~1.0.0`이다.
  - 처음부터 async를 목표로 했다. 2.0에는 async 런타임 없이 쓰는 `sea-orm-sync`도 있다.
  - SQL Server는 별도 상용 제품 "SeaORM-X"로 제공한다.

  [출처] https://crates.io/api/v1/crates/sea-orm/2.0.4/dependencies, https://crates.io/api/v1/crates/sea-orm (features 목록), https://github.com/SeaQL/sea-orm/blob/master/README.md ("Synchronous Support", "SQL Server Support" 절), https://www.sea-ql.org/SeaORM/docs/internal-design/diesel/
- **Diesel**
  - 지원 DB는 PostgreSQL, MySQL, MariaDB(2.4부터 별도 백엔드), SQLite다.
  - 본체는 동기다. 동기 연결은 C 클라이언트 라이브러리(libpq, libmysqlclient, libsqlite3)가 빌드할 때와 실행할 때 모두 필요하다. 번들 빌드 feature(`pq-src` 등)도 있다.

  [출처] https://diesel.rs/guides/getting-started, https://crates.io/api/v1/crates/diesel/2.4.0/dependencies
- **diesel-async**
  - Diesel의 IO 트레이트(`RunQueryDsl`, `AsyncConnection` 등)를 async로 대체한다. Diesel을 대체하는 것이 아니라 함께 쓰며, `diesel`에는 백엔드 feature를 켜지 않아도 된다.
  - Postgres는 `AsyncPgConnection`(의존성 `tokio-postgres`), MySQL은 `AsyncMysqlConnection`(`mysql_async`)이다. SQLite는 동기 연결을 감싼 `SyncConnectionWrapper`다.
  - 풀은 `bb8`, `deadpool`, `mobc`, `r2d2` feature로 고른다.

  [출처] https://docs.rs/diesel-async/0.10.0/diesel_async/, https://crates.io/api/v1/crates/diesel-async/0.10.0/dependencies, https://github.com/weiznich/diesel_async (README "Usage")

## (3) 컴파일 타임 검사: 무엇을, 어떻게

### sqlx

- **방식**: `query!`/`query_as!` 매크로가 빌드할 때 개발 DB에 접속한다. 그 DB가 SQL을 prepare 하게 해서 검증하고 정보를 받아 온다. sqlx는 SQL을 직접 파싱하지 않으므로, 개발 DB가 받아 주는 문법(확장이 더한 문법 포함)은 모두 쓸 수 있다. 검증의 깊이는 DB 종류에 따라 다르다.
  [출처] https://github.com/transact-rs/sqlx/blob/main/README.md ("SQLx is not an ORM!", "Compile-time verification")
- **검사하는 것**
  - SQL 문법과 의미(DB가 prepare에 성공하는가)
  - 바인드 인자의 개수와 타입
  - 결과 컬럼의 이름·타입·nullability(익명 레코드 또는 `query_as!`의 구조체로 매핑)
- **Postgres의 nullability 추론**: 원본 표 컬럼의 `NOT NULL` 제약을 보고, `EXPLAIN (VERBOSE, FORMAT JSON)`으로 외부 조인을 찾아 추론한다. 완벽하지 않고, 틀릴 때는 nullable 쪽으로 틀린다.
  [출처] https://github.com/transact-rs/sqlx/blob/main/FAQ.md ("How do the query macros work under the hood?")
- **검사하지 않는 것**
  - 바인드 파라미터의 nullability. 0.9.1에서 문서로 명시했다.
  - 런타임에 조립하는 쿼리(`QueryBuilder`). 문서가 결과 SQL은 검사되지 않는다고 적는다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md (0.9.1, #4345), https://docs.rs/sqlx/0.9.1/sqlx/struct.QueryBuilder.html
- **DB 없이 빌드하기(오프라인 모드)**
  - `cargo sqlx prepare`가 쿼리 메타데이터를 `.sqlx` 디렉터리에 저장한다. 이를 커밋하면 DB 없이 빌드할 수 있다.
  - `cargo sqlx prepare --check`는 캐시가 낡았으면 0이 아닌 코드로 끝난다. CI용이다.
  - `DATABASE_URL`이 있으면 `.sqlx`보다 우선한다. `SQLX_OFFLINE=true`로 오프라인 빌드를 강제한다.
  - 쿼리를 바꿀 때마다 `prepare`를 다시 돌려야 한다. FAQ는 pre-commit 훅을 예로 든다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/sqlx-cli/README.md ("Enable building in offline mode"), https://github.com/transact-rs/sqlx/blob/main/FAQ.md ("How do I compile with the macros without needing a database")
- **비용**: 매크로가 컴파일 때 일을 많이 하므로, README는 `sqlx-macros`를 dev 프로필에서도 `opt-level = 3`으로 빌드하라고 권한다.
  [출처] https://github.com/transact-rs/sqlx/blob/main/README.md
- **0.9의 변경**: 모든 `query*()` 함수가 `impl SqlSafeStr`를 받는다. `&'static str`가 아닌 문자열은 `AssertSqlSafe(...)`로 감싸야 한다. `format!()`으로 SQL을 조립하는 것을 막는 "과속방지턱"이라고 설명한다.
  [출처] https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md (0.9.0, #3723)

### Diesel

- **방식**
  - `schema.rs`의 `diesel::table!` 정의가 기준이다. 이 파일은 `diesel migration run`/`revert` 때 diesel_cli가 자동으로 갱신한다.
  - 쿼리는 Rust DSL로 쓰고, 타입 시스템이 표·컬럼·타입의 일치를 검사한다.
  - Diesel 비교 페이지는 이 방식이 동적 쿼리 일부까지 DB 없이 검사한다고 설명한다.

  [출처] https://diesel.rs/guides/getting-started, https://diesel.rs/compare_diesel.html
- **원시 SQL**: `sql_query`로 쓴다. 문서에 따르면 컴파일러는 결과 타입이 맞는지 확인할 수 없다. 결과 구조체에는 `#[derive(QueryableByName)]`이 필요하다.
  [출처] https://docs.rs/diesel/2.4.0/diesel/fn.sql_query.html
- **Diesel이 스스로 밝힌 한계**
  - CTE와 `FROM` 절의 서브쿼리를 지원하지 않는다.
  - 트레이트가 많아 컴파일 오류를 읽기 어려울 수 있다.
  - DB 동작을 타입 시스템으로 다시 모델링하므로 실제 DB와 어긋날 여지가 있다(저자는 아는 사례가 없다고 적는다).

  [출처] https://diesel.rs/compare_diesel.html

### SeaORM

- **방식**: Entity에서 SeaQuery AST를 거쳐 런타임에 SQL 문자열을 만든다. SQL을 DB와 대조하는 컴파일 타임 검사는 없다 **[추론: SeaORM 문서와 Diesel 비교 페이지 어디에도 DB 대조 검사가 언급되지 않는다]**.
- **2.0 "Strongly-Typed Column"**: 컬럼을 `StringColumn`, `NumericColumn` 같은 타입별 구조체로 감싼다. 문자열 컬럼에 정수를 비교하는 실수를 컴파일 때 잡는다. 새 `#[sea_orm::model]`/`#[sea_orm::compact_model]` 매크로를 쓸 때만 생성된다.
  [출처] https://www.sea-ql.org/blog/2025-11-11-sea-orm-2.0/
- **원시 SQL**: 2.0의 `raw_sql!` 매크로는 `{..ids}`로 배열을 `(?, ?, ?)`로 펼치는 편의 기능이다. 문서에 검증 기능은 언급되지 않는다.
  [출처] https://www.sea-ql.org/SeaORM/docs/basic-crud/raw-sql/

## (4) 마이그레이션

- **sqlx**
  - `sqlx migrate add <name>`은 `migrations/<timestamp>_<name>.sql`을 만든다. 처음에 `-r`을 주면 `.up.sql`/`.down.sql` 쌍이 되고 `sqlx migrate revert`를 쓸 수 있다.
  - `sqlx migrate run`은 DB의 이력과 디렉터리를 비교해 밀린 것을 적용한다.
  - 앱에서는 `sqlx::migrate!()`로 마이그레이션을 바이너리에 넣는다.
  - 0.9의 `sqlx.toml`로 이력 표 이름(`_sqlx_migrations`)을 바꿀 수 있다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/sqlx-cli/README.md, https://github.com/transact-rs/sqlx/blob/main/src/macros/test.md, https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md (0.9.0, #3383)
- **Diesel**
  - `diesel migration generate`는 `up.sql`/`down.sql`을 만든다. `diesel migration run`/`redo`로 적용하고 되돌린다. `schema.rs`는 자동으로 갱신된다.
  - 2.4부터 `RustMigrationSource`로 Rust 마이그레이션을 쓸 수 있고, SQL 마이그레이션과 섞을 수 있다(`CombinedMigrationSource`). DDL용 DSL은 앞으로 넣을 계획이다.
  - 앱 안에서 적용할 때는 `diesel_migrations`를 쓴다. diesel-async에는 `migrations` feature(`AsyncMigrationHarness`)가 있다.

  [출처] https://diesel.rs/guides/getting-started, https://diesel.rs/news/2_4_0_release/, https://docs.rs/diesel-async/0.10.0/diesel_async/
- **SeaORM**
  - `sea-orm-cli migrate init`은 `./migration` 크레이트를 만든다. 각 마이그레이션은 `MigrationTrait`의 `up`/`down`을 `SchemaManager`로 구현한다. SeaQuery 문장으로 쓸 수도 있고 원시 SQL로 쓸 수도 있다.
  - 이력 표는 기본이 `seaql_migrations`이고, 앱 시작 때 `Migrator::up(&db, None)`으로 적용할 수 있다.
  - 2.0의 Entity First 방식(`schema-sync` + `entity-registry` feature)은 엔티티 정의와 DB를 비교해 표, 컬럼, 외래 키, 유니크 키를 만든다. 표나 컬럼은 지우지 않는다. 블로그는 앱이 시작할 때마다 전체 스키마를 조회하므로 프로덕션에는 바람직하지 않을 수 있다고 적는다.

  [출처] https://www.sea-ql.org/SeaORM/docs/migration/setting-up-migration/, https://www.sea-ql.org/blog/2025-10-30-sea-orm-2.0/
- 세 방식 모두 정책(`CREATE POLICY`), `ALTER TABLE ... ENABLE/FORCE ROW LEVEL SECURITY`, 역할 생성 같은 Postgres 전용 DDL은 결국 SQL로 쓴다. sqlx와 Diesel은 원래 SQL 파일이고, SeaORM도 원시 SQL을 허용한다 **[추론]**.

## (5) `jsonb`

- **sqlx**
  - `json` feature를 켜면 Postgres의 `JSON`과 `JSONB`를 `serde_json`으로 다룬다.
  - `sqlx::types::Json<T>`는 `T: Serialize/Deserialize`인 타입을 json/jsonb 컬럼과 짝짓는다.
  - `query!` 매크로에서 타입이 있는 JSON으로 받으려면 `"col: Json<T>"` 같은 타입 오버라이드 문법이 필요하다.
  - jsonb 연산자는 SQL에 그대로 쓴다 **[추론: SQL을 파싱하지 않으므로 DB가 받는 문법은 다 된다]**.

  [출처] https://github.com/transact-rs/sqlx/blob/main/README.md (feature 목록), https://docs.rs/sqlx/0.9.1/sqlx/types/struct.Json.html
- **SeaORM**
  - `Json` 타입은 `serde_json::Value`와 짝지어진다. `column_type = "JsonBinary"`를 주면 `jsonb`로 저장하며, 문서가 "Postgres only"라고 적는다.
  - 직접 만든 구조체로 받으려면 `FromJsonQueryResult`, `Serialize`, `Deserialize`를 derive해야 한다.
  - 쿼리 빌더의 jsonb 연산자는 SeaQuery의 `PgBinOper`에 있다: `Contains`(`@>`), `Contained`(`<@`), `GetJsonField`(`->`), `CastJsonField`(`->>`), `Concatenate`(`||`) 등. 모두 Postgres 확장이다.

  [출처] https://www.sea-ql.org/SeaORM/docs/generate-entity/column-types/, https://docs.rs/sea-query/1.0.2/sea_query/extension/postgres/enum.PgBinOper.html
- **Diesel**
  - `diesel::sql_types::Jsonb`는 `serde_json` feature가 필요하다. docs.rs에 나온 `ToSql`/`FromSql` 구현은 `serde_json::Value` 하나뿐이다.
  - 연산자는 `PgJsonbExpressionMethods`에 있다: `concat`(`||`), `has_key`(`?`), `has_any_key`(`?|`), `has_all_keys`(`?&`), `contains`(`@>`), `is_contained_by`(`<@`), `remove`(`-`), `remove_by_path`(`#-`). 이 트레이트는 `postgres_backend` 전용이다.
  - 직접 만든 구조체로 받으려면 `Value`를 거치거나 `FromSql`/`ToSql`을 직접 구현해야 한다 **[추론]**.

  [출처] https://docs.rs/diesel/2.4.0/diesel/sql_types/struct.Jsonb.html, https://docs.rs/diesel/2.4.0/diesel/expression_methods/trait.PgJsonbExpressionMethods.html

## (6) 동적 쿼리

- **sqlx**
  - `QueryBuilder`의 `push`는 SQL 조각을 이스케이프 없이 붙인다. `push_bind`는 자리표시자를 넣고 값을 따로 바인드한다. 그 밖에 `separated`, `push_values`(대량 INSERT), `build`, `build_query_as`가 있다.
  - 문서는 결과 쿼리가 검사되지 않고 문법은 사용자 책임이라고 적는다.
  - Postgres에서 `IN (...)` 목록은 매크로 안에서 `= ANY($1)`에 배열을 바인드해 해결한다. FAQ는 이것이 Postgres에서 가장 좋은 방법이라고 적는다.

  [출처] https://docs.rs/sqlx/0.9.1/sqlx/struct.QueryBuilder.html, https://github.com/transact-rs/sqlx/blob/main/FAQ.md ("How can I do a SELECT ... WHERE foo IN (...) query?")
- **SeaORM**: `filter`에 `Condition::all()`(AND), `Condition::any()`(OR), `.add()`를 쓰고 중첩할 수 있다. `apply_if(Option<T>, ...)`는 값이 `Some`일 때만 조건을 적용한다.
  [출처] https://www.sea-ql.org/SeaORM/docs/advanced-query/conditional-expression/
- **Diesel**
  - `into_boxed()`는 쿼리를 한 타입으로 묶는다. 그래서 조건에 따라 `filter`를 붙여도 타입이 그대로다.
  - 박싱할 때 백엔드를 정해야 하고, 여러 백엔드에 걸쳐 쓸 수 없다.
  - 컴파일러가 인라인하지 못해 약간의 성능 비용이 있다. `FOR UPDATE` 쿼리는 박싱할 수 없다.

  [출처] https://docs.rs/diesel/2.4.0/diesel/query_dsl/trait.QueryDsl.html#method.into_boxed

## (7) 테스트

- **`#[sqlx::test]`** (`migrate` feature)
  - 테스트 함수가 `PgPool` 등을 인자로 받으면, 테스트마다 새 테스트 DB를 만들어 연결을 넘긴다.
  - `migrations/` 디렉터리가 있으면 자동으로 적용한다. 경로는 `migrations = "..."`로 바꾸고 `false`로 끌 수 있다.
  - SQL 픽스처도 적용할 수 있다.
  - 성공한 테스트의 DB는 지우고, 실패한 테스트의 DB는 디버깅용으로 남긴다.
  - Postgres에서는 테스트 DB를 관리하도록 슈퍼유저 `DATABASE_URL`이 필요하다.
  - 테스트들이 서버의 연결 한도를 함께 쓰므로 병렬도를 조절해야 할 수 있다.

  [출처] https://github.com/transact-rs/sqlx/blob/main/src/macros/test.md (docs.rs의 `sqlx::test` 문서 원문)
- **Diesel**: `Connection::begin_test_transaction`은 절대 커밋하지 않는 트랜잭션을 연다. `test_transaction`은 함수를 실행하고 커밋하지 않는다. diesel-async의 `AsyncConnection`에도 같은 메서드가 있다.
  [출처] https://docs.rs/diesel/2.4.0/diesel/connection/trait.Connection.html, https://docs.rs/diesel-async/0.10.0/diesel_async/trait.AsyncConnection.html
- **SeaORM**
  - `mock` feature의 `MockDatabase`는 데이터가 없다. 결과를 `append_query_results`로 미리 넣고, 실행된 SQL과 값을 `into_transaction_log`로 확인한다. SQL을 실제 DB로 검증한다는 내용은 문서에 없다.
  - SeaORM은 Entity API가 백엔드에 무관하므로 프로덕션은 Postgres, 테스트는 SQLite로 돌릴 수 있다고 내세운다.

  [출처] https://www.sea-ql.org/SeaORM/docs/write-test/mock/, https://www.sea-ql.org/SeaORM/docs/internal-design/diesel/

## (8) 트랜잭션·세션 설정과 PostgreSQL RLS

### PostgreSQL 쪽 사실

- **RLS 기본 동작**: `ALTER TABLE ... ENABLE ROW LEVEL SECURITY`를 하면, 행을 읽거나 바꾸는 모든 일반 접근이 정책의 허락을 받아야 한다. 정책이 없으면 기본 거부다. `TRUNCATE`와 `REFERENCES`는 RLS를 받지 않는다.
- **우회하는 역할**: 슈퍼유저와 `BYPASSRLS` 역할은 늘 우회한다. 표 소유자도 보통 우회하며, `FORCE ROW LEVEL SECURITY`를 해야 정책을 받는다.
- **세션 변수 예시는 이 페이지에 없다**: 이 페이지의 정책 예시는 `current_user` 등을 쓴다. `current_setting()`으로 앱이 넣은 값을 읽는 예시는 없다.

  [출처] https://www.postgresql.org/docs/current/ddl-rowsecurity.html
- **`SET LOCAL`**: 효과가 현재 트랜잭션이 끝날 때까지만 간다. 트랜잭션 블록 밖에서 쓰면 경고만 내고 아무 효과가 없다. 값은 문자열 상수, 식별자, 숫자로 쓴다. 문서에 바인드 파라미터(`$1`) 이야기는 없다.
  [출처] https://www.postgresql.org/docs/current/sql-set.html
- **`set_config(name, value, is_local)`**: `is_local = true`이면 현재 트랜잭션 동안만 적용된다. `SET`에 대응하는 함수이고, 함수라서 값을 바인드 파라미터로 넘길 수 있다 **[추론: 일반 함수 인자이므로]**. `current_setting(name, missing_ok)`은 값을 읽고, `missing_ok = true`이면 없을 때 NULL을 돌려준다.
  [출처] https://www.postgresql.org/docs/current/functions-admin.html
- **사용자 정의 설정 이름**: `app.blog_id`처럼 점이 들어간 두 단어 이름은 이를 정의하는 확장이 없어도 받아 준다(placeholder).
  [출처] https://www.postgresql.org/docs/current/runtime-config-custom.html
- 연결 풀에서 세션 단위 설정(`is_local = false`)을 쓰면, 그 연결을 다음에 빌려 간 요청에 값이 남는다. 트랜잭션 단위(`true`)로 설정하면 커밋·롤백 때 사라지므로 풀과 함께 쓰기에 안전하다 **[추론: 위 두 문서를 이은 결론]**.

### 라이브러리별로 트랜잭션 안에서 설정 한 줄 실행하기

아래 셋 모두 "트랜잭션을 열고 → `SELECT set_config('app.blog_id', $1, true)`를 바인드해 실행하고 → 같은 트랜잭션으로 쿼리한다"를 문서화된 API 조합으로 할 수 있다. 세 문서 모두 이 패턴 자체를 레시피로 싣지는 않는다.

- **sqlx**
  - `Pool::begin`/`Connection::begin`으로 `Transaction`을 열고, 쿼리에 `&mut *tx`를 넘긴다. 커밋하지 않고 drop하면 롤백된다.
  - 0.8.4에서 DB별 트랜잭션 옵션용 `begin_with`가 추가됐다.
  - 풀에는 `after_connect`, `before_acquire`, `after_release` 훅이 있다. 문서의 `after_connect` 예시는 `SET application_name`, `SET search_path`처럼 연결 단위 설정이고, 요청마다 바뀌는 값에 쓰는 예시는 없다.
  - 저장소의 `examples/postgres/multi-tenant`는 RLS가 아니라 **스키마를 나누는** 방식의 예시다.

  [출처] https://docs.rs/sqlx/0.9.1/sqlx/struct.Transaction.html, https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md (0.8.4, #3614), https://docs.rs/sqlx/0.9.1/sqlx/pool/struct.PoolOptions.html, https://github.com/transact-rs/sqlx/tree/main/examples/postgres/multi-tenant
- **SeaORM**
  - `db.transaction(|txn| ...)`이나 `db.begin()`으로 연다. 중첩 트랜잭션은 `SAVEPOINT`로 처리한다. 격리 수준과 접근 모드는 `begin_with_config`로 정하고, `begin_with_options`도 있다.
  - `DatabaseTransaction`은 `ConnectionTrait`를 구현하므로 `execute_raw(Statement::from_sql_and_values(DbBackend::Postgres, sql, values))`처럼 바인드 값이 있는 원시 SQL을 실행할 수 있다.
  - `ConnectOptions`에는 `after_connect`, `map_sqlx_postgres_before_acquire`, `set_schema_search_path` 등이 있다.
  - 2.0의 RBAC는 **표 단위** CRUD 권한을 SeaQuery AST 분석으로 **SeaORM 안에서** 강제한다. DB의 RLS를 쓰지 않고 SQLite에서도 동작한다. 행 단위 필터나 멀티테넌시는 다루지 않는다.

  [출처] https://www.sea-ql.org/SeaORM/docs/advanced-query/transaction/, https://docs.rs/sea-orm/2.0.4/sea_orm/struct.DatabaseTransaction.html, https://docs.rs/sea-orm/2.0.4/sea_orm/struct.Statement.html, https://docs.rs/sea-orm/2.0.4/sea_orm/struct.ConnectOptions.html, https://www.sea-ql.org/blog/2025-09-30-sea-orm-rbac/
- **Diesel / diesel-async**
  - `transaction()`은 클로저가 `Ok`이면 커밋하고 `Err`이면 롤백한다.
  - diesel-async 0.10의 `transaction()`은 `AsyncFnOnce` 클로저를 받는다. 보관된 옛 README(0.7 시절)의 예시는 `.scope_boxed()`가 필요했다.
  - 트랜잭션 안에서 `diesel::sql_query(...).bind::<Text, _>(...)`로 설정을 실행할 수 있다.

  [출처] https://docs.rs/diesel/2.4.0/diesel/connection/trait.Connection.html, https://docs.rs/diesel-async/0.10.0/diesel_async/trait.AsyncConnection.html, https://github.com/weiznich/diesel_async ("Async Transaction Support"), https://docs.rs/diesel/2.4.0/diesel/fn.sql_query.html

---

## (9) 의견: 다른 사람들은 어떻게 보나

아래는 모두 **[의견]**이다. 이해관계가 있는 메인테이너의 자기 평가가 섞여 있으니 그렇게 읽어야 한다. 날짜가 오래된 글은 당시 버전 기준이다.

### 9.1 Rust에서 ORM이냐, SQL이냐

- **sqlx 메인테이너 (README·FAQ)** — SQL 쪽. "SQLx is not an ORM!"이라는 절에서, DSL 대신 평범한 SQL을 받고 DB가 직접 검증하게 하는 것이 설계라고 밝힌다. 그래서 DB 확장 문법도 그대로 쓸 수 있다고 한다. ORM을 원하면 생태계 위키를 보라고 안내한다. FAQ는 sqlx가 SQL을 직접 파싱하지 않는 이유도 설명한다. 그렇게 하려면 DB마다 서버 프론트엔드를 다시 구현하고 계속 유지해야 한다는 것이다.
  [출처] https://github.com/transact-rs/sqlx/blob/main/README.md, https://github.com/transact-rs/sqlx/blob/main/FAQ.md
- **Diesel 메인테이너 ("Compare Diesel" 페이지, 날짜 표기 없음, 2.4 언급)** — 타입 안전한 DSL 쪽.
  - Diesel의 검사가 sqlx보다 훨씬 넓고 튼튼하다고 주장한다.
  - sqlx는 타입 검사에 실행 중인 DB가 필요하고, 매크로는 컴파일 때 정해진 쿼리만 다뤄서 동적 `IN`이나 대량 INSERT가 어렵다고 지적한다.
  - SeaORM의 DSL은 확장 지점이 없어 DB 고유 기능이 빠진다고 본다.
  - async에 대해서는 Postgres·MySQL에서 이득이 생각보다 작고 보통 연결 수 한도가 병목이라는 입장이다. 다만 지연이 크거나 요청 취소가 필요하면 diesel-async를 권한다.
  - Diesel 자신의 단점도 적었다: CTE 미지원, 읽기 어려운 오류, C 라이브러리 의존.

  [출처] https://diesel.rs/compare_diesel.html
- **SeaORM 메인테이너 ("Compare with Diesel", README)** — 동적 ORM 쪽.
  - 처음부터 async를 목표로 했고, 런타임 리플렉션(JSON으로 모델 만들기 등)과 백엔드에 무관한 Entity API를 장점으로 든다.
  - Diesel은 쿼리마다 깊게 중첩된 고유 타입을 만들어 컴파일이 무겁다고 비판한다.
  - README는 트랜잭션 쿼리의 95%를 SeaORM에 맡기고, 나머지 복잡한 경우에만 원시 SQL을 쓰라고 말한다.

  [출처] https://www.sea-ql.org/SeaORM/docs/internal-design/diesel/, https://github.com/SeaQL/sea-orm/blob/master/README.md ("Ergonomic Raw SQL")
- **Luca Palmieri, *Zero To Production in Rust* 샘플 장 (2020-08)** — sqlx를 골랐다.
  - 기준은 셋이었다: 컴파일 타임 안전성, SQL이냐 DSL이냐, async.
  - SQL 지식은 언어·프레임워크와 상관없이 어디서나 쓰이지만, Diesel DSL을 배운 것은 Diesel에서만 쓸모 있다고 판단했다.
  - 당시 Diesel에는 async가 없었다. 지금은 diesel-async가 있다.

  [출처] https://www.lpalmieri.com/posts/2020-08-31-zero-to-production-3-5-html-forms-databases-integration-tests/
- **pretzelhammer, "RESTful API in Sync & Async Rust" (2021-05-11)** — 자신은 SQL을 좋아하고 ORM을 싫어한다고 먼저 밝힌다. SQL 자체가 이미 훌륭한 추상화이고, SQL 위에 얹은 ORM은 대개 힘이 약하고 새는(leaky) API가 된다고 본다. 당시 Diesel 1.4는 "ORM"보다 쿼리 빌더라고 부르는 편이 맞다고 평했다. Diesel 1.4와 sqlx 0.4 기준의 글이다.
  [출처] https://github.com/pretzelhammer/rust-blog/blob/master/posts/restful-api-in-sync-and-async-rust.md ("Diesel vs sqlx")
- **Martin Fowler, "OrmHate" (2012-05-08)** — ORM을 옹호하는 쪽. 객체-관계 매핑은 원래 어려운 문제이고, ORM이 매핑 문제의 80~90%를 처리한다고 본다. 나머지는 관계형 DB를 아는 사람이 SQL로 다뤄야 한다. 자체 프레임워크를 만들기보다 기존 ORM을 쓰라고 권하고, 비판자들이 ORM을 너무 박하게 본다고 한다. 언어 일반에 대한 글이다.
  [출처] https://martinfowler.com/bliki/OrmHate.html
- **Markus Winand, Use The Index, Luke (2013-04-23)** — ORM을 쓰되 SQL을 알라는 쪽. ORM이 흔히 일으키는 성능 문제로 N+1 쿼리와 "모든 컬럼 선택"(인덱스만으로 답하는 스캔을 막는다)을 꼽는다. ORM 자체보다 문서와 문화의 문제라고 본다.
  [출처] https://use-the-index-luke.com/blog/2013-04/the-two-top-performance-problems-caused-by-ORM-tools
- **brandur, "sqlc" (2021-09-08, Go)** — 중간 지대. ORM 대신 SQL 파일을 쓰고 타입이 있는 코드를 생성하는 방식(sqlc)을 택했다. 잘못된 SQL은 컴파일되지 않지만 논리 버그는 못 막는다는 평가다. 생각하는 자리는 sqlx 매크로와 비슷하다 **[추론]**.
  [출처] https://brandur.org/sqlc
- **Mark Seemann (2026-08-13)** — ORM의 주된 장점은 보일러플레이트를 줄이는 것인데, LLM이 매개변수화된 SQL과 접근 코드를 써 주는 지금은 그 장점이 작아진다고 본다. 댓글에서는 단순 CRUD에는 ORM이 낫다는 반론과, 마이크로 ORM이 낫다는 의견이 나왔다.
  [출처] https://blog.ploeh.dk/2026/08/13/why-use-orms-if-llms-write-code

### 9.2 ORM이 DB 종속을 실제로 줄이나

"DB에 덜 의존한다"는 말은 두 가지로 읽힌다. (a) **DB 엔진**(Postgres)에 덜 묶이는 것, (b) **접근 라이브러리**에 덜 묶이는 것. 의견들은 대체로 ORM이 (a)를 일부 줄이는 대신 (b)를 늘린다는 쪽으로 갈린다 **[추론: 아래 의견들을 종합한 정리]**.

- **줄여 준다**
  - SeaORM 메인테이너: Entity API는 백엔드에 무관한 겉면이라 컴파일할 때 백엔드를 정하지 않아도 된다. 프로덕션은 Postgres, 테스트는 SQLite로 돌릴 수 있다.
    [출처] https://www.sea-ql.org/SeaORM/docs/internal-design/diesel/
  - The Twelve-Factor App: 어댑터는 새 백엔드로 옮기는 일을 비교적 덜 고통스럽게 하므로 여전히 쓸모 있다고 인정한다. 바로 뒤에 아래 반론을 단다.
    [출처] https://12factor.net/dev-prod-parity
  - 사실로 덧붙이면, 다중 DB 장치는 ORM만의 것이 아니다. Diesel은 `#[derive(MultiConnection)]`(2.4부터 async 포함), sqlx는 `Any` 드라이버를 제공한다(2절 출처).
- **별로 못 줄인다**
  - The Twelve-Factor App: 어댑터가 이론상 차이를 숨겨도 작은 비호환이 생겨, 개발·스테이징에서 통과한 코드가 프로덕션에서 실패한다. 그래서 모든 환경에 같은 종류, 같은 버전의 백엔드를 쓰라고 권한다. 로컬 SQLite와 프로덕션 Postgres 조합을 직접 예로 든다.
    [출처] https://12factor.net/dev-prod-parity
  - Adam Conrad, Microsoft 블로그 (2007-06-11): Rails 광고의 "DB 바꾸기는 설정 한 줄" 주장에 대한 글이다. 큰 앱에서 백엔드를 바꾸는 일은 연결 정보 교체가 아니라고 본다. DB마다 의미, 데이터 타입, 미지원 기능이 다르고 성능 특성도 달라, 테스트와 튜닝과 코드 변경이 따른다는 것이다. 앱과 저장소의 경계는 ORM으로 감싸더라도 드러나 있어야 한다고 주장한다.
    [출처] https://learn.microsoft.com/en-us/archive/blogs/aconrad/orms-and-changing-data-stores
  - Fernando Borretti, "Sketch of a Post-ORM" (2023-06-02): 진지한 DB 도구에서 이식성은 대개 반(反)기능이라고 본다. 이식성을 앞세우면 최소공통분모 인터페이스가 되어 성능과 DB 고유 기능을 잃는다는 것이다. Postgres와 MySQL의 차이를 C와 C++의 차이에 빗대며, 자신은 "DB 접근 도구"가 아니라 "Postgres 접근 도구"를 원한다고 쓴다.
    [출처] https://borretti.me/article/sketch-post-orm
  - brandur (2021): DB에 무관한 인터페이스는 최소공통분모만 지원해 Postgres 고유 기능을 쓸 수 없다고 지적한다.
    [출처] https://brandur.org/sqlc
  - Luca Palmieri (2020): (b)의 관점이다. SQL 지식은 어디서나 쓰이지만 DSL 지식은 그 라이브러리에서만 쓰인다.
    [출처] 9.1의 Zero To Production 링크
  - Diesel 메인테이너: SeaORM DSL에는 확장 지점이 없다. 그래서 DB 고유 기능이 필요하면 원시 SQL로 내려가야 하고, 그 부분은 결국 특정 DB에 묶인다 **[추론: 비교 페이지의 지적을 종속 관점으로 옮긴 것]**.
    [출처] https://diesel.rs/compare_diesel.html

---

## (10) Ferry에 비추어 본 트레이드오프 (결정하지 않음)

전제는 이렇다. 서버는 axum 바이너리 하나이고 Postgres 전용이다(ADR 0014). 본문은 `jsonb`다(ADR 0015). 모든 표에 블로그 ID가 있고, 막는 장치는 저장소 계층이나 RLS로 할 예정이다(ADR 0017). 오픈소스와 셀프호스트를 생각하고, 소유자는 Rust를 배우는 중이다(ADR 0011, 0016). 아래 항목은 별도 표시가 없으면 **[추론]**이다.

- **"ORM이 DB 의존을 줄인다"는 이점은 Ferry에서 거의 쓰이지 않는다.**
  - `jsonb` 컬럼 타입부터 Postgres 전용이다(SeaORM 문서가 직접 "Postgres only"라고 쓴다). 여기에 RLS 정책, `FORCE ROW LEVEL SECURITY`, `set_config`/`current_setting`까지 쓰는 순간, 어느 라이브러리를 고르든 스키마와 마이그레이션은 Postgres에 묶인다.
  - ORM이 줄여 주는 것은 평범한 CRUD 쿼리를 옮길 때 고칠 양 정도다. 그 대가로 그 ORM의 API와 버전에 묶인다. SeaORM 2.0은 breaking change가 있는 큰 개편이었고, sqlx 0.9에도 breaking change가 있었다.
- **`jsonb` 본문**: 셋 다 저장하고 읽는 데 문제가 없다. 서버가 JSON을 통째로 읽어 IR로 바꾸는 쓰임(ADR 0014)이라면 jsonb 연산자를 쿼리에 쓸 일이 적어 차이도 작다. 본문 안을 검색하거나 부분 갱신하게 되면 sqlx는 그냥 SQL로, Diesel과 SeaORM은 Postgres 전용 확장으로 쓴다. 어느 쪽이든 Postgres 전용 코드가 된다.
- **블로그 ID 격리**
  - **RLS를 쓰면**: 저장소 계층에 "트랜잭션 열기 → `set_config('app.blog_id', $1, true)` → 쿼리 → 커밋" 경로를 한 번 만들고 모든 접근을 그리로 보내야 한다. 셋 다 이 경로를 만들 수 있고, 셋 다 기본으로 주지는 않는다. 앱이 접속하는 DB 역할이 표 소유자이거나 슈퍼유저면 RLS가 적용되지 않는다(8절). 그래서 마이그레이션 역할과 앱 역할을 나누거나 `FORCE`를 써야 한다.
  - **RLS 없이 저장소 계층으로만 막으면**: Diesel이나 SeaORM은 쿼리가 Rust 값이라 "블로그 ID 필터를 붙인 쿼리만 받는" 함수를 타입으로 강제하기가 비교적 쉽다. sqlx는 SQL 문자열마다 `WHERE blog_id = $1`을 직접 써야 하고, 매크로는 그 조건이 빠졌는지 검사하지 않는다. RLS가 있으면 이 실수의 비용이 크게 줄어든다.
  - **RLS 정책 자체를 테스트하려면** 실제 Postgres가 필요하다. `#[sqlx::test]`(테스트마다 새 DB, 마이그레이션 자동 적용)나 Diesel의 테스트 트랜잭션은 실제 Postgres에서 돈다. SeaORM의 `MockDatabase`는 SQL 문자열만 기록하고, SQLite 대체 테스트에는 RLS와 jsonb가 없다. 12-Factor의 경고가 그대로 들어맞는 지점이다.
- **단일 바이너리·셀프호스트**: sqlx(그리고 그 위의 SeaORM)와 diesel-async의 Postgres 경로는 순수 Rust 드라이버라 실행 환경에 libpq가 없어도 된다. 동기 Diesel과 diesel_cli는 libpq가 필요하다(번들 빌드 가능). Diesel을 고르면 서버는 diesel-async로 쓰고, 마이그레이션은 `diesel_migrations`나 diesel-async의 `migrations` feature로 바이너리 안에서 돌리는 구성이 된다.
- **오픈소스 기여자 경험**: sqlx 매크로를 쓰면 기여자도 빌드하려면 Postgres가 있거나 커밋된 `.sqlx`가 최신이어야 한다. 그래서 `cargo sqlx prepare --check`를 CI에 넣는 습관이 필요하다. Diesel은 `schema.rs`를 커밋하면 DB 없이 빌드된다. SeaORM은 빌드에 DB가 필요 없다.
- **Rust를 배우는 소유자**
  - sqlx: SQL을 그대로 쓰므로 새로 배울 것이 Rust 쪽(async, 소유권, 매크로)에 몰린다. SQL 지식은 다른 곳에서도 쓰인다는 것이 Palmieri의 논거다. 대신 빌드할 때 DB나 캐시가 필요하다는 운영상의 개념이 하나 는다.
  - Diesel: 트레이트가 많은 타입 오류를 마주하게 된다. 이는 Diesel 스스로 밝힌 단점이다. 대신 컴파일러가 가장 많이 잡아 준다.
  - SeaORM: Entity, ActiveModel, Relation, 매크로 같은 ORM 개념을 배워야 한다. 대신 CRUD 코드가 가장 짧다는 것이 메인테이너의 주장이다. 막히면 `raw_sql!`, `execute_raw`, `get_postgres_connection_pool()`로 sqlx 수준까지 내려갈 수 있다. "SeaORM + 필요한 곳만 sqlx"라는 혼합도 가능하다.
- **MSRV**: sqlx 0.9와 sea-orm 2.0은 Rust 1.94, diesel 2.4는 1.88이 필요하다. Ferry는 edition 2024이므로 툴체인이 1.94 이상인지 확인하면 된다(이 조사에서는 확인하지 않았다).

결정할 때 남는 질문:

1. 블로그 ID 격리를 RLS로 할 것인가, 저장소 계층으로만 할 것인가, 둘 다 할 것인가? 답에 따라 "쿼리가 Rust 값인 것"의 가치가 달라진다.
2. 동적 쿼리(목록 필터, 정렬, 검색)가 얼마나 많을까? 많으면 sqlx는 검사되지 않는 `QueryBuilder` 비중이 커진다.
3. 빌드에 DB나 `.sqlx` 캐시가 필요한 것을 오픈소스 기여 흐름에서 받아들일 수 있나?

## 확인하지 못한 것

- **SeaORM-X(SQL Server)의 2.0 지원 상태.** README는 "현재 SeaORM 1.0 기반"이라고 쓰고, 같은 README의 블로그 목록에는 "SeaORM 2.0 with SQL Server Support"(2026-02-25)가 있다. 서로 어긋난다. **[미확인]**
- **sqlx 0.9.0의 날짜.** CHANGELOG는 2026-05-06, crates.io는 2026-05-21이다. 이 문서는 crates.io를 따랐다.
- **Diesel 2.4 발표 글의 게시일.** 페이지에 날짜가 없다. GitHub 릴리스는 2026-11-13이다.
- **세 라이브러리의 RLS 레시피.** 세 프로젝트 모두 `set_config`/`SET LOCAL`로 RLS를 쓰는 공식 레시피를 문서에 싣지 않았다(찾지 못했다). 8절의 사용법은 문서화된 API를 이어 붙인 것이다.
- **Diesel 비교 페이지의 성능 주장**(큰 결과 집합에 강하다, 파이프라이닝은 diesel-async와 tokio-postgres만 지원한다). Diesel 팀이 유지하는 벤치마크가 근거이고, 이 조사에서 따로 검증하지 않았다.
- **GitHub "열린 이슈" 수.** GitHub API의 `open_issues_count`는 PR을 포함한다. 프로젝트마다 이슈를 운영하는 방식이 달라 직접 비교하기에는 약한 지표다.
