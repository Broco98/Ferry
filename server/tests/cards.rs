//! 영감 카드: 만들기, 읽기, 고치기, 지우기, 메모 검사, 태그, 카드 목록과 커서.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 메모 에디터가 내놓는 문서: 문단과 글자와 줄바꿈뿐이다. 끝의 빈 문단도 Tiptap이 내놓는 모양 그대로다.
fn 메모(lines: &[&str]) -> Value {
    let paragraphs: Vec<Value> = lines
        .iter()
        .map(|line| {
            if line.is_empty() {
                json!({ "type": "paragraph" })
            } else {
                json!({ "type": "paragraph", "content": [{ "type": "text", "text": line }] })
            }
        })
        .collect();
    json!({ "type": "doc", "content": paragraphs })
}

/// 줄바꿈(hardBreak)이 든 메모.
fn 줄바꿈이_든_메모() -> Value {
    json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "버스에서 떠오른 생각" },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "Rust로 블로그 만들기" }
                ]
            },
            { "type": "paragraph" },
            { "type": "paragraph", "content": [{ "type": "text", "text": "다음 문단" }] }
        ]
    })
}

/// 카드를 만들고 그 응답(JSON)을 돌려준다.
async fn 카드를_만든다(h: &Harness, owner: &Session, card: Value) -> Value {
    let reply = h.post("/api/cards").session(owner).json(card).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

fn 주소(card: &Value) -> String {
    format!("/api/cards/{}", card["id"].as_str().expect("카드 id"))
}

#[sqlx::test]
async fn 만든_카드는_다시_열면_제목_태그_메모가_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = h
        .post("/api/cards")
        .session(&owner)
        .json(json!({ "title": "블로그 아이디어", "tags": ["rust", "블로그"], "memo": 줄바꿈이_든_메모() }))
        .await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let card = reply.json();
    assert_eq!(card["title"], "블로그 아이디어");
    assert_eq!(card["tags"], json!(["rust", "블로그"]));
    assert_eq!(card["memo"], 줄바꿈이_든_메모());
    assert_eq!(card["created_at"], "2026-12-04T01:00:00Z");
    assert_eq!(card["updated_at"], "2026-12-04T01:00:00Z");
    assert!(card["version"].is_number());

    let reopened = h.get(&주소(&card)).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::OK, "{}", reopened.text());
    assert_eq!(reopened.json(), card);
}

#[sqlx::test]
async fn 제목이_비어_있으면_카드를_만들지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for title in ["", "   "] {
        let reply = h
            .post("/api/cards")
            .session(&owner)
            .json(json!({ "title": title, "tags": [], "memo": 메모(&["메모만 있다"]) }))
            .await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "제목 {title:?}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation");
    }
}

/// 문단 하나에 이 노드 하나를 넣은 메모.
fn 문단_안에(node: Value) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [node] }] })
}

