//! 세션: 30일 유지와 연장, 모든 기기 로그아웃, 비밀번호를 바꾸고 다시 띄우기.

mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use support::*;

const THIRTY_DAYS: cookie::time::Duration = cookie::time::Duration::days(30);

#[sqlx::test]
async fn 로그인하면_세션_쿠키가_30일_동안_남는다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h
        .post("/api/session")
        .json(json!({ "password": PASSWORD }))
        .await;

    let cookie = reply.cookie(SESSION_COOKIE).expect("세션 쿠키");
    assert_eq!(cookie.max_age(), Some(THIRTY_DAYS));
}

#[sqlx::test]
async fn 쓰지_않은_세션은_30일_뒤_끝난다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.clock.advance(TimeDelta::days(30));
    let reply = h.get("/api/me").session(&owner).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.error_code(), "unauthorized");
}

#[sqlx::test]
async fn 로그인된_요청이_오면_세션이_그때부터_30일로_늘어난다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.clock.advance(TimeDelta::days(20));
    assert_eq!(h.get("/api/me").session(&owner).await.status, StatusCode::OK);
    h.clock.advance(TimeDelta::days(29));
    assert_eq!(
        h.get("/api/me").session(&owner).await.status,
        StatusCode::OK,
        "로그인한 지 49일, 마지막 요청에서 29일"
    );
    h.clock.advance(TimeDelta::days(30));
    assert_eq!(
        h.get("/api/me").session(&owner).await.status,
        StatusCode::UNAUTHORIZED,
        "마지막 요청에서 30일"
    );
}

#[sqlx::test]
async fn 세션이_늘어나면_같은_세션_쿠키를_30일로_다시_준다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.clock.advance(TimeDelta::days(2));
    let reply = h.get("/api/me").session(&owner).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.session(), Some(owner), "토큰은 그대로다");
    let cookie = reply.cookie(SESSION_COOKIE).unwrap();
    assert_eq!(cookie.max_age(), Some(THIRTY_DAYS));
    assert_eq!(cookie.http_only(), Some(true));
    assert_eq!(cookie.path(), Some("/"));
}

#[sqlx::test]
async fn 세션은_하루에_한_번까지만_늘리고_그때만_쿠키를_다시_준다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.clock.advance(TimeDelta::hours(23));
    let same_day = h.get("/api/me").session(&owner).await;
    h.clock.advance(TimeDelta::hours(2));
    let next_day = h.get("/api/me").session(&owner).await;

    assert_eq!(same_day.status, StatusCode::OK);
    assert!(same_day.cookie(SESSION_COOKIE).is_none(), "하루가 안 지났다");
    assert_eq!(next_day.session(), Some(owner));
}

#[sqlx::test]
async fn 세션을_늘릴_때_로그아웃하면_쿠키를_지우기만_한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.clock.advance(TimeDelta::days(2));
    let reply = h.delete("/api/session").session(&owner).await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let cookies: Vec<_> = reply.headers.get_all("set-cookie").iter().collect();
    assert_eq!(cookies.len(), 1, "{cookies:?}");
    assert_eq!(reply.cookie(SESSION_COOKIE).unwrap().value(), "");
}
