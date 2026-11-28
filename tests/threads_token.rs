//! Threads 토큰 갱신 규칙: 발급(또는 마지막 갱신) 뒤 24시간이 지났고 아직 만료 전이면 갱신한다.
//! 이미 만료됐으면 `ferry connect threads`를 다시 하라고 안내한다. 시계는 고정이다.

mod support;

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta};
use ferry::{clock::Clock, core::Error, secrets::SecretKey};
use support::{Harness, fixture, threads};

async fn refresh_requests(h: &Harness) -> Vec<wiremock::Request> {
    h.threads
        .requests()
        .await
        .into_iter()
        .filter(|r| r.url.path() == "/refresh_access_token")
        .collect()
}

fn kept(h: &Harness) -> serde_json::Value {
    serde_json::from_str(&h.secrets.value(SecretKey::Threads).unwrap()).unwrap()
}

#[tokio::test]
async fn threads_token_is_not_renewed_before_24_hours_have_passed() {
    let h = Harness::new().await;
    threads::connect(&h).await;
    let connected_at = h.clock.now();
    threads::refresh_token(
        &h.threads.server,
        200,
        fixture("threads/refreshed_token.json"),
    )
    .await;

    h.clock
        .advance(TimeDelta::hours(24) - TimeDelta::minutes(1));
    let token = h.ferry().threads_token().await.unwrap();

    assert!(!token.renewed);
    assert_eq!(
        token.expires_at,
        connected_at + TimeDelta::seconds(threads::EXPIRES_IN)
    );
    assert!(refresh_requests(&h).await.is_empty());
    assert_eq!(kept(&h)["access_token"], threads::LONG_LIVED_TOKEN);
}

#[tokio::test]
async fn threads_token_is_renewed_after_24_hours_and_the_renewal_time_is_kept() {
    let h = Harness::new().await;
    threads::connect(&h).await;
    threads::refresh_token(
        &h.threads.server,
        200,
        fixture("threads/refreshed_token.json"),
    )
    .await;

    h.clock.advance(TimeDelta::hours(24));
    let renewed_at = h.clock.now();
    let token = h.ferry().threads_token().await.unwrap();

    assert!(token.renewed);
    assert_eq!(
        token.expires_at,
        renewed_at + TimeDelta::seconds(threads::EXPIRES_IN)
    );
    let refreshes = refresh_requests(&h).await;
    assert_eq!(refreshes.len(), 1, "{refreshes:?}");
    let q: HashMap<String, String> = refreshes[0].url.query_pairs().into_owned().collect();
    assert_eq!(q["grant_type"], "th_refresh_token");
    assert_eq!(q["access_token"], threads::LONG_LIVED_TOKEN);

    let kept = kept(&h);
    assert_eq!(kept["access_token"], threads::REFRESHED_TOKEN);
    let issued_at = DateTime::parse_from_rfc3339(kept["issued_at"].as_str().unwrap()).unwrap();
    assert_eq!(issued_at, renewed_at);

    // 갱신한 시각이 새 기준이다. 그로부터 24시간이 안 됐으면 다시 갱신하지 않는다.
    h.clock.advance(TimeDelta::hours(23));
    let again = h.ferry().threads_token().await.unwrap();
    assert!(!again.renewed);
    assert_eq!(refresh_requests(&h).await.len(), 1);
}

#[tokio::test]
async fn threads_token_that_has_expired_asks_to_connect_threads_again() {
    let h = Harness::new().await;
    threads::connect(&h).await;
    let expires_at = h.clock.now() + TimeDelta::seconds(threads::EXPIRES_IN);
    threads::refresh_token(
        &h.threads.server,
        200,
        fixture("threads/refreshed_token.json"),
    )
    .await;

    h.clock.advance(TimeDelta::seconds(threads::EXPIRES_IN));
    let err = h.ferry().threads_token().await.unwrap_err();

    assert!(err.to_string().contains("`ferry connect threads`"), "{err}");
    match err {
        Error::ThreadsTokenExpired { expired_at } => assert_eq!(expired_at, expires_at),
        other => panic!("만료가 아니다: {other:?}"),
    }
    // 만료된 토큰은 갱신할 수 없으므로 묻지도 않는다.
    assert!(refresh_requests(&h).await.is_empty());
}

#[tokio::test]
async fn threads_token_before_connecting_asks_to_connect_threads() {
    let h = Harness::new().await;

    let err = h.ferry().threads_token().await.unwrap_err();

    assert!(err.to_string().contains("`ferry connect threads`"), "{err}");
    assert!(h.threads.requests().await.is_empty());
}

#[tokio::test]
async fn threads_token_that_threads_no_longer_accepts_asks_to_connect_threads_again() {
    let h = Harness::new().await;
    threads::connect(&h).await;
    threads::refresh_token(
        &h.threads.server,
        400,
        fixture("threads/error_token_invalid.json"),
    )
    .await;

    h.clock.advance(TimeDelta::days(2));
    let err = h.ferry().threads_token().await.unwrap_err();

    assert!(err.to_string().contains("`ferry connect threads`"), "{err}");
    assert!(
        !err.to_string().contains(threads::LONG_LIVED_TOKEN),
        "{err}"
    );
    // 받지 않은 토큰은 그대로 둔다(다시 연결하면 덮어쓴다).
    assert_eq!(kept(&h)["access_token"], threads::LONG_LIVED_TOKEN);
}
