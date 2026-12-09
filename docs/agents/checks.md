# 검사

Ferry의 검사는 모두 `scripts/check.sh` 하나로 돌린다. 검사 명령을 손으로 다시 짜지 않는다. 명령을 바꾸거나 더할 때도 이 파일만 고친다.

## 돌리는 법

```bash
scripts/check.sh
```

```bash
scripts/check.sh quick
```

```bash
scripts/check.sh clippy e2e
```

인자가 없으면 모든 검사를 차례로 돌리고, 처음 실패한 검사에서 멈춘다. `quick`은 빠른 묶음(`fmt`, `comments`, `typecheck`)이다. 검사 이름을 적으면 그것만 적은 차례대로 돌린다.

| 이름 | 하는 일 | DB |
| --- | --- | --- |
| `fmt` | `cargo fmt --all --check` | |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` | |
| `test` | `cargo test --workspace`. `#[sqlx::test]`가 `DATABASE_URL` 서버에 테스트마다 DB를 만든다 | 필요 |
| `sqlx` | `DATABASE_URL`의 DB를 만들고 마이그레이션한 뒤 `cargo sqlx prepare --workspace --check` | 필요 |
| `typecheck` | `pnpm -C frontend typecheck` (`tsc -b`) | |
| `types` | `pnpm -C frontend types:check`: ts-rs로 다시 만든 타입이 커밋한 것과 같은지 | |
| `public-css` | `pnpm -C frontend public-css:check`: 공개 페이지 CSS가 최신인지 | |
| `comments` | 주석 금지 린트(아래)와 그 규칙의 테스트 | |
| `e2e` | `pnpm -C frontend e2e` (Playwright). `docker compose -p ferry`의 `db`에 새 DB를 만든다 | 필요 |

Rust는 커밋한 `.sqlx` 캐시로 컴파일한다(`SQLX_OFFLINE=true`, ADR 0019). 그래서 마이그레이션하지 않은 DB로도 `clippy`와 `test`가 컴파일된다. 쿼리를 고쳤으면 `cargo sqlx prepare --workspace`로 캐시를 다시 만들어 커밋한다. 캐시가 DB와 맞는지는 `sqlx` 검사가 본다. `test`와 `sqlx`는 `DATABASE_URL`의 DB가 없으면 먼저 만든다.

`typecheck`를 `e2e`보다 먼저 돌린다. Playwright의 webServer가 관리 화면을 빌드하다 tsc 오류로 멈추면, 오류가 webServer 실패 안에 묻혀 보이지 않는다.

## 필요한 것

- DB: `docker compose -p ferry up -d`. 이 컴퓨터의 5432를 다른 것이 쓰면 `FERRY_DB_PORT=5433 docker compose -p ferry up -d`로 띄우고, 검사도 `FERRY_DB_PORT=5433 scripts/check.sh`로 부른다.
- `DATABASE_URL`: 주지 않으면 `postgres://ferry:ferry@localhost:$FERRY_DB_PORT/ferry`다. 워크트리마다 DB를 나누려면 `DATABASE_URL`에 다른 DB 이름을 준다. `sqlx` 검사가 그 DB를 만든다.
- sqlx-cli 0.9.1: `cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features postgres,rustls`. `sqlx prepare`가 아니라 `cargo sqlx prepare`로 부른다.
- Playwright의 Chromium: `pnpm -C frontend exec playwright install chromium`
- `frontend/node_modules`가 없으면 `check.sh`가 먼저 `pnpm -C frontend install --frozen-lockfile`을 돌린다.

## E2E

- `e2e` 검사(`pnpm -C frontend e2e`)는 실행마다 서버 포트와 새 DB를 따로 정한다. 주지 않으면 41000~48999의 무작위 포트와 `ferry_e2e_<포트>` DB를 쓰므로, 여러 워크트리가 동시에 돌려도 부딪히지 않는다. 끝나면 그 DB를 지운다.
- 값을 정하려면 `FERRY_E2E_PORT=40017 FERRY_E2E_DB=ferry_e2e_t17 scripts/check.sh e2e`처럼 준다. Docker DB의 바깥 포트가 5432가 아니면 `FERRY_DB_PORT`를 준다.
- E2E의 짜임과 짤 때의 함정은 `docs/design/testing.md`에 있다.

## 커밋 전 훅

`.githooks/pre-commit`이 커밋마다 `scripts/check.sh quick`을 돌린다. 저장소를 받은 뒤 한 번 켠다.

```bash
git config core.hooksPath .githooks
```

