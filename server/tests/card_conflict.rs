//! 영감 카드 충돌 알림: 마지막으로 받은 `version`이 서버의 것과 다르면 고치지 않고 409와 지금 카드를 준다.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 메모(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

fn 주소(card: &Value) -> String {
    format!("/api/cards/{}", card["id"].as_str().expect("카드 id"))
}

/// 카드를 만들고 그 응답(JSON)을 돌려준다.
async fn 카드를_만든다(h: &Harness, owner: &Session, title: &str, memo: &str) -> Value {
    let reply = h
        .post("/api/cards")
        .session(owner)
        .json(json!({ "title": title, "tags": [], "memo": 메모(memo) }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// 카드를 `version`과 함께 저장하고 그 응답을 돌려준다.
async fn 저장한다(
    h: &Harness,
    owner: &Session,
    card: &Value,
    title: &str,
    memo: &str,
    version: &Value,
) -> Reply {
    h.put(&주소(card))
        .session(owner)
        .json(json!({ "title": title, "tags": ["글감"], "memo": 메모(memo), "version": version }))
        .await
}

#[sqlx::test]
async fn 같은_version으로_두_번_고치면_두_번째는_version_conflict이고_내용이_바뀌지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(&h, &owner, "처음 제목", "처음 메모").await;

    // 휴대폰과 컴퓨터가 같은 카드(같은 version)를 열고, 휴대폰이 먼저 저장한다.
    let phone = 저장한다(
        &h,
        &owner,
        &card,
        "휴대폰 제목",
        "휴대폰 메모",
        &card["version"],
    )
    .await;
    assert_eq!(phone.status, StatusCode::OK, "{}", phone.text());
    let phone = phone.json();
    h.clock.set("2026-12-04T11:00:00+09:00");
    let computer = 저장한다(
        &h,
        &owner,
        &card,
        "컴퓨터 제목",
        "컴퓨터 메모",
        &card["version"],
    )
    .await;

    assert_eq!(computer.status, StatusCode::CONFLICT, "{}", computer.text());
    assert_eq!(computer.error_code(), "version_conflict");
    assert_eq!(
        computer.json()["error"]["current"],
        phone,
        "409와 함께 서버의 지금 카드(휴대폰이 저장한 것)를 준다"
    );
    let reopened = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(reopened, phone, "카드는 휴대폰이 저장한 그대로다");
}

#[sqlx::test]
async fn 충돌에서_돌려받은_version으로_다시_보내면_이_기기_내용으로_덮어쓴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(&h, &owner, "처음 제목", "처음 메모").await;
    let phone = 저장한다(
        &h,
        &owner,
        &card,
        "휴대폰 제목",
        "휴대폰 메모",
        &card["version"],
    )
    .await;
    assert_eq!(phone.status, StatusCode::OK, "{}", phone.text());
    let conflict = 저장한다(
        &h,
        &owner,
        &card,
        "컴퓨터 제목",
        "컴퓨터 메모",
        &card["version"],
    )
    .await;
    assert_eq!(conflict.status, StatusCode::CONFLICT, "{}", conflict.text());
    let current = conflict.json()["error"]["current"].clone();

    h.clock.set("2026-12-04T11:00:00+09:00");
    let overwritten = 저장한다(
        &h,
        &owner,
        &card,
        "컴퓨터 제목",
        "컴퓨터 메모",
        &current["version"],
    )
    .await;

    assert_eq!(overwritten.status, StatusCode::OK, "{}", overwritten.text());
    let overwritten = overwritten.json();
    assert_eq!(overwritten["title"], "컴퓨터 제목");
    assert_eq!(overwritten["memo"], 메모("컴퓨터 메모"));
    assert_eq!(overwritten["updated_at"], "2026-12-04T02:00:00Z");
    assert!(
        overwritten["version"].as_i64() > current["version"].as_i64(),
        "덮어쓰면 version이 오른다"
    );
    let reopened = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(reopened, overwritten, "카드는 이 기기 내용이다");
}