/// 메모가 가질 수 없는 것들: 문단, 글자, 줄바꿈 밖의 노드와 모든 마크. (이름, 메모)
fn 메모에_둘_수_없는_것들() -> Vec<(&'static str, Value)> {
    let text_with =
        |mark: Value| 문단_안에(json!({ "type": "text", "text": "글자", "marks": [mark] }));
    vec![
        (
            "제목",
            json!({ "type": "doc", "content": [{ "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "제목" }] }] }),
        ),
        (
            "글머리 목록",
            json!({ "type": "doc", "content": [{ "type": "bulletList", "content": [{ "type": "listItem", "content": [{ "type": "paragraph" }] }] }] }),
        ),
        (
            "인용",
            json!({ "type": "doc", "content": [{ "type": "blockquote", "content": [{ "type": "paragraph" }] }] }),
        ),
        ("굵게", text_with(json!({ "type": "bold" }))),
        ("기울임", text_with(json!({ "type": "italic" }))),
        ("인라인 코드", text_with(json!({ "type": "code" }))),
        // 링크와 그림은 뒤 티켓에서 허락한다.
        (
            "링크",
            text_with(json!({ "type": "link", "attrs": { "href": "https://example.com" } })),
        ),
        (
            "그림",
            문단_안에(json!({ "type": "image", "attrs": { "src": "/media/a.png" } })),
        ),
        (
            "모르는 노드",
            문단_안에(json!({ "type": "mention", "attrs": { "id": "broco" } })),
        ),
        ("문서가 아님", json!({ "type": "paragraph", "content": [] })),
        ("JSON 문서 모양이 아님", json!("그냥 글자")),
    ]
}

#[sqlx::test]
async fn 메모에_문단_글자_줄바꿈_밖의_것이_있으면_카드를_만들지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for (name, memo) in 메모에_둘_수_없는_것들() {
        let reply = h
            .post("/api/cards")
            .session(&owner)
            .json(json!({ "title": "카드", "tags": [], "memo": memo }))
            .await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation", "{name}");
    }
}

#[sqlx::test]
async fn 태그는_앞뒤_공백을_지우고_한_카드_안에서_겹치지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "카드", "tags": ["  rust ", "블로그", "rust", "", "   ", "블로그 ", "Rust"], "memo": 메모(&[""]) }),
    )
    .await;

    // 빈 태그는 버리고, 붙인 차례대로 처음 것만 남긴다. 대소문자는 다른 태그다.
    assert_eq!(card["tags"], json!(["rust", "블로그", "Rust"]));
    let reopened = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(reopened["tags"], json!(["rust", "블로그", "Rust"]));
}

#[sqlx::test]
async fn 카드를_고치면_다시_열어도_고친_내용이고_고칠_때마다_version이_오른다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "2026-12-04 10:00", "tags": [], "memo": 메모(&["처음 메모"]) }),
    )
    .await;

    h.clock.set("2026-12-04T11:30:00+09:00");
    let first = h
        .put(&주소(&card))
        .session(&owner)
        .json(json!({
            "title": "제목을 붙였다",
            "tags": [" 생각 ", "생각", "글감"],
            "memo": 줄바꿈이_든_메모(),
            "version": card["version"],
        }))
        .await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.text());
    let first = first.json();
    h.clock.set("2026-12-04T12:00:00+09:00");
    let second = h
        .put(&주소(&card))
        .session(&owner)
        .json(json!({ "title": "제목을 붙였다", "tags": ["글감"], "memo": 줄바꿈이_든_메모(), "version": first["version"] }))
        .await;
    assert_eq!(second.status, StatusCode::OK, "{}", second.text());
    let second = second.json();

    assert_eq!(first["title"], "제목을 붙였다");
    assert_eq!(first["tags"], json!(["생각", "글감"]));
    assert_eq!(first["memo"], 줄바꿈이_든_메모());
    assert_eq!(first["created_at"], card["created_at"]);
    assert_eq!(first["updated_at"], "2026-12-04T02:30:00Z");
    assert_eq!(second["tags"], json!(["글감"]));
    assert_eq!(second["updated_at"], "2026-12-04T03:00:00Z");
    let version = |c: &Value| c["version"].as_i64().unwrap();
    assert!(version(&first) > version(&card));
    assert!(version(&second) > version(&first));

    let reopened = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(reopened, second, "고친 응답이 저장한 카드다");
}

#[sqlx::test]
async fn 고칠_때도_빈_제목이나_허락하지_않는_메모는_저장하지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "그대로", "tags": ["태그"], "memo": 메모(&["그대로"]) }),
    )
    .await;

    let mut attempts = vec![("빈 제목", json!(""), 메모(&["새 메모"]))];
    for (name, memo) in 메모에_둘_수_없는_것들() {
        attempts.push((name, json!("새 제목"), memo));
    }
    for (name, title, memo) in attempts {
        let reply = h
            .put(&주소(&card))
            .session(&owner)
            .json(json!({ "title": title, "tags": [], "memo": memo, "version": card["version"] }))
            .await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation", "{name}");
    }
    let reopened = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(reopened, card, "카드가 그대로다");
}

