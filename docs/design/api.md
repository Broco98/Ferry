# 서버의 짜임과 API

## 계층

- 계층은 한 방향이다: `routes`(HTTP) → `services`(규칙) → `repositories`(SQL). axum은 `routes`에서만 쓰고, `services`에는 axum도 SQL도 두지 않는다. SQL은 `repositories` 밖에 두지 않는다(ADR 0019).
- 그래서 오류 코드마다의 HTTP 상태는 `routes::error`에 있고, `crate::error`는 axum을 모른다. 저장소의 `sqlx::Error`는 `?`로 `internal`이 된다.
- 블로그 ID로 거르는 장치는 ADR 0021에 있다.

## 저장소 함수의 모양

- 쿼리 하나만 부르는 함수는 `db: impl PgExecutor<'_>`로 받아, `&PgPool`과 트랜잭션(`&mut *tx`)을 둘 다 받는다.
- `impl PgExecutor`는 쿼리 하나에 넘기면 소비된다. 그래서 쿼리 여럿을 부르는 함수(`images::set_uses`)는 `&mut PgConnection`으로 받는다.

## 오류 응답

- 오류의 `message`는 개발자가 읽는 짧은 설명이다. 관리 화면은 화면 문구를 `code`로 `frontend/src/i18n/ko.ts`의 `error`에서 고른다.
- 핸들러는 axum의 `Json`, `Path`, `Query` 대신 `routes::{json, path, query}`의 같은 이름 추출기를 쓴다. 그래야 읽지 못한 값도 우리 오류 형식으로 답한다.
- `Path`는 읽지 못한 ID(UUID가 아닌 것)를 `not_found`로 답한다. 그런 ID를 가진 것은 없기 때문이다.
- 공개 페이지의 `PageError::Internal`은 `ApiError::internal`을 거쳐 만든다. `ApiError::internal`이 만들 때 원인을 로그에 남기므로, `PageError::Internal`을 직접 만들면 로그가 빠진다.

## 설정 읽기

- 이미 있는 환경 변수가 `.env`보다 먼저다. `.env`는 지금 폴더에서 찾고, 없으면 위 폴더로 올라가며 찾는다.
- dotenvy의 줄 읽기 오류는 줄 번호 없이 그 줄을 값까지 담는다. 비밀번호 줄일 수 있으므로 그대로 내지 않고 위치와 키만 알린다. 줄 번호는 읽은 설정 줄 수로 세므로, 따옴표 안에서 줄을 바꾼 값이 앞에 있으면 어긋난다.

## 관리 화면이 API를 부르는 법

- 관리 화면은 서버 API를 `frontend/src/api/client.ts`의 `api()`로만 부른다. 요청·응답 타입은 ts-rs가 만든 `frontend/src/api/types/`에서 가져오고 손으로 쓰지 않는다.
- FormData 본문(그림 올리기)에는 Content-Type을 넣지 않는다. 브라우저가 multipart boundary와 함께 넣는다.
- 관리 화면은 `/admin/` 아래에서 나온다. 그래서 앱은 API를 `/api/…` 절대 경로로 부른다. 상대 경로로 부르면 `/admin/api/…`가 된다.
- 개발할 때는 Vite 개발 서버의 `http://localhost:5173/admin/`을 연다. Vite가 `/api`와 `/media`를 Rust 서버(`FERRY_SERVER`, 기본 `http://127.0.0.1:3000`)로 넘기므로 세션 쿠키가 같은 출처로 오간다. `.env`의 `FERRY_LISTEN`을 바꾸면 `FERRY_SERVER`도 맞춘다.
