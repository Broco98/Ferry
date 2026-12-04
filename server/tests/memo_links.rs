//! 영감 카드 메모의 링크와 링크 미리보기: 메모에 넣을 수 있고, http·https 주소만 받는다.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 글자(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

/// 링크가 걸린 글자. Tiptap의 링크 마크는 href 말고도 target, rel, class를 담아 온다.
fn 링크(text: &str, href: &str) -> Value {
    json!({
        "type": "text",
        "text": text,
        "marks": [{
            "type": "link",
            "attrs": { "href": href, "target": "_blank", "rel": "noopener noreferrer nofollow", "class": null }
        }]
    })
}

fn 문단(content: Vec<Value>) -> Value {
    json!({ "type": "paragraph", "content": content })
}

/// 링크 미리보기 노드. 가져오지 못한 속성은 null이다(메모 에디터가 내놓는 모양).
fn 링크_미리보기(
    url: &str,
    title: Option<&str>,
    image_url: Option<&str>,
    site_name: Option<&str>,
) -> Value {
    json!({
        "type": "linkPreview",
        "attrs": { "url": url, "title": title, "image_url": image_url, "site_name": site_name }
    })
}

fn 메모(blocks: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": blocks })
}

/// 링크 두 개와 링크 미리보기 두 개(하나는 가져오지 못해 주소만 남은 것)가 든 메모.
fn 링크가_든_메모() -> Value {
    메모(vec![
        문단(vec![
            글자("읽을 글: "),
            링크("https://example.com/rust", "https://example.com/rust"),
        ]),
        링크_미리보기(
            "https://example.com/rust",
            Some("Rust로 블로그 만들기"),
            Some("https://example.com/og/rust.png"),
            Some("예시 블로그"),
        ),
        문단(vec![
            링크("옛 글", "http://old.example.com/post/1"),
            글자(" 도 같이"),
        ]),
        링크_미리보기("http://old.example.com/post/1", None, None, None),
        json!({ "type": "paragraph" }),
    ])
}

async fn 카드를_만들어_본다(h: &Harness, owner: &Session, memo: Value) -> Reply {
    h.post("/api/cards")
        .session(owner)
        .json(json!({ "title": "링크 모음", "tags": [], "memo": memo }))
        .await
}

#[sqlx::test]
async fn 메모에_링크와_링크_미리보기를_여러_개_넣을_수_있다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let reply = 카드를_만들어_본다(&h, &owner, 링크가_든_메모()).await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let card = reply.json();
    let id = card["id"].as_str().unwrap();
    let reopened = h
        .get(&format!("/api/cards/{id}"))
        .session(&owner)
        .await
        .json();
    assert_eq!(reopened["memo"], 링크가_든_메모());
}

/// 메모가 받지 않는 링크와 링크 미리보기. (이름, 메모)
fn 받지_않는_링크들() -> Vec<(&'static str, Value)> {
    let 링크_하나 = |href: Value| {
        메모(vec![문단(vec![json!({
            "type": "text",
            "text": "링크",
            "marks": [{ "type": "link", "attrs": { "href": href } }]
        })])])
    };
    let 미리보기_하나 =
        |attrs: Value| 메모(vec![json!({ "type": "linkPreview", "attrs": attrs })]);
    vec![
        ("javascript 링크", 링크_하나(json!("javascript:alert(1)"))),
        ("mailto 링크", 링크_하나(json!("mailto:broco@example.com"))),
        ("상대 주소 링크", 링크_하나(json!("/admin"))),
        ("주소 없는 링크", 링크_하나(Value::Null)),
        (
            "주소 없는 링크 미리보기",
            미리보기_하나(json!({ "title": "제목만" })),
        ),
        (
            "javascript 링크 미리보기",
            미리보기_하나(json!({ "url": "javascript:alert(1)" })),
        ),
        (
            "대표 그림이 data 주소",
            미리보기_하나(
                json!({ "url": "https://example.com/", "image_url": "data:image/png;base64,AAAA" }),
            ),
        ),
        (
            "제목이 글자가 아님",
            미리보기_하나(json!({ "url": "https://example.com/", "title": 42 })),
        ),
        (
            "문단 안의 링크 미리보기",
            메모(vec![문단(vec![링크_미리보기(
                "https://example.com/",
                None,
                None,
                None,
            )])]),
        ),
    ]
}

#[sqlx::test]
async fn 메모의_링크와_링크_미리보기는_http와_https_주소만_받는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for (name, memo) in 받지_않는_링크들() {
        let reply = 카드를_만들어_본다(&h, &owner, memo).await;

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
async fn 링크_미리보기의_제목도_카드_목록의_메모_글자에_보인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let created = 카드를_만들어_본다(&h, &owner, 링크가_든_메모()).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());

    let list = h.get("/api/cards").session(&owner).await.json();

    // 링크 미리보기는 한 줄이다: 제목, 가져오지 못했으면 주소.
    assert_eq!(
        list["cards"][0]["memo_preview"],
        "읽을 글: https://example.com/rust\nRust로 블로그 만들기\n옛 글 도 같이\nhttp://old.example.com/post/1"
    );
}
