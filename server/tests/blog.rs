//! 블로그와 주인 준비, 블로그 격리.

mod support;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use support::*;

#[sqlx::test]
async fn 블로그를_하나_더_만들어도_각_주인은_자기_블로그만_본다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let broco = h.log_in().await;
    let other = h.another_blog().await;

    let broco_me = h.get("/api/me").session(&broco).await;
    let other_me = h.get("/api/me").session(&other.owner).await;

    assert_eq!(
        broco_me.json(),
        json!({ "blog_name": BLOG_NAME, "blog_description": BLOG_DESCRIPTION })
    );
    assert_eq!(
        other_me.json(),
        json!({ "blog_name": other.name, "blog_description": other.description })
    );
}

#[sqlx::test]
async fn 블로그를_하나_더_만들어도_로그인과_다시_띄우기는_처음_블로그를_본다(
    pool: PgPool,
) {
    let mut h = Harness::new(pool).await;
    h.another_blog().await;

    h.restart(Setup::default()).await;
    let owner = h.log_in().await;

    assert_eq!(
        h.get("/api/me").session(&owner).await.json()["blog_name"],
        BLOG_NAME
    );
}

#[sqlx::test]
async fn 서버를_다시_띄우면_블로그를_새로_만들지_않고_이름과_소개만_설정에_맞춘다(
    pool: PgPool,
) {
    let mut h = Harness::new(pool).await;
    let owner = h.log_in().await;

    h.restart(Setup {
        blog_name: "새 이름".into(),
        blog_description: "새 소개".into(),
        ..Setup::default()
    })
    .await;

    let reply = h.get("/api/me").session(&owner).await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "같은 블로그라 세션이 그대로다"
    );
    assert_eq!(
        reply.json(),
        json!({ "blog_name": "새 이름", "blog_description": "새 소개" })
    );
}
