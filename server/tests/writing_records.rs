mod support;

use axum::http::StatusCode;
use chrono::NaiveDate;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

async fn 고친다(h: &Harness, owner: &Session, post: &Value, title: &str, body: Value) -> Value {
    let reply = 글을_저장한다(h, owner, post, json!({ "title": title, "body": body })).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 글쓰기_기록(h: &Harness, owner: &Session) -> Vec<(String, i64)> {
    let first = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let last = NaiveDate::from_ymd_opt(2027, 12, 31).unwrap();
    ferry::test_support::writing_record(&h.pool, h.clock.as_ref(), owner.token(), first, last)
        .await
        .expect("글쓰기 기록을 읽는다")
        .into_iter()
        .map(|(day, amount)| (day.to_string(), amount))
        .collect()
}

fn 기록(rows: &[(&str, i64)]) -> Vec<(String, i64)> {
    rows.iter()
        .map(|(day, amount)| ((*day).to_owned(), *amount))
        .collect()
}

#[sqlx::test]
async fn 같은_날_두_번_고치면_한_줄에_쓴_양이_쌓인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let post = 고친다(&h, &owner, &post, "제목", 본문("안녕하세요")).await;
    h.clock.advance(chrono::TimeDelta::hours(3));
    고친다(&h, &owner, &post, "제목", 본문("안녕하세요 반가워요")).await;

    assert_eq!(글쓰기_기록(&h, &owner).await, 기록(&[("2026-12-04", 12)]));
}

#[sqlx::test]
async fn 날짜는_한국_시간으로_나눠_utc_14시_59분과_15시의_저장은_다른_날이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    h.clock.set("2026-12-04T14:59:00Z");
    let post = 고친다(&h, &owner, &post, "", 본문("하나")).await;
    h.clock.set("2026-12-04T15:00:00Z");
    고친다(&h, &owner, &post, "", 본문("하나 둘셋")).await;

    assert_eq!(
        글쓰기_기록(&h, &owner).await,
        기록(&[("2026-12-04", 2), ("2026-12-05", 3)])
    );
}

#[sqlx::test]
async fn 제목과_본문이_그대로인_저장은_남지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;

    let reply = 글을_저장한다(&h, &owner, &post, json!({})).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let reply = 글을_저장한다(
        &h,
        &owner,
        &reply.json(),
        json!({ "category_id": category }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    assert_eq!(글쓰기_기록(&h, &owner).await, 기록(&[]));
}

#[sqlx::test]
async fn 글자_수는_같은데_내용이_바뀐_저장은_쓴_양_0으로_그날을_남긴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let post = 고친다(&h, &owner, &post, "제목", 본문("가나")).await;

    h.clock.set("2026-12-05T10:00:00+09:00");
    let post = 고친다(&h, &owner, &post, "제목", 본문("다라")).await;
    h.clock.set("2026-12-06T10:00:00+09:00");
    let 굵게 = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
        { "type": "text", "text": "다라", "marks": [{ "type": "bold" }] }
    ] }] });
    고친다(&h, &owner, &post, "제목", 굵게).await;

    assert_eq!(
        글쓰기_기록(&h, &owner).await,
        기록(&[("2026-12-04", 4), ("2026-12-05", 0), ("2026-12-06", 0)])
    );
}

#[sqlx::test]
async fn 글을_줄이면_줄인_글자_수만큼_쓴_양에_더한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let post = 고친다(&h, &owner, &post, "긴 제목", 본문("안녕하세요")).await;
    고친다(&h, &owner, &post, "제목", 본문("안녕")).await;

    assert_eq!(
        글쓰기_기록(&h, &owner).await,
        기록(&[("2026-12-04", 9 + 5)])
    );
}

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