이 설정은 저장소의 모든 워크트리에 걸린다. 훅은 스테이지한 것이 아니라 작업 폴더의 파일을 본다. 나머지 검사는 CI가 돌린다.

## CI

`.github/workflows/ci.yml`이 PR과 `main` push마다 `scripts/check.sh`(모든 검사)를 돌린다.

- DB는 로컬과 같게 `docker compose -p ferry up -d --wait`로 띄운다. E2E의 `start-server.sh`와 `teardown.ts`가 `docker compose -p ferry exec`로 DB를 만들고 지우기 때문이다.
- E2E 포트는 CI에서 4100으로 고정한다. 무작위로 고르는 41000~48999는 리눅스의 임시 포트 범위(32768~60999)와 겹쳐서, 서버의 DB 연결 같은 바깥 연결이 쓰던 포트를 고르면 서버가 `Address already in use`로 뜨지 못한다. macOS의 임시 포트 범위는 49152~65535라 로컬은 무작위로 둔다.
- Rust 툴체인은 CI에서 로컬과 같은 1.97.1로 고정한다. 새 stable의 clippy 린트가 CI에서만 실패하지 않게 하려는 것이다. 로컬 Rust를 올리면 `ci.yml`의 버전도 같이 올린다.

## 주석 금지

Ferry 코드에는 주석을 두지 않는다. 쓸모없는 주석만 골라 막는 일은 린트로 할 수 없으므로, 린트는 모든 주석을 막는다. 코드에 없는 정보(왜 이렇게 했는지, 함정)는 다음 가운데 맞는 곳에 둔다.

- 이름: 변수, 함수, 상수, 타입
- 테스트 이름: 동작과 함정은 테스트가 말하게 한다
- `docs/design/`의 설계 메모, `docs/adr/`의 ADR
- 커밋 메시지
- Rust 린트를 끌 때는 `#[expect(lint, reason = "…")]`의 `reason`

| 언어 | 막는 것 | 검사 |
| --- | --- | --- |
| Rust | `//`, `///`, `//!`, `/* */` | `cargo xtask no-comments` (`ra-ap-rustc_lexer`) |
| TS, TSX, JS (`frontend/`) | `//`, `/* */`, JSDoc, JSX의 `{/* */}` | `pnpm -C frontend lint` (oxlint와 `frontend/lint/ferry.js`) |
| CSS | `/* */` | `cargo xtask no-comments` |
| HTML, askama 템플릿 | `{# #}`, `<!-- -->` | `cargo xtask no-comments` |
| SQL | `--`, `/* */` | `cargo xtask no-comments` |

검사하지 않는 것:

- 생성물: `frontend/src/api/types/`(ts-rs), `server/static/`(공개 페이지 CSS 빌드 결과), `.sqlx/`
- 받은 그대로 두는 글꼴 배포 파일: `server/fonts/`. 배포처의 CSS에 주석이 있다.
- 이미 합친 마이그레이션: 고치면 sqlx 체크섬이 바뀐다. 목록은 `xtask/src/comments.rs`의 `MERGED_MIGRATIONS`다. 새로 더하는 마이그레이션은 검사한다.
- TS의 지시 주석: `// @ts-expect-error`, `eslint-disable…`, `eslint-enable…`, `/// <reference …>`
- Rust 파일 첫 줄의 `#!`
- 설정 파일과 셸 스크립트: toml, yml, json, sh

빈틈: 템플릿 안 `<script>`, `<style>` 속의 JS·CSS 주석과, Rust 문자열 속 SQL 주석은 보지 않는다. 지금은 둘 다 없다.

TS 린트가 ESLint가 아니라 oxlint인 까닭: 관리 화면은 TypeScript 7.0을 쓰는데, typescript-eslint 8.x는 아직 `typescript <6.1`만 받는다. oxlint는 TypeScript 패키지 없이 TS와 TSX를 파싱하고 ESLint와 같은 규칙 API(`context.sourceCode.getAllComments()`)를 받는다. typescript-eslint가 TypeScript 7을 받게 되면 같은 규칙 파일을 ESLint로 옮길 수 있다.

## 검사 더하기

`scripts/check.sh`에 `check_<이름>` 함수를 더하고, `all`에 이름을 넣는다(빠르면 `quick`에도). 커밋 전 훅과 CI는 `check.sh`를 부르므로 따로 고치지 않는다. Rust로 짜는 저장소 검사는 `xtask`의 하위 명령으로, 관리 화면 코드의 규칙은 `frontend/lint/ferry.js`에 더한다.