#[sqlx::test]
async fn 지운_카드는_다시_열거나_고칠_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let kept = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "남길 카드", "tags": [], "memo": 메모(&[""]) }),
    )
    .await;
    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "지울 카드", "tags": [], "memo": 메모(&[""]) }),
    )
    .await;

    let deleted = h.delete(&주소(&card)).session(&owner).await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    let reopened = h.get(&주소(&card)).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::NOT_FOUND);
    assert_eq!(reopened.error_code(), "not_found");
    let saved = h
        .put(&주소(&card))
        .session(&owner)
        .json(json!({ "title": "되살리기", "tags": [], "memo": 메모(&[""]), "version": card["version"] }))
        .await;
    assert_eq!(
        saved.status,
        StatusCode::NOT_FOUND,
        "고쳐서 되살리지 않는다: {}",
        saved.text()
    );
    let again = h.delete(&주소(&card)).session(&owner).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    assert_eq!(again.error_code(), "not_found");

    let kept_reply = h.get(&주소(&kept)).session(&owner).await;
    assert_eq!(kept_reply.status, StatusCode::OK, "다른 카드는 그대로다");
}

/// 카드 목록 한 쪽: (카드 제목들, 다음 커서)
fn 목록(reply: &Reply) -> (Vec<String>, Option<String>) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let body = reply.json();
    let titles = body["cards"]
        .as_array()
        .expect("cards 배열")
        .iter()
        .map(|c| c["title"].as_str().unwrap().to_owned())
        .collect();
    let cursor = body["next_cursor"].as_str().map(str::to_owned);
    (titles, cursor)
}

fn 카드_제목들(numbers: impl Iterator<Item = usize>) -> Vec<String> {
    numbers.map(|n| format!("카드 {n}")).collect()
}

#[sqlx::test]
async fn 카드_목록은_최근_만든_순으로_50개씩_주고_커서로_다음을_받는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    // 카드 1~52를 1분 간격으로 만든다. 카드 2와 3은 같은 때에 만들어 쪽 경계에 둔다.
    let mut cards = Vec::new();
    for n in 1..=52 {
        if n != 3 {
            h.clock.advance(chrono::TimeDelta::minutes(1));
        }
        cards.push(
            카드를_만든다(
                &h,
                &owner,
                json!({ "title": format!("카드 {n}"), "tags": [], "memo": 메모(&[""]) }),
            )
            .await,
        );
    }
    // 고친 순이 아니라 만든 순이다: 카드 10을 마지막에 고쳐도 자리가 그대로다.
    let tenth = &cards[9];
    h.clock.advance(chrono::TimeDelta::minutes(1));
    let saved = h
        .put(&주소(tenth))
        .session(&owner)
        .json(json!({ "title": "카드 10", "tags": ["고침"], "memo": 메모(&["고쳤다"]), "version": tenth["version"] }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());

    let (first, cursor) = 목록(&h.get("/api/cards").session(&owner).await);
    let cursor = cursor.expect("다음 쪽이 있다");
    let (second, end) = 목록(
        &h.get(&format!("/api/cards?cursor={cursor}"))
            .session(&owner)
            .await,
    );

    assert_eq!(first.len(), 50);
    assert_eq!(first[..49], 카드_제목들((4..=52).rev()));
    assert_eq!(second.len(), 2);
    assert_eq!(second[1], "카드 1");
    let mut tied = vec![first[49].clone(), second[0].clone()];
    tied.sort();
    assert_eq!(
        tied,
        카드_제목들([2, 3].into_iter()),
        "같은 때에 만든 카드도 빠지거나 겹치지 않는다"
    );
    assert_eq!(end, None, "마지막 쪽이다");
}

