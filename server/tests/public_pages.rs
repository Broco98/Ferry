//! 공개 페이지: 홈의 공개 글 목록, 공개 글, 404 페이지. 독자는 로그인하지 않고 연다.

mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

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

/// 제목, 본문, 카테고리를 넣어 저장한 초안.
async fn 초안(h: &Harness, owner: &Session, title: &str, body: Value, category: &str) -> Value {
    let created = h.post("/api/posts").session(owner).await.json();
    let id = created["id"].as_str().unwrap();
    let reply = h
        .put(&format!("/api/posts/{id}"))
        .session(owner)
        .json(json!({
            "title": title,
            "body": body,
            "category_id": category,
            "version": created["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 글을 만들어 발행하고, 발행한 글을 돌려준다.
async fn 공개_글(h: &Harness, owner: &Session, title: &str, body: Value, category: &str) -> Value {
    let post = 초안(h, owner, title, body, category).await;
    let id = post["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/publish"))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 글자 하나만 든 본문.
fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

/// 페이지의 글 목록: 글 주소로 가는 링크마다 (글자, 주소).
fn 글_목록(page: &Page) -> Vec<(String, String)> {
    let texts = page.texts("a[href^='/posts/']");
    let hrefs = page.attrs("a[href^='/posts/']", "href");
    texts.into_iter().zip(hrefs).collect()
}

#[sqlx::test]
async fn 홈에는_블로그_이름과_블로그_소개와_공개_글이_최근_발행일_순으로_있다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", 본문("하나"), &category).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "둘째 글", 본문("둘"), &category).await;
    초안(&h, &owner, "쓰는 중인 글", 본문("셋"), &category).await;

    let reply = h.get("/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("h1"), [BLOG_NAME]);
    assert!(page.text().contains(BLOG_DESCRIPTION), "{}", page.source);
    assert_eq!(
        글_목록(&page),
        [
            ("둘째 글".to_owned(), "/posts/2".to_owned()),
            ("첫 글".to_owned(), "/posts/1".to_owned()),
        ]
    );
    assert_eq!(page.attrs("time", "datetime"), ["2026-12-05", "2026-12-04"]);
    assert!(!page.text().contains("쓰는 중인 글"));
}

#[sqlx::test]
async fn 홈의_공개_글_목록은_한_페이지에_20개씩_나뉜다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    // 같은 날 발행한 21개: 나중에 발행한 글이 위다.
    for n in 1..=21 {
        공개_글(&h, &owner, &format!("글 {n}"), 본문("본문"), &category).await;
    }

    let first = h.get("/").await.page();
    let second = h.get("/?page=2").await.page();

    let titles = |page: &Page| -> Vec<String> { 글_목록(page).into_iter().map(|(t, _)| t).collect() };
    let expected: Vec<String> = (2..=21).rev().map(|n| format!("글 {n}")).collect();
    assert_eq!(titles(&first), expected);
    assert_eq!(first.attrs("a[rel='next']", "href"), ["/?page=2"]);
    assert!(first.attrs("a[rel='prev']", "href").is_empty());
    assert_eq!(titles(&second), ["글 1"]);
    assert_eq!(second.attrs("a[rel='prev']", "href"), ["/"]);
    assert!(second.attrs("a[rel='next']", "href").is_empty());
    assert_eq!(h.get("/?page=1").await.text(), h.get("/").await.text());
    for missing in ["/?page=3", "/?page=0", "/?page=abc"] {
        assert_eq!(h.get(missing).await.status, StatusCode::NOT_FOUND, "{missing}");
    }
}

#[sqlx::test]
async fn 공개_글이_없으면_홈에_빈_목록이_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h.get("/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert!(글_목록(&page).is_empty());
    assert!(page.text().contains("아직 공개한 글이 없습니다"), "{}", page.source);
}
