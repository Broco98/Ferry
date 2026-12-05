//! 로그인, 로그인 확인, 로그아웃.

mod support;

use axum::http::StatusCode;
use cookie::SameSite;
use serde_json::json;
use sqlx::PgPool;
use support::*;

#[sqlx::test]
async fn 맞는_비밀번호로_로그인하면_세션_쿠키를_받는다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h
        .post("/api/session")
        .json(json!({ "password": PASSWORD }))
        .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let cookie = reply.cookie(SESSION_COOKIE).expect("세션 쿠키");
    assert_eq!(cookie.http_only(), Some(true));
    assert_eq!(cookie.same_site(), Some(SameSite::Lax));
    assert_eq!(cookie.path(), Some("/"));
    assert_ne!(cookie.secure(), Some(true), "http 서버에서는 Secure가 없다");
    let token = cookie.value();
    assert_eq!(token.len(), 64, "256비트 토큰을 16진수로 쓴다: {token}");
    assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
}

#[sqlx::test]
async fn 서버_주소가_https이면_세션_쿠키에_secure가_붙는다(pool: PgPool) {
    let h = Harness::with(
        pool,
        Setup {
            public_url: "https://blog.example.com".into(),
            ..Setup::default()
        },
    )
    .await;

    let reply = h
        .post("/api/session")
        .json(json!({ "password": PASSWORD }))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.cookie(SESSION_COOKIE).unwrap().secure(), Some(true));
}

#[sqlx::test]
async fn 틀린_비밀번호로는_로그인할_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h
        .post("/api/session")
        .json(json!({ "password": "틀린 비밀번호" }))
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.error_code(), "unauthorized");
    assert!(reply.session().is_none(), "세션 쿠키를 주지 않는다");
}

#[sqlx::test]
async fn 로그인하지_않으면_로그인_확인은_401이다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let no_cookie = h.get("/api/me").await;
    let unknown_cookie = h
        .get("/api/me")
        .session(&Session {
            cookie: format!("{SESSION_COOKIE}={}", "0".repeat(64)),
        })
        .await;

    for reply in [no_cookie, unknown_cookie] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        assert_eq!(reply.error_code(), "unauthorized");
    }
}

#[sqlx::test]
async fn 로그아웃하면_그_기기만_로그아웃된다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let phone = h.log_in().await;
    let laptop = h.log_in().await;

    let reply = h.delete("/api/session").session(&phone).await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    let removal = reply
        .cookie(SESSION_COOKIE)
        .expect("쿠키를 지우는 Set-Cookie");
    assert_eq!(removal.value(), "");
    assert_eq!(removal.path(), Some("/"));
    assert_eq!(
        h.get("/api/me").session(&phone).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        h.get("/api/me").session(&laptop).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn 로그인한_주인은_자기_블로그의_이름과_소개를_본다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h.get("/api/me").session(&owner).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(
        reply.json(),
        json!({ "blog_name": BLOG_NAME, "blog_description": BLOG_DESCRIPTION })
    );
}
