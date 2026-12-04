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

/// 제목과 카테고리를 넣고 저장한 초안.
async fn 발행할_글(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let post = 새_초안(h, owner).await;
    저장한다(
        h,
        owner,
        &post,
        title,
        본문(&format!("{title}의 본문")),
        Some(category),
    )
    .await
}

/// 발행하고, 발행한 글을 돌려준다.
async fn 발행했다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = 발행한다(h, owner, post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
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
async fn 처음_발행하면_글_번호와_발행일이_생기고_독자는_글_주소에서_발행본을_읽는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let post = 저장한다(
        &h,
        &owner,
        &post,
        "첫 글",
        본문("첫 글의 본문"),
        Some(&category),
    )
    .await;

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
    assert!(
        page.text().contains("개발"),
        "카테고리 이름: {}",
        page.source
    );
    assert!(
        page.source.contains("<p>첫 글의 본문</p>"),
        "본문: {}",
        page.source
    );
}

#[sqlx::test]
async fn 글_번호는_만든_차례가_아니라_처음_발행한_차례로_매긴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let a = 발행할_글(&h, &owner, "가", &category).await;
    let b = 발행할_글(&h, &owner, "나", &category).await;
    let c = 발행할_글(&h, &owner, "다", &category).await;

    let c = 발행했다(&h, &owner, &c).await;
    let a = 발행했다(&h, &owner, &a).await;
    let b = 발행했다(&h, &owner, &b).await;

    assert_eq!([&c["number"], &a["number"], &b["number"]], [1, 2, 3]);
    for (number, title) in [(1, "다"), (2, "가"), (3, "나")] {
        let page = h.get(&format!("/posts/{number}")).await.page();
        assert_eq!(page.texts("h1"), [title]);
    }
}

#[sqlx::test]
async fn 공개_중인_글을_고치면_고친_내용이_있고_독자는_이전_발행본을_본다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 발행할_글(&h, &owner, "첫 제목", &category).await;
    let post = 발행했다(&h, &owner, &post).await;

    let edited = 저장한다(
        &h,
        &owner,
        &post,
        "고친 제목",
        본문("고친 본문"),
        Some(&category),
    )
    .await;

    assert_eq!(edited["has_changes"], true);
    assert_eq!(edited["state"], "public");
    let id = post["id"].as_str().unwrap();
    let reply = h.get(&format!("/api/posts/{id}")).session(&owner).await;
    assert_eq!(reply.json()["has_changes"], true);
    let page = h.get("/posts/1").await.page();
    assert_eq!(page.texts("h1"), ["첫 제목"]);
    assert!(
        page.source.contains("<p>첫 제목의 본문</p>"),
        "{}",
        page.source
    );
    assert!(!page.text().contains("고친"), "{}", page.source);
}

#[sqlx::test]
async fn 공개_글의_카테고리만_바꿔도_고친_내용이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 발행할_글(&h, &owner, "글", &dev).await;
    let post = 발행했다(&h, &owner, &post).await;

    let moved = 저장한다(&h, &owner, &post, "글", 본문("글의 본문"), Some(&life)).await;

    assert_eq!(moved["has_changes"], true);
    let page = h.get("/posts/1").await.page();
    assert!(page.text().contains("개발"), "{}", page.source);
    assert!(!page.text().contains("일상"), "{}", page.source);
}

#[sqlx::test]
async fn 고친_글을_발행본과_같게_되돌리면_고친_내용이_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 발행할_글(&h, &owner, "글", &category).await;
    let post = 발행했다(&h, &owner, &post).await;
    let edited = 저장한다(&h, &owner, &post, "글", 본문("다른 본문"), Some(&category)).await;
    assert_eq!(edited["has_changes"], true);

    let restored = 저장한다(
        &h,
        &owner,
        &edited,
        "글",
        본문("글의 본문"),
        Some(&category),
    )
    .await;

    assert_eq!(restored["has_changes"], false);
}

#[sqlx::test]
async fn 다시_발행하면_발행본만_바뀌고_글_번호와_발행일은_그대로다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 발행할_글(&h, &owner, "첫 제목", &category).await;
    let post = 발행했다(&h, &owner, &post).await;
    h.clock.advance(chrono::TimeDelta::days(3));
    let edited = 저장한다(
        &h,
        &owner,
        &post,
        "고친 제목",
        본문("고친 본문"),
        Some(&category),
    )
    .await;

    let republished = 발행했다(&h, &owner, &edited).await;

    assert_eq!(republished["number"], 1);
    assert_eq!(republished["published_on"], "2026-12-04");
    assert_eq!(republished["has_changes"], false);
    let page = h.get("/posts/1").await.page();
    assert_eq!(page.texts("h1"), ["고친 제목"]);
    assert!(page.source.contains("<p>고친 본문</p>"), "{}", page.source);
    assert_eq!(page.attrs("time", "datetime"), ["2026-12-04"]);
}