#[sqlx::test]
async fn 카드가_50개_이하면_다음_커서가_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    assert_eq!(
        목록(&h.get("/api/cards").session(&owner).await),
        (vec![], None)
    );

    for n in 1..=50 {
        h.clock.advance(chrono::TimeDelta::minutes(1));
        카드를_만든다(
            &h,
            &owner,
            json!({ "title": format!("카드 {n}"), "tags": [], "memo": 메모(&[""]) }),
        )
        .await;
    }

    let (cards, cursor) = 목록(&h.get("/api/cards").session(&owner).await);
    assert_eq!(cards, 카드_제목들((1..=50).rev()));
    assert_eq!(cursor, None);
}

#[sqlx::test]
async fn 카드_목록의_한_줄은_제목_태그와_메모의_글자를_보여_준다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "블로그 아이디어", "tags": ["rust", "블로그"], "memo": 줄바꿈이_든_메모() }),
    )
    .await;

    h.clock.advance(chrono::TimeDelta::minutes(1));
    let long = "가".repeat(150) + &"나".repeat(150);
    카드를_만든다(
        &h,
        &owner,
        json!({ "title": "긴 메모", "tags": [], "memo": 메모(&[&long]) }),
    )
    .await;

    let list = h.get("/api/cards").session(&owner).await.json();

    let item = &list["cards"][1];
    assert_eq!(item["id"], card["id"]);
    assert_eq!(item["title"], "블로그 아이디어");
    assert_eq!(item["tags"], json!(["rust", "블로그"]));
    assert_eq!(
        item["memo_preview"],
        "버스에서 떠오른 생각\nRust로 블로그 만들기\n\n다음 문단"
    );
    assert_eq!(item["created_at"], card["created_at"]);
    assert_eq!(item["updated_at"], card["updated_at"]);
    // 긴 메모는 앞의 200자만 보인다.
    assert_eq!(
        list["cards"][0]["memo_preview"],
        "가".repeat(150) + &"나".repeat(50)
    );
}

#[sqlx::test]
async fn 다른_블로그의_카드는_열거나_고치거나_지울_수_없고_목록에도_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let card = 카드를_만든다(
        &h,
        &owner,
        json!({ "title": "내 카드", "tags": ["비밀"], "memo": 메모(&["주인만 본다"]) }),
    )
    .await;
    let other = h.another_blog().await;

    let read = h.get(&주소(&card)).session(&other.owner).await;
    let saved = h
        .put(&주소(&card))
        .session(&other.owner)
        .json(json!({ "title": "남의 카드 고치기", "tags": [], "memo": 메모(&[""]), "version": card["version"] }))
        .await;
    let deleted = h.delete(&주소(&card)).session(&other.owner).await;
    let list = h.get("/api/cards").session(&other.owner).await;

    for (what, reply) in [("열기", &read), ("고치기", &saved), ("지우기", &deleted)] {
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "{what}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "not_found", "{what}");
    }
    assert_eq!(목록(&list), (vec![], None));
    let mine = h.get(&주소(&card)).session(&owner).await.json();
    assert_eq!(mine, card, "내 카드는 그대로다");
}

#[sqlx::test]
async fn 없는_카드나_카드_id가_아닌_주소는_not_found다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for path in [
        "/api/cards/01a241eb-1ec8-77ef-88c0-3ce6e1032b21",
        "/api/cards/abc",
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
async fn 로그인하지_않으면_카드를_보거나_만들_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let list = h.get("/api/cards").await;
    let created = h
        .post("/api/cards")
        .json(json!({ "title": "카드", "tags": [], "memo": 메모(&[""]) }))
        .await;

    for reply in [list, created] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.text());
        assert_eq!(reply.error_code(), "unauthorized");
    }
}

#[sqlx::test]
async fn 읽지_못하는_커서는_validation이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for cursor in [
        "abc",
        "123_456",
        "",
        "2026-12-04_01a241eb-1ec8-77ef-88c0-3ce6e1032b21",
    ] {
        let reply = h
            .get(&format!("/api/cards?cursor={cursor}"))
            .session(&owner)
            .await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "커서 {cursor:?}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation");
    }
}
