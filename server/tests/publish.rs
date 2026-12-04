//! 발행: 글 번호, 발행일, 발행본, 고친 내용.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 새 초안을 만들고 그 응답(JSON)을 돌려준다.
async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// 맨 위 카테고리를 만들고 그 ID를 돌려준다.
async fn 카테고리(h: &Harness, owner: &Session, name: &str) -> String {
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": name }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].as_str().unwrap().to_owned()
}

/// 글 하나의 내용을 저장한다(자동 저장처럼). 저장한 글을 돌려준다.
async fn 저장한다(
    h: &Harness,
    owner: &Session,
    post: &Value,
    title: &str,
    body: Value,
    category: Option<&str>,
) -> Value {
    let reply = h
        .put(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(owner)
        .json(json!({
            "title": title,
            "body": body,
            "category_id": category,
            "version": post["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 글자 하나만 든 본문.
fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

/// 지금 받은 `version`으로 글을 발행한다.
async fn 발행한다(h: &Harness, owner: &Session, post: &Value) -> Reply {
    h.post(&format!(
        "/api/posts/{}/publish",
        post["id"].as_str().unwrap()
    ))
    .session(owner)
    .json(json!({ "version": post["version"] }))
    .await
}

#[sqlx::test]
async fn 카테고리를_고르지_않은_글은_발행하지_못한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let post = 저장한다(&h, &owner, &post, "카테고리 없는 글", 본문("본문"), None).await;

    let reply = 발행한다(&h, &owner, &post).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.error_code(), "category_required");
    let id = post["id"].as_str().unwrap();
    let reply = h.get(&format!("/api/posts/{id}")).session(&owner).await;
    assert_eq!(reply.json()["state"], "draft");
}

#[sqlx::test]
async fn 처음_발행하면_글_번호와_발행일이_생기고_독자는_글_주소에서_발행본을_읽는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let post = 저장한다(&h, &owner, &post, "첫 글", 본문("첫 글의 본문"), Some(&category)).await;

    let reply = 발행한다(&h, &owner, &post).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let published = reply.json();
    assert_eq!(published["state"], "public");
    assert_eq!(published["number"], 1);
    assert_eq!(published["published_on"], "2026-12-04");
    assert_eq!(published["has_changes"], false);

    // 독자는 로그인하지 않고 연다.
    let reply = h.get("/posts/1").await;
    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("h1"), ["첫 글"]);
    assert_eq!(page.attrs("time", "datetime"), ["2026-12-04"]);
    assert_eq!(page.texts("time"), ["2026년 12월 4일"]);
    assert!(page.text().contains("개발"), "카테고리 이름: {}", page.source);
    assert!(
        page.source.contains("<p>첫 글의 본문</p>"),
        "본문: {}",
        page.source
    );
}
