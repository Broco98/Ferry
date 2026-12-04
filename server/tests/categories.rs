//! 카테고리: 만들기, 트리, 이름 바꾸기, 지우기, 글의 카테고리.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 카테고리를 만들고 그 응답(JSON)을 돌려준다. `parent`가 있으면 그 아래에 만든다.
async fn 만든다(h: &Harness, owner: &Session, name: &str, parent: Option<&Value>) -> Value {
    let parent_id = parent.map(|p| p["id"].clone()).unwrap_or(Value::Null);
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": name, "parent_id": parent_id }))
        .await;
    assert_eq!(
        reply.status,
        StatusCode::CREATED,
        "{name}: {}",
        reply.text()
    );
    reply.json()
}

/// 카테고리 트리를 받는다.
async fn 트리(h: &Harness, owner: &Session) -> Value {
    let reply = h.get("/api/categories").session(owner).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()["categories"].clone()
}

#[sqlx::test]
async fn 만든_카테고리는_트리에_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h
        .post("/api/categories")
        .session(&owner)
        .json(json!({ "name": "개발" }))
        .await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let created = reply.json();
    assert!(created["id"].is_string());
    assert_eq!(created["number"], 1);
    assert_eq!(created["name"], "개발");
    assert_eq!(created["parent_id"], Value::Null);
    assert_eq!(created["created_at"], "2026-12-04T01:00:00Z");
    assert_eq!(
        트리(&h, &owner).await,
        json!([{
            "id": created["id"],
            "number": 1,
            "name": "개발",
            "parent_id": null,
            "created_at": "2026-12-04T01:00:00Z",
            "children": []
        }])
    );
}

/// 트리를 (이름, 카테고리 번호, 하위)로 줄인다.
fn 모양(tree: &Value) -> Value {
    Value::Array(
        tree.as_array()
            .expect("카테고리 배열")
            .iter()
            .map(|c| json!([c["name"], c["number"], 모양(&c["children"])]))
            .collect(),
    )
}

#[sqlx::test]
async fn 하위_카테고리는_상위_아래에_만든_순으로_보이고_번호는_만든_차례다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let 일상 = 만든다(&h, &owner, "일상", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    만든다(&h, &owner, "여행", Some(&일상)).await;
    만든다(&h, &owner, "TypeScript", Some(&개발)).await;
    let 소유권 = 만든다(&h, &owner, "소유권", Some(&rust)).await;

    assert_eq!(rust["parent_id"], 개발["id"]);
    assert_eq!(소유권["parent_id"], rust["id"]);
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([
            [
                "개발",
                1,
                [["Rust", 3, [["소유권", 6, []]]], ["TypeScript", 5, []]]
            ],
            ["일상", 2, [["여행", 4, []]]]
        ])
    );
}

#[sqlx::test]
async fn 세_단계_카테고리_아래에는_만들_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    let 소유권 = 만든다(&h, &owner, "소유권", Some(&rust)).await;

    let reply = h
        .post("/api/categories")
        .session(&owner)
        .json(json!({ "name": "빌림", "parent_id": 소유권["id"] }))
        .await;

    assert_eq!(
        reply.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "category_too_deep");
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([["개발", 1, [["Rust", 2, [["소유권", 3, []]]]]]])
    );
    let 다음 = 만든다(&h, &owner, "일상", None).await;
    assert_eq!(다음["number"], 4, "거절한 카테고리는 번호를 쓰지 않는다");
}

/// 카테고리를 만들려다 `validation`으로 거절당한다.
async fn 만들지_못한다(h: &Harness, owner: &Session, body: Value) {
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(body.clone())
        .await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "{body}: {}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "validation", "{body}");
}

