//! 로그인 실패 제한: 같은 IP에서 15분 안에 5번 틀리면 그 IP는 15분 동안 로그인할 수 없다.

mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use support::*;

const WRONG: &str = "틀린 비밀번호";

/// 이 IP에서 틀린 비밀번호로 n번 로그인한다. 모두 401이어야 한다.
async fn fail(h: &Harness, ip: [u8; 4], n: usize) {
    for i in 1..=n {
        let reply = h
            .post("/api/session")
            .ip(ip)
            .json(json!({ "password": WRONG }))
            .await;
        assert_eq!(
            reply.status,
            StatusCode::UNAUTHORIZED,
            "{i}번째: {}",
            reply.text()
        );
    }
}

async fn log_in_from(h: &Harness, ip: [u8; 4]) -> Reply {
    h.post("/api/session")
        .ip(ip)
        .json(json!({ "password": PASSWORD }))
        .await
}

#[sqlx::test]
async fn 같은_ip에서_5번_틀리면_맞는_비밀번호도_받지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let ip = [10, 0, 0, 1];

    fail(&h, ip, 5).await;
    let reply = log_in_from(&h, ip).await;

    assert_eq!(
        reply.status,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "too_many_attempts");
    assert!(reply.session().is_none(), "세션 쿠키를 주지 않는다");
}

#[sqlx::test]
async fn 막힌_ip는_15분이_지나면_다시_로그인한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let ip = [10, 0, 0, 1];
    fail(&h, ip, 5).await;

    h.clock.advance(TimeDelta::minutes(14));
    let still_blocked = log_in_from(&h, ip).await;
    h.clock.advance(TimeDelta::minutes(1));
    let unblocked = log_in_from(&h, ip).await;

    assert_eq!(still_blocked.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(unblocked.status, StatusCode::OK, "{}", unblocked.text());
}

#[sqlx::test]
async fn 한_ip가_막혀도_다른_ip는_로그인한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    fail(&h, [10, 0, 0, 1], 5).await;

    let reply = log_in_from(&h, [10, 0, 0, 2]).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
}

#[sqlx::test]
async fn 한꺼번에_보낸_시도도_5번까지만_비밀번호를_확인한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let mut guesses = tokio::task::JoinSet::new();
    for _ in 0..10 {
        guesses.spawn(
            h.post("/api/session")
                .json(json!({ "password": WRONG }))
                .send(),
        );
    }

    let mut statuses = Vec::new();
    while let Some(reply) = guesses.join_next().await {
        statuses.push(reply.unwrap().status);
    }

    let checked = statuses
        .iter()
        .filter(|&&s| s == StatusCode::UNAUTHORIZED)
        .count();
    let refused = statuses
        .iter()
        .filter(|&&s| s == StatusCode::TOO_MANY_REQUESTS)
        .count();
    assert_eq!((checked, refused), (5, 5), "{statuses:?}");
}

#[sqlx::test]
async fn 틀린_때가_15분보다_벌어져_있으면_막지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let ip = [10, 0, 0, 1];
    fail(&h, ip, 4).await;

    h.clock.advance(TimeDelta::minutes(15));
    fail(&h, ip, 1).await;
    let reply = log_in_from(&h, ip).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
}
