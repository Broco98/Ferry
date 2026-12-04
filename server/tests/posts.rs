//! 글: 초안 만들기, 자동 저장, 글 목록, 지우기, 본문 검사.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 이 티켓의 글쓰기 화면이 내놓을 수 있는 모든 것이 든 본문: 문단, 제목 1~3단계, 줄바꿈, 글자 서식 여섯 가지.
/// Tiptap이 내놓는 모양 그대로다(링크 마크의 target·rel·class 포함).
fn 서식이_다_든_본문() -> Value {
    json!({
        "type": "doc",
        "content": [
            { "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "제목 하나" }] },
            { "type": "heading", "attrs": { "level": 2 }, "content": [{ "type": "text", "text": "제목 둘" }] },
            { "type": "heading", "attrs": { "level": 3 }, "content": [{ "type": "text", "text": "제목 셋" }] },
            {
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "굵게", "marks": [{ "type": "bold" }] },
                    { "type": "text", "text": " 기울임", "marks": [{ "type": "italic" }] },
                    { "type": "text", "text": " 밑줄", "marks": [{ "type": "underline" }] },
                    { "type": "text", "text": " 취소선", "marks": [{ "type": "strike" }] },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "let x = 1;", "marks": [{ "type": "code" }] },
                    { "type": "text", "text": " 그리고 " },
                    {
                        "type": "text",
                        "text": "링크",
                        "marks": [
                            { "type": "bold" },
                            {
                                "type": "link",
                                "attrs": {
                                    "href": "https://example.com/글?a=1",
                                    "target": "_blank",
                                    "rel": "noopener noreferrer nofollow",
                                    "class": null,
                                    "title": null
                                }
                            }
                        ]
                    },
                    { "type": "text", "text": " 메일", "marks": [{ "type": "link", "attrs": { "href": "mailto:broco@example.com" } }] },
                    { "type": "text", "text": " http", "marks": [{ "type": "link", "attrs": { "href": "http://example.com" } }] }
                ]
            },
            { "type": "paragraph" }
        ]
    })
}

/// 새 초안을 만들고 그 응답(JSON)을 돌려준다.
async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 새_글은_빈_초안이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h.post("/api/posts").session(&owner).await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let post = reply.json();
    assert_eq!(post["state"], "draft");
    assert_eq!(post["title"], "");
    assert_eq!(post["body"]["type"], "doc");
    assert_eq!(post["category_id"], serde_json::Value::Null);
    assert!(post["id"].is_string());
    assert!(post["version"].is_number());
}

#[sqlx::test]
async fn 저절로_저장한_글은_다시_열어도_남아_있다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let path = format!("/api/posts/{}", post["id"].as_str().unwrap());

    let saved = h
        .put(&path)
        .session(&owner)
        .json(json!({ "title": "첫 글", "body": 서식이_다_든_본문(), "version": post["version"] }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());

    let reopened = h.get(&path).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::OK, "{}", reopened.text());
    let reopened = reopened.json();
    assert_eq!(reopened["title"], "첫 글");
    assert_eq!(reopened["body"], 서식이_다_든_본문());
    assert_eq!(reopened["state"], "draft");
    assert_eq!(reopened, saved.json(), "저장 응답이 저장한 글이다");
}

#[sqlx::test]
async fn 저장할_때마다_version이_오르고_고친_때가_바뀐다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let path = format!("/api/posts/{}", post["id"].as_str().unwrap());

    h.clock.set("2026-12-04T11:30:00+09:00");
    let first = h
        .put(&path)
        .session(&owner)
        .json(json!({ "title": "하나", "body": post["body"], "version": post["version"] }))
        .await
        .json();
    let second = h
        .put(&path)
        .session(&owner)
        .json(json!({ "title": "둘", "body": post["body"], "version": first["version"] }))
        .await
        .json();

    let version = |p: &Value| p["version"].as_i64().unwrap();
    assert!(version(&first) > version(&post));
    assert!(version(&second) > version(&first));
    assert_eq!(first["created_at"], post["created_at"]);
    assert_eq!(first["updated_at"], "2026-12-04T02:30:00Z");
}