#[sqlx::test]
async fn 같은_상위_카테고리_아래에서는_이름이_겹칠_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let 일상 = 만든다(&h, &owner, "일상", None).await;
    만든다(&h, &owner, "기록", Some(&개발)).await;

    만들지_못한다(&h, &owner, json!({ "name": "개발" })).await;
    만들지_못한다(&h, &owner, json!({ "name": " 개발 " })).await;
    만들지_못한다(
        &h,
        &owner,
        json!({ "name": "기록", "parent_id": 개발["id"] }),
    )
    .await;

    let 다른_상위 = 만든다(&h, &owner, "기록", Some(&일상)).await;
    let 맨_위 = 만든다(&h, &owner, "기록", None).await;
    assert_eq!(
        다른_상위["number"], 4,
        "거절한 카테고리는 번호를 쓰지 않는다"
    );
    assert_eq!(맨_위["number"], 5);
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([
            ["개발", 1, [["기록", 3, []]]],
            ["일상", 2, [["기록", 4, []]]],
            ["기록", 5, []]
        ])
    );
}

#[sqlx::test]
async fn 이름은_앞뒤_공백을_지우고_비어_있으면_안_된다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for name in ["", "   ", "\n\t"] {
        만들지_못한다(&h, &owner, json!({ "name": name })).await;
    }
    만들지_못한다(&h, &owner, json!({})).await;

    let created = 만든다(&h, &owner, "  개발 ", None).await;
    assert_eq!(created["name"], "개발");
    assert_eq!(created["number"], 1);
}

/// 카테고리 이름을 바꾼다.
async fn 이름을_바꾼다(h: &Harness, owner: &Session, category: &Value, name: &str) -> Reply {
    h.patch(&format!(
        "/api/categories/{}",
        category["id"].as_str().unwrap()
    ))
    .session(owner)
    .json(json!({ "name": name }))
    .await
}

#[sqlx::test]
async fn 이름을_바꿔도_카테고리_번호는_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    h.clock.advance(chrono::TimeDelta::days(1));

    let reply = 이름을_바꾼다(&h, &owner, &rust, " 러스트 ").await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let renamed = reply.json();
    assert_eq!(renamed["name"], "러스트");
    assert_eq!(renamed["id"], rust["id"]);
    assert_eq!(renamed["number"], 2);
    assert_eq!(renamed["parent_id"], 개발["id"]);
    assert_eq!(renamed["created_at"], rust["created_at"]);
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([["개발", 1, [["러스트", 2, []]]]])
    );

    let same = 이름을_바꾼다(&h, &owner, &renamed, "러스트").await;
    assert_eq!(
        same.status,
        StatusCode::OK,
        "제 이름으로 바꿔도 된다: {}",
        same.text()
    );
}

#[sqlx::test]
async fn 같은_상위_카테고리_아래의_다른_이름으로는_바꿀_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let 일상 = 만든다(&h, &owner, "일상", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    만든다(&h, &owner, "여행", Some(&일상)).await;

    for (category, name) in [(&일상, "개발"), (&rust, " "), (&일상, "")] {
        let reply = 이름을_바꾼다(&h, &owner, category, name).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation");
    }
    let 다른_상위의_이름 = 이름을_바꾼다(&h, &owner, &rust, "여행").await;
    assert_eq!(
        다른_상위의_이름.status,
        StatusCode::OK,
        "{}",
        다른_상위의_이름.text()
    );

    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([
            ["개발", 1, [["여행", 3, []]]],
            ["일상", 2, [["여행", 4, []]]]
        ])
    );
}

/// 카테고리를 지운다.
async fn 지운다(h: &Harness, owner: &Session, category: &Value) -> Reply {
    h.delete(&format!(
        "/api/categories/{}",
        category["id"].as_str().unwrap()
    ))
    .session(owner)
    .await
}

