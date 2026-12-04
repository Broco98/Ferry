//! 비공개로 바꾸기, 비공개 글 다시 발행, 글 지우기.

mod support;

use axum::http::StatusCode;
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

/// 글자 하나만 든 본문.
fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

fn 글_id(post: &Value) -> &str {
    post["id"].as_str().unwrap()
}

/// 글 하나의 내용을 저장한다(자동 저장처럼). 저장한 글을 돌려준다.
async fn 저장한다(
    h: &Harness,
    owner: &Session,
    post: &Value,
    title: &str,
    category: Option<&str>,
) -> Value {
    let reply = h
        .put(&format!("/api/posts/{}", 글_id(post)))
        .session(owner)
        .json(json!({
            "title": title,
            "body": 본문(&format!("{title}의 본문")),
            "category_id": category,
            "version": post["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 제목과 카테고리를 넣고 저장한 초안.
async fn 초안(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    저장한다(h, owner, &reply.json(), title, Some(category)).await
}

/// 지금 받은 `version`으로 발행하고, 발행한 글을 돌려준다.
async fn 발행했다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .post(&format!("/api/posts/{}/publish", 글_id(post)))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 발행한 공개 글.
async fn 공개_글(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let post = 초안(h, owner, title, category).await;
    발행했다(h, owner, &post).await
}

async fn 비공개로_바꾼다(h: &Harness, owner: &Session, post: &Value) -> Reply {
    h.post(&format!("/api/posts/{}/unpublish", 글_id(post)))
        .session(owner)
        .await
}

#[sqlx::test]
async fn 공개_글을_비공개로_바꾸면_독자에게서_사라지고_글_번호와_발행일은_남는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 공개_글(&h, &owner, "숨길 글", &category).await;
    공개_글(&h, &owner, "남는 글", &category).await;

    let reply = 비공개로_바꾼다(&h, &owner, &post).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let private = reply.json();
    assert_eq!(private["state"], "private");
    assert_eq!(private["number"], 1);
    assert_eq!(private["published_on"], "2026-12-04");
    assert_eq!(private["has_changes"], false);
    let reply = h.get("/posts/1").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert!(!reply.text().contains("숨길 글"), "{}", reply.text());
    let home = h.get("/").await.page();
    assert!(!home.text().contains("숨길 글"), "{}", home.source);
    assert!(home.text().contains("남는 글"), "{}", home.source);
}

#[sqlx::test]
async fn 비공개_글을_다시_발행하면_그때의_글이_같은_글_주소로_돌아오고_발행일은_그대로다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 공개_글(&h, &owner, "처음 제목", &dev).await;
    공개_글(&h, &owner, "다른 글", &dev).await;
    let reply = 비공개로_바꾼다(&h, &owner, &post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    h.clock.advance(chrono::TimeDelta::days(5));
    // 비공개인 동안 고쳤다.
    let edited = 저장한다(&h, &owner, &reply.json(), "고친 제목", Some(&life)).await;
    assert_eq!(edited["state"], "private");
    assert_eq!(edited["has_changes"], false);

    let republished = 발행했다(&h, &owner, &edited).await;

    assert_eq!(republished["state"], "public");
    assert_eq!(republished["number"], 1);
    assert_eq!(republished["published_on"], "2026-12-04");
    let reply = h.get("/posts/1").await;
    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("h1"), ["고친 제목"]);
    assert_eq!(page.attrs("time", "datetime"), ["2026-12-04"]);
    assert!(
        page.source.contains("<p>고친 제목의 본문</p>"),
        "{}",
        page.source
    );
    assert!(page.text().contains("일상"), "{}", page.source);
    let home = h.get("/").await.page();
    assert!(home.text().contains("고친 제목"), "{}", home.source);
}

#[sqlx::test]
async fn 비공개_글을_지우면_글_주소는_404이고_지운_글_번호는_다시_쓰지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;
    let post = 공개_글(&h, &owner, "지울 글", &category).await;
    assert_eq!(post["number"], 2);
    let reply = 비공개로_바꾼다(&h, &owner, &post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    let reply = h
        .delete(&format!("/api/posts/{}", 글_id(&post)))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    let reply = h
        .get(&format!("/api/posts/{}", 글_id(&post)))
        .session(&owner)
        .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.error_code(), "not_found");
    let gone = h.get("/posts/2").await;
    let never = h.get("/posts/99").await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    assert_eq!(
        gone.text(),
        never.text(),
        "지운 글과 없는 번호는 같은 404 페이지다"
    );
    // 다음에 처음 발행하는 글은 지운 번호를 건너뛴다.
    let next = 공개_글(&h, &owner, "다음 글", &category).await;
    assert_eq!(next["number"], 3);
    assert_eq!(h.get("/posts/2").await.status, StatusCode::NOT_FOUND);
    let page = h.get("/posts/3").await.page();
    assert_eq!(page.texts("h1"), ["다음 글"]);
}

#[sqlx::test]
async fn 초안과_비공개_글과_지운_글과_없는_번호는_모두_같은_404_페이지다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let private = 공개_글(&h, &owner, "비공개 글", &category).await;
    let deleted = 공개_글(&h, &owner, "지운 글", &category).await;
    for post in [&private, &deleted] {
        let reply = 비공개로_바꾼다(&h, &owner, post).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    }
    let reply = h
        .delete(&format!("/api/posts/{}", 글_id(&deleted)))
        .session(&owner)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    초안(&h, &owner, "초안", &category).await;

    let never = h.get("/posts/3").await;
    assert_eq!(never.status, StatusCode::NOT_FOUND);
    for number in [1, 2] {
        // 로그인한 주인이 열어도 같다.
        for reply in [
            h.get(&format!("/posts/{number}")).await,
            h.get(&format!("/posts/{number}")).session(&owner).await,
        ] {
            assert_eq!(reply.status, StatusCode::NOT_FOUND, "{number}번 글");
            assert_eq!(reply.text(), never.text(), "{number}번 글");
        }
    }
}

#[sqlx::test]
async fn 발행본의_카테고리를_지운_비공개_글은_카테고리를_다시_골라_발행한다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 공개_글(&h, &owner, "숨긴 글", &dev).await;
    let reply = 비공개로_바꾼다(&h, &owner, &post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    let reply = h
        .delete(&format!("/api/categories/{dev}"))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    let post = h
        .get(&format!("/api/posts/{}", 글_id(&post)))
        .session(&owner)
        .await
        .json();
    assert_eq!(post["state"], "private");
    assert_eq!(post["category_id"], Value::Null);
    let reply = h
        .post(&format!("/api/posts/{}/publish", 글_id(&post)))
        .session(&owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.error_code(), "category_required");
    let post = 저장한다(&h, &owner, &post, "숨긴 글", Some(&life)).await;
    let post = 발행했다(&h, &owner, &post).await;
    assert_eq!(post["number"], 1);
    let page = h.get("/posts/1").await.page();
    assert!(page.text().contains("일상"), "{}", page.source);
}

#[sqlx::test]
async fn 비공개_글의_지금_카테고리를_바꿨어도_발행본의_카테고리를_지울_수_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let post = 공개_글(&h, &owner, "숨긴 글", &dev).await;
    let reply = 비공개로_바꾼다(&h, &owner, &post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    // 지금 카테고리는 "일상"이고, 발행본의 카테고리만 "개발"이다.
    let post = 저장한다(&h, &owner, &reply.json(), "숨긴 글", Some(&life)).await;

    let reply = h
        .delete(&format!("/api/categories/{dev}"))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    let tree = h.get("/api/categories").session(&owner).await.json();
    assert_eq!(tree["categories"].as_array().unwrap().len(), 1);
    let post = h
        .get(&format!("/api/posts/{}", 글_id(&post)))
        .session(&owner)
        .await
        .json();
    assert_eq!(post["category_id"], life.as_str());
    let post = 발행했다(&h, &owner, &post).await;
    assert_eq!(post["number"], 1);
    let page = h.get("/posts/1").await.page();
    assert!(page.text().contains("일상"), "{}", page.source);
}

#[sqlx::test]
async fn 초안과_비공개_글은_비공개로_바꿀_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let draft = 초안(&h, &owner, "초안", &category).await;
    let private = 공개_글(&h, &owner, "비공개 글", &category).await;
    let reply = 비공개로_바꾼다(&h, &owner, &private).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    for post in [&draft, &private] {
        let reply = 비공개로_바꾼다(&h, &owner, post).await;

        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.text());
        assert_eq!(reply.error_code(), "validation");
    }
    let reply = h
        .get(&format!("/api/posts/{}", 글_id(&draft)))
        .session(&owner)
        .await;
    assert_eq!(reply.json()["state"], "draft");
}

#[sqlx::test]
async fn 다른_블로그의_글은_비공개로_바꿀_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let mine = 공개_글(&h, &owner, "내 글", &category).await;
    let other = h.another_blog().await;

    let reply = 비공개로_바꾼다(&h, &other.owner, &mine).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.error_code(), "not_found");
    assert_eq!(h.get("/posts/1").await.status, StatusCode::OK);
}