/// 글 목록의 (id, 제목, 상태)
fn 목록(reply: &Reply) -> Vec<(String, String, String)> {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()["posts"]
        .as_array()
        .expect("posts 배열")
        .iter()
        .map(|p| {
            (
                p["id"].as_str().unwrap().to_owned(),
                p["title"].as_str().unwrap().to_owned(),
                p["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[sqlx::test]
async fn 글_목록은_최근_고친_순이고_상태를_함께_준다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let first = 새_초안(&h, &owner).await;
    h.clock.advance(chrono::TimeDelta::minutes(1));
    let second = 새_초안(&h, &owner).await;
    h.clock.advance(chrono::TimeDelta::minutes(1));
    let saved = h
        .put(&format!("/api/posts/{}", first["id"].as_str().unwrap()))
        .session(&owner)
        .json(json!({ "title": "먼저 만든 글", "body": 서식이_다_든_본문(), "version": first["version"] }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());

    let all = h.get("/api/posts").session(&owner).await;
    let drafts = h.get("/api/posts?state=draft").session(&owner).await;
    let public = h.get("/api/posts?state=public").session(&owner).await;

    let id = |p: &Value| p["id"].as_str().unwrap().to_owned();
    let expected = vec![
        (id(&first), "먼저 만든 글".to_owned(), "draft".to_owned()),
        (id(&second), "".to_owned(), "draft".to_owned()),
    ];
    assert_eq!(목록(&all), expected);
    assert_eq!(목록(&drafts), expected);
    assert_eq!(목록(&public), vec![]);
}

#[sqlx::test]
async fn 모르는_상태로_거르면_validation이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h.get("/api/posts?state=published").session(&owner).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.text());
    assert_eq!(reply.error_code(), "validation");
}

#[sqlx::test]
async fn 지운_초안은_목록에서_사라지고_다시_열_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let kept = 새_초안(&h, &owner).await;
    let post = 새_초안(&h, &owner).await;
    let path = format!("/api/posts/{}", post["id"].as_str().unwrap());

    let deleted = h.delete(&path).session(&owner).await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    let reopened = h.get(&path).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::NOT_FOUND);
    assert_eq!(reopened.error_code(), "not_found");
    let ids: Vec<_> = 목록(&h.get("/api/posts").session(&owner).await)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    assert_eq!(ids, vec![kept["id"].as_str().unwrap().to_owned()]);

    let again = h.delete(&path).session(&owner).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    assert_eq!(again.error_code(), "not_found");
}

#[sqlx::test]
async fn 다른_블로그의_글은_열거나_고치거나_지울_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let post = 새_초안(&h, &owner).await;
    let path = format!("/api/posts/{}", post["id"].as_str().unwrap());

    let read = h.get(&path).session(&other.owner).await;
    let update = h
        .put(&path)
        .session(&other.owner)
        .json(
            json!({ "title": "남의 글", "body": 서식이_다_든_본문(), "version": post["version"] }),
        )
        .await;
    let delete = h.delete(&path).session(&other.owner).await;

    for reply in [read, update, delete] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.text());
        assert_eq!(reply.error_code(), "not_found");
    }
    assert_eq!(
        목록(&h.get("/api/posts").session(&other.owner).await),
        vec![]
    );
    assert_eq!(
        h.get(&path).session(&owner).await.json(),
        post,
        "주인의 글은 그대로다"
    );
}

#[sqlx::test]
async fn 없는_글은_not_found다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for path in [
        "/api/posts/01936f1e-0000-7000-8000-000000000000",
        "/api/posts/글-아님",
    ] {
        let reply = h.get(path).session(&owner).await;
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "{path}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "not_found");
    }
}

#[sqlx::test]
async fn 로그인하지_않으면_글_api를_부를_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let list = h.get("/api/posts").await;
    let create = h.post("/api/posts").await;

    for reply in [list, create] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.text());
        assert_eq!(reply.error_code(), "unauthorized");
    }
}

/// 본문을 저장하려다 `validation`으로 거절당하고, 글은 그대로인지 본다.
async fn 저장하지_못한다(h: &Harness, owner: &Session, post: &Value, body: Value) {
    let path = format!("/api/posts/{}", post["id"].as_str().unwrap());
    let reply = h
        .put(&path)
        .session(owner)
        .json(json!({ "title": "고친 제목", "body": body, "version": post["version"] }))
        .await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "{body}: {}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "validation", "{body}");

    let now = h.get(&path).session(owner).await.json();
    assert_eq!(&now, post, "거절한 저장은 글을 바꾸지 않는다: {body}");
}

fn 문단(content: Value) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": content }] })
}

#[sqlx::test]
async fn 모르는_노드나_마크가_든_본문은_validation으로_거절한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let 모르는_블록 = json!({ "type": "doc", "content": [
        { "type": "paragraph", "content": [{ "type": "text", "text": "앞" }] },
        { "type": "taskList", "content": [] }
    ]});
    let 모르는_글자_노드 = 문단(json!([{ "type": "mention", "attrs": { "id": "broco" } }]));
    let 모르는_마크 = 문단(json!([
        { "type": "text", "text": "형광펜", "marks": [{ "type": "highlight" }] }
    ]));
    let 제목_4단계 = json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "level": 4 }, "content": [{ "type": "text", "text": "넷" }] }
    ]});
    let 문단_밖의_글자 =
        json!({ "type": "doc", "content": [{ "type": "text", "text": "맨 글자" }] });
    let 문서가_아님 = json!({ "type": "paragraph", "content": [] });
    let 모양이_다름 = json!(["doc"]);

    for body in [
        모르는_블록,
        모르는_글자_노드,
        모르는_마크,
        제목_4단계,
        문단_밖의_글자,
        문서가_아님,
        모양이_다름,
    ] {
        저장하지_못한다(&h, &owner, &post, body).await;
    }
}

#[sqlx::test]
async fn 링크는_http_https_mailto만_받는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    for href in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "ftp://example.com/file",
        "/상대/주소",
        "example.com",
        "",
    ] {
        let link = json!([
            { "type": "text", "text": "링크", "marks": [{ "type": "link", "attrs": { "href": href } }] }
        ]);
        저장하지_못한다(&h, &owner, &post, 문단(link)).await;
    }
    let 주소_없는_링크 = 문단(json!([
        { "type": "text", "text": "링크", "marks": [{ "type": "link" }] }
    ]));
    저장하지_못한다(&h, &owner, &post, 주소_없는_링크).await;
}