#[sqlx::test]
async fn 발행일은_블로그_시간대인_한국의_날짜다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 발행할_글(&h, &owner, "아침 글", &category).await;
    // 한국 12월 5일 아침 8시는 UTC로 아직 12월 4일이다.
    h.clock.set("2026-12-04T23:00:00Z");

    let post = 발행했다(&h, &owner, &post).await;

    assert_eq!(post["published_on"], "2026-12-05");
}

#[sqlx::test]
async fn 주인이_본_것과_다른_내용은_발행하지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let seen = 발행할_글(&h, &owner, "이 기기에서 본 글", &category).await;
    // 다른 기기가 그사이에 고쳤다.
    저장한다(
        &h,
        &owner,
        &seen,
        "다른 기기가 고친 글",
        본문("다른 본문"),
        Some(&category),
    )
    .await;

    let reply = 발행한다(&h, &owner, &seen).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.error_code(), "version_conflict");
    let id = seen["id"].as_str().unwrap();
    let reply = h.get(&format!("/api/posts/{id}")).session(&owner).await;
    assert_eq!(reply.json()["state"], "draft");
    assert_eq!(h.get("/posts/1").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn 다른_블로그의_글은_발행할_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let mine = 발행할_글(&h, &owner, "내 글", &category).await;
    let other = h.another_blog().await;

    let reply = 발행한다(&h, &other.owner, &mine).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.error_code(), "not_found");
    assert_eq!(h.get("/posts/1").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn 공개_페이지는_요청의_블로그_글만_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let other = h.another_blog().await;
    let category = 카테고리(&h, &other.owner, "남의 카테고리").await;
    let theirs = 발행할_글(&h, &other.owner, "다른 블로그의 글", &category).await;

    let theirs = 발행했다(&h, &other.owner, &theirs).await;

    // 글 번호는 블로그마다 1부터다.
    assert_eq!(theirs["number"], 1);
    let reply = h.get("/posts/1").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert!(!reply.text().contains("다른 블로그의 글"));
    let home = h.get("/").await;
    assert!(!home.text().contains("다른 블로그의 글"));
}

#[sqlx::test]
async fn 공개_글은_지울_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 발행할_글(&h, &owner, "공개 글", &category).await;
    let post = 발행했다(&h, &owner, &post).await;
    let id = post["id"].as_str().unwrap();

    let reply = h.delete(&format!("/api/posts/{id}")).session(&owner).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.error_code(), "post_is_public");
    let reply = h.get(&format!("/api/posts/{id}")).session(&owner).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(h.get("/posts/1").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn 발행본의_카테고리인_공개_글이_있으면_카테고리를_지울_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 발행할_글(&h, &owner, "글", &dev).await;
    let post = 발행했다(&h, &owner, &post).await;
    // 지금 카테고리는 바꿨지만 발행본의 카테고리는 아직 "개발"이다.
    저장한다(&h, &owner, &post, "글", 본문("글의 본문"), Some(&life)).await;

    let reply = h
        .delete(&format!("/api/categories/{dev}"))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.error_code(), "category_in_use");
    let page = h.get("/posts/1").await.page();
    assert!(page.text().contains("개발"), "{}", page.source);
}

#[sqlx::test]
async fn 공개_글의_지금_카테고리일_뿐인_카테고리는_지울_수_있고_독자는_그대로_읽는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 발행할_글(&h, &owner, "글", &dev).await;
    let post = 발행했다(&h, &owner, &post).await;
    저장한다(&h, &owner, &post, "글", 본문("글의 본문"), Some(&life)).await;

    let reply = h
        .delete(&format!("/api/categories/{life}"))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    let id = post["id"].as_str().unwrap();
    let post = h
        .get(&format!("/api/posts/{id}"))
        .session(&owner)
        .await
        .json();
    assert_eq!(post["category_id"], Value::Null);
    assert_eq!(post["has_changes"], true);
    let page = h.get("/posts/1").await.page();
    assert!(page.text().contains("개발"), "{}", page.source);
}

#[sqlx::test]
async fn 글_목록에는_글_번호와_고친_내용이_있는지가_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let edited = 발행할_글(&h, &owner, "고친 공개 글", &category).await;
    let edited = 발행했다(&h, &owner, &edited).await;
    저장한다(
        &h,
        &owner,
        &edited,
        "고친 공개 글",
        본문("고쳤다"),
        Some(&category),
    )
    .await;
    let untouched = 발행할_글(&h, &owner, "그대로인 공개 글", &category).await;
    발행했다(&h, &owner, &untouched).await;
    발행할_글(&h, &owner, "초안", &category).await;

    let list = h.get("/api/posts").session(&owner).await.json();

    let rows: Vec<(&str, &Value, &Value)> = list["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["title"].as_str().unwrap(),
                &p["number"],
                &p["has_changes"],
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("초안", &Value::Null, &json!(false)),
            ("그대로인 공개 글", &json!(2), &json!(false)),
            ("고친 공개 글", &json!(1), &json!(true)),
        ]
    );
}

#[sqlx::test]
async fn 초안에는_고친_내용이_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;

    let post = 발행할_글(&h, &owner, "초안", &category).await;

    assert_eq!(post["has_changes"], false);
    assert_eq!(post["number"], Value::Null);
    assert_eq!(post["published_on"], Value::Null);
}
