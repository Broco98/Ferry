//! 글 충돌 알림: 마지막으로 받은 `version`이 서버의 것과 다르면 고치지 않고 409와 지금 글을 준다.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

fn 주소(post: &Value) -> String {
    format!("/api/posts/{}", post["id"].as_str().expect("글 id"))
}

/// 새 초안을 만들고 그 응답(JSON)을 돌려준다.
async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// 글을 `version`과 함께 저장하고(자동 저장이 보내는 요청) 그 응답을 돌려준다.
async fn 저장한다(
    h: &Harness,
    owner: &Session,
    post: &Value,
    title: &str,
    category: Option<&str>,
    version: &Value,
) -> Reply {
    h.put(&주소(post))
        .session(owner)
        .json(json!({
            "title": title,
            "body": 본문(&format!("{title}의 본문")),
            "category_id": category,
            "version": version,
        }))
        .await
}

#[sqlx::test]
async fn 같은_version으로_두_번_고치면_두_번째는_version_conflict이고_글이_바뀌지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    // 휴대폰과 컴퓨터가 같은 글(같은 version)을 열고, 휴대폰이 먼저 저장한다.
    let phone = 저장한다(&h, &owner, &post, "휴대폰 제목", None, &post["version"]).await;
    assert_eq!(phone.status, StatusCode::OK, "{}", phone.text());
    let phone = phone.json();
    h.clock.set("2026-12-04T11:00:00+09:00");
    let computer = 저장한다(&h, &owner, &post, "컴퓨터 제목", None, &post["version"]).await;

    assert_eq!(computer.status, StatusCode::CONFLICT, "{}", computer.text());
    assert_eq!(computer.error_code(), "version_conflict");
    assert_eq!(
        computer.json()["error"]["current"],
        phone,
        "409와 함께 서버의 지금 글(휴대폰이 저장한 것)을 준다"
    );
    let reopened = h.get(&주소(&post)).session(&owner).await.json();
    assert_eq!(reopened, phone, "글은 휴대폰이 저장한 그대로다");
}

#[sqlx::test]
async fn 충돌에서_돌려받은_version으로_다시_보내면_이_기기_내용으로_덮어쓴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let phone = 저장한다(&h, &owner, &post, "휴대폰 제목", None, &post["version"]).await;
    assert_eq!(phone.status, StatusCode::OK, "{}", phone.text());
    let conflict = 저장한다(&h, &owner, &post, "컴퓨터 제목", None, &post["version"]).await;
    assert_eq!(conflict.status, StatusCode::CONFLICT, "{}", conflict.text());
    let current = conflict.json()["error"]["current"].clone();

    h.clock.set("2026-12-04T11:00:00+09:00");
    let overwritten = 저장한다(&h, &owner, &post, "컴퓨터 제목", None, &current["version"]).await;

    assert_eq!(overwritten.status, StatusCode::OK, "{}", overwritten.text());
    let overwritten = overwritten.json();
    assert_eq!(overwritten["title"], "컴퓨터 제목");
    assert_eq!(overwritten["body"], 본문("컴퓨터 제목의 본문"));
    assert_eq!(overwritten["updated_at"], "2026-12-04T02:00:00Z");
    assert!(
        overwritten["version"].as_i64() > current["version"].as_i64(),
        "덮어쓰면 version이 오른다"
    );
    let reopened = h.get(&주소(&post)).session(&owner).await.json();
    assert_eq!(reopened, overwritten, "글은 이 기기 내용이다");
}

/// 카테고리를 만들고 그 ID를 돌려준다.
async fn 카테고리(h: &Harness, owner: &Session, name: &str) -> String {
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": name }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn 다른_기기가_고친_뒤에_마지막으로_받은_version으로_발행하면_version_conflict이고_지금_글을_준다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let computer = 저장한다(
        &h,
        &owner,
        &post,
        "컴퓨터 제목",
        Some(&category),
        &post["version"],
    )
    .await
    .json();
    // 컴퓨터가 본 뒤에 휴대폰이 고쳤다.
    let phone = 저장한다(
        &h,
        &owner,
        &post,
        "휴대폰 제목",
        Some(&category),
        &computer["version"],
    )
    .await
    .json();

    let reply = h
        .post(&format!("{}/publish", 주소(&post)))
        .session(&owner)
        .json(json!({ "version": computer["version"] }))
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.text());
    assert_eq!(reply.error_code(), "version_conflict");
    assert_eq!(
        reply.json()["error"]["current"],
        phone,
        "409와 함께 서버의 지금 글(휴대폰이 저장한 것)을 준다"
    );
    let reopened = h.get(&주소(&post)).session(&owner).await.json();
    assert_eq!(reopened, phone, "발행하지 않았다(아직 초안이다)");
}

#[sqlx::test]
async fn 다른_기기에서_글의_카테고리를_지우면_이_기기의_다음_저장은_version_conflict이고_지금_글의_카테고리는_비어_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "지울 카테고리").await;
    let post = 새_초안(&h, &owner).await;
    let computer = 저장한다(
        &h,
        &owner,
        &post,
        "컴퓨터 제목",
        Some(&category),
        &post["version"],
    )
    .await
    .json();
    let deleted = h
        .delete(&format!("/api/categories/{category}"))
        .session(&owner)
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());

    let reply = 저장한다(
        &h,
        &owner,
        &post,
        "컴퓨터가 더 고친 제목",
        Some(&category),
        &computer["version"],
    )
    .await;

    assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.text());
    assert_eq!(reply.error_code(), "version_conflict");
    let current = &reply.json()["error"]["current"];
    assert_eq!(current["title"], "컴퓨터 제목");
    assert_eq!(current["category_id"], Value::Null);
}