#[sqlx::test]
async fn 지운_카테고리는_트리에서_사라지고_그_번호는_다시_쓰지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    만든다(&h, &owner, "개발", None).await;
    let 일상 = 만든다(&h, &owner, "일상", None).await;

    let reply = 지운다(&h, &owner, &일상).await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    assert_eq!(모양(&트리(&h, &owner).await), json!([["개발", 1, []]]));
    let 다시_만든_일상 = 만든다(&h, &owner, "일상", None).await;
    assert_eq!(다시_만든_일상["number"], 3);

    let again = 지운다(&h, &owner, &일상).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND, "{}", again.text());
    assert_eq!(again.error_code(), "not_found");
    let renamed = 이름을_바꾼다(&h, &owner, &일상, "지운 카테고리").await;
    assert_eq!(renamed.status, StatusCode::NOT_FOUND, "{}", renamed.text());
    assert_eq!(renamed.error_code(), "not_found");
    let child = h
        .post("/api/categories")
        .session(&owner)
        .json(json!({ "name": "여행", "parent_id": 일상["id"] }))
        .await;
    assert_eq!(child.status, StatusCode::NOT_FOUND, "{}", child.text());
    assert_eq!(child.error_code(), "not_found");
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([["개발", 1, []], ["일상", 3, []]])
    );
}

#[sqlx::test]
async fn 하위_카테고리가_있는_카테고리는_지울_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    let 소유권 = 만든다(&h, &owner, "소유권", Some(&rust)).await;

    for category in [&개발, &rust] {
        let reply = 지운다(&h, &owner, category).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.text());
        assert_eq!(reply.error_code(), "category_in_use");
    }
    assert_eq!(
        모양(&트리(&h, &owner).await),
        json!([["개발", 1, [["Rust", 2, [["소유권", 3, []]]]]]])
    );

    // 아래부터 지우면 모두 지울 수 있다.
    for category in [&소유권, &rust, &개발] {
        let reply = 지운다(&h, &owner, category).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    }
    assert_eq!(트리(&h, &owner).await, json!([]));
}

// 글의 카테고리

/// 새 초안을 만들고 그 응답(JSON)을 돌려준다.
async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// 글의 제목, 본문, 카테고리를 저장한다(자동 저장이 보내는 요청).
async fn 저장한다(h: &Harness, owner: &Session, post: &Value, category_id: Value) -> Reply {
    h.put(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(owner)
        .json(json!({
            "title": post["title"],
            "body": post["body"],
            "category_id": category_id,
            "version": post["version"]
        }))
        .await
}

/// 글을 다시 연다.
async fn 다시_연다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .get(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 쓰는_동안_글의_카테고리를_고르거나_비울_수_있다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let rust = 만든다(&h, &owner, "Rust", Some(&개발)).await;
    let post = 새_초안(&h, &owner).await;

    let 골랐다 = 저장한다(&h, &owner, &post, rust["id"].clone()).await;
    assert_eq!(골랐다.status, StatusCode::OK, "{}", 골랐다.text());
    assert_eq!(골랐다.json()["category_id"], rust["id"]);
    assert_eq!(
        다시_연다(&h, &owner, &post).await["category_id"],
        rust["id"]
    );

    let 비웠다 = 저장한다(&h, &owner, &골랐다.json(), Value::Null).await;
    assert_eq!(비웠다.status, StatusCode::OK, "{}", 비웠다.text());
    assert_eq!(비웠다.json()["category_id"], Value::Null);
    assert_eq!(
        다시_연다(&h, &owner, &post).await["category_id"],
        Value::Null
    );
}

#[sqlx::test]
async fn 카테고리를_지우면_그_카테고리에_있던_초안의_카테고리가_빈다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;
    let 일상 = 만든다(&h, &owner, "일상", None).await;
    let mut 개발_글들 = vec![];
    for _ in 0..2 {
        let post = 새_초안(&h, &owner).await;
        let saved = 저장한다(&h, &owner, &post, 개발["id"].clone()).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
        개발_글들.push(saved.json());
    }
    let 일상_글 = 저장한다(&h, &owner, &새_초안(&h, &owner).await, 일상["id"].clone())
        .await
        .json();

    let reply = 지운다(&h, &owner, &개발).await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    for post in &개발_글들 {
        let now = 다시_연다(&h, &owner, post).await;
        assert_eq!(now["category_id"], Value::Null);
        assert_eq!(now["title"], post["title"]);
        assert_eq!(now["body"], post["body"]);
    }
    assert_eq!(
        다시_연다(&h, &owner, &일상_글).await["category_id"],
        일상["id"]
    );

    // 지운 카테고리는 글의 카테고리로 고를 수 없다.
    let 지운_카테고리로 = 저장한다(&h, &owner, &개발_글들[0], 개발["id"].clone()).await;
    assert_eq!(
        지운_카테고리로.status,
        StatusCode::NOT_FOUND,
        "{}",
        지운_카테고리로.text()
    );
    assert_eq!(지운_카테고리로.error_code(), "not_found");
}