#[sqlx::test]
async fn 코드_블록과_표_칸과_그림_캡션까지_본문의_모든_글자를_센다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let image = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 새_초안(&h, &owner).await;
    let 칸 = |kind: &str, text: &str| json!({ "type": kind, "content": [문단(text)] });
    let body = json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "level": 2 }, "content": [{ "type": "text", "text": "머리" }] },
        { "type": "bulletList", "content": [{ "type": "listItem", "content": [
            문단("하나"),
            { "type": "orderedList", "attrs": { "start": 1 }, "content": [
                { "type": "listItem", "content": [문단("둘")] }
            ] }
        ] }] },
        { "type": "blockquote", "content": [문단("인용")] },
        { "type": "callout", "content": [문단("콜아웃")] },
        { "type": "codeBlock", "attrs": { "language": "rust" }, "content": [{ "type": "text", "text": "let x = 1;" }] },
        { "type": "horizontalRule" },
        { "type": "table", "content": [{ "type": "tableRow", "content": [
            칸("tableHeader", "칸"),
            칸("tableCell", "두 칸")
        ] }] },
        { "type": "figure", "attrs": {
            "src": image["url"], "width": image["width"], "height": image["height"], "caption": "캡션"
        } }
    ] });

    고친다(&h, &owner, &post, "", body).await;

    let 머리 = 2;
    let 목록 = 2 + 1;
    let 인용과_콜아웃 = 2 + 3;
    let 코드 = 10;
    let 표 = 1 + 3;
    let 캡션 = 2;
    assert_eq!(
        글쓰기_기록(&h, &owner).await,
        기록(&[("2026-12-04", 머리 + 목록 + 인용과_콜아웃 + 코드 + 표 + 캡션)])
    );
}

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
async fn 발행하면_쓴_양_0으로_그날을_남긴다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let edit = json!({ "title": "글", "body": 본문("본문"), "category_id": category });
    let post = 글을_저장한다(&h, &owner, &post, edit).await.json();

    h.clock.set("2026-12-05T10:00:00+09:00");
    let reply = 발행한다(&h, &owner, &post).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(
        글쓰기_기록(&h, &owner).await,
        기록(&[("2026-12-04", 3), ("2026-12-05", 0)])
    );
}

#[sqlx::test]
async fn 거절된_저장과_발행은_기록을_남기지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let draft = 새_초안(&h, &owner).await;
    let post = 새_초안(&h, &owner).await;
    let moved = 글을_저장한다(&h, &owner, &post, json!({ "category_id": category })).await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.text());
    let 쓴_글 = json!({ "title": "쓴 제목", "body": 본문("쓴 본문") });
    let 모르는_블록 = json!({ "type": "doc", "content": [{ "type": "taskList", "content": [] }] });
    let mut 없는_글 = post.clone();
    없는_글["id"] = json!("01936f1e-0000-7000-8000-000000000000");
    let mut 쓴_글_없는_카테고리 = 쓴_글.clone();
    쓴_글_없는_카테고리["category_id"] = json!("01936f1e-0000-7000-8000-000000000000");
    let mut 쓴_글_모르는_블록 = 쓴_글.clone();
    쓴_글_모르는_블록["body"] = 모르는_블록;

    let rejected = [
        (
            글을_저장한다(&h, &owner, &moved.json(), 쓴_글_모르는_블록).await,
            "validation",
        ),
        (
            글을_저장한다(&h, &owner, &없는_글, 쓴_글.clone()).await,
            "not_found",
        ),
        (
            글을_저장한다(&h, &owner, &moved.json(), 쓴_글_없는_카테고리).await,
            "not_found",
        ),
        (
            글을_저장한다(&h, &owner, &post, 쓴_글).await,
            "version_conflict",
        ),
        (발행한다(&h, &owner, &post).await, "version_conflict"),
        (발행한다(&h, &owner, &draft).await, "category_required"),
    ];

    for (reply, code) in rejected {
        assert!(!reply.status.is_success(), "{code}: {}", reply.text());
        assert_eq!(reply.error_code(), code);
    }
    assert_eq!(글쓰기_기록(&h, &owner).await, 기록(&[]));
}

#[sqlx::test]
async fn 글을_지워도_글쓰기_기록은_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let post = 고친다(&h, &owner, &post, "지울 글", 본문("본문")).await;

    let reply = h
        .delete(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    assert_eq!(글쓰기_기록(&h, &owner).await, 기록(&[("2026-12-04", 6)]));
}

#[sqlx::test]
async fn 블로그마다_글쓰기_기록이_따로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let mine = 새_초안(&h, &owner).await;
    let theirs = 새_초안(&h, &other.owner).await;

    고친다(&h, &owner, &mine, "", 본문("가나다")).await;
    고친다(&h, &other.owner, &theirs, "", 본문("가")).await;

    assert_eq!(글쓰기_기록(&h, &owner).await, 기록(&[("2026-12-04", 3)]));
    assert_eq!(
        글쓰기_기록(&h, &other.owner).await,
        기록(&[("2026-12-04", 1)])
    );
}
