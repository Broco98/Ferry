//! 모든 `/api`에 걸리는 규칙: `X-Ferry` 헤더, 오류 형식.

mod support;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use support::*;

#[sqlx::test]
async fn x_ferry_헤더가_없는_쓰기_요청은_거절한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let log_in = h
        .post("/api/session")
        .json(json!({ "password": PASSWORD }))
        .without_ferry_header()
        .await;
    let log_out = h
        .delete("/api/session")
        .session(&owner)
        .without_ferry_header()
        .await;

    for reply in [&log_in, &log_out] {
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.text());
        assert_eq!(reply.error_code(), "unauthorized");
    }
    assert!(log_in.session().is_none(), "세션 쿠키를 주지 않는다");
    assert_eq!(
        h.get("/api/me").session(&owner).await.status,
        StatusCode::OK,
        "로그아웃되지 않았다"
    );
}

#[sqlx::test]
async fn 없는_api는_오류_형식의_404로_답한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h.get("/api/no-such-thing").session(&owner).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.error_code(), "not_found");
}

#[sqlx::test]
async fn 읽을_수_없는_본문은_validation으로_거절한다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let broken = h
        .post("/api/session")
        .body("application/json", "{\"password\":")
        .await;
    let wrong_shape = h
        .post("/api/session")
        .json(json!({ "pw": PASSWORD }))
        .await;

    for reply in [broken, wrong_shape] {
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.text());
        assert_eq!(reply.error_code(), "validation");
    }
}

#[sqlx::test]
async fn 읽기_요청에는_x_ferry_헤더가_없어도_된다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h.get("/api/me").session(&owner).await;

    assert_eq!(reply.status, StatusCode::OK);
}