// 블로그 격리

#[sqlx::test]
async fn 다른_블로그의_카테고리는_고치거나_지우거나_그_아래에_만들_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let 개발 = 만든다(&h, &owner, "개발", None).await;

    let rename = 이름을_바꾼다(&h, &other.owner, &개발, "남의 카테고리").await;
    let delete = 지운다(&h, &other.owner, &개발).await;
    let child = h
        .post("/api/categories")
        .session(&other.owner)
        .json(json!({ "name": "Rust", "parent_id": 개발["id"] }))
        .await;

    for reply in [rename, delete, child] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.text());
        assert_eq!(reply.error_code(), "not_found");
    }
    assert_eq!(트리(&h, &other.owner).await, json!([]));
    assert_eq!(모양(&트리(&h, &owner).await), json!([["개발", 1, []]]));
}

#[sqlx::test]
async fn 다른_블로그의_카테고리는_글의_카테고리로_고를_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let 남의_카테고리 = 만든다(&h, &other.owner, "남의 개발", None).await;
    let post = 새_초안(&h, &owner).await;

    let reply = 저장한다(&h, &owner, &post, 남의_카테고리["id"].clone()).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.text());
    assert_eq!(reply.error_code(), "not_found");
    assert_eq!(다시_연다(&h, &owner, &post).await, post, "글은 그대로다");
}

#[sqlx::test]
async fn 카테고리_번호는_블로그마다_1부터_매긴다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    만든다(&h, &owner, "개발", None).await;
    만든다(&h, &owner, "일상", None).await;

    let 남의_첫_카테고리 = 만든다(&h, &other.owner, "개발", None).await;

    assert_eq!(남의_첫_카테고리["number"], 1);
    assert_eq!(만든다(&h, &owner, "여행", None).await["number"], 3);
}

#[sqlx::test]
async fn 로그인하지_않으면_카테고리_api를_부를_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let id = "01936f1e-0000-7000-8000-000000000000";

    let replies = [
        h.get("/api/categories").await,
        h.post("/api/categories")
            .json(json!({ "name": "개발" }))
            .await,
        h.patch(&format!("/api/categories/{id}"))
            .json(json!({ "name": "개발" }))
            .await,
        h.delete(&format!("/api/categories/{id}")).await,
    ];

    for reply in replies {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.text());
        assert_eq!(reply.error_code(), "unauthorized");
    }
}

#[sqlx::test]
async fn 없는_카테고리는_not_found다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for id in ["01936f1e-0000-7000-8000-000000000000", "카테고리-아님"] {
        let path = format!("/api/categories/{id}");
        let rename = h
            .patch(&path)
            .session(&owner)
            .json(json!({ "name": "개발" }))
            .await;
        let delete = h.delete(&path).session(&owner).await;
        for reply in [rename, delete] {
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{id}: {}",
                reply.text()
            );
            assert_eq!(reply.error_code(), "not_found");
        }
    }
    let child = h
        .post("/api/categories")
        .session(&owner)
        .json(json!({ "name": "Rust", "parent_id": "01936f1e-0000-7000-8000-000000000000" }))
        .await;
    assert_eq!(child.status, StatusCode::NOT_FOUND, "{}", child.text());
    assert_eq!(child.error_code(), "not_found");
}
