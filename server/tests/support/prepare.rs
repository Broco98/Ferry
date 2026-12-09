use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{Harness, Reply, Session};

pub async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

pub async fn 글을_저장한다(h: &Harness, owner: &Session, post: &Value, edit: Value) -> Reply {
    let mut request = json!({
        "title": post["title"],
        "body": post["body"],
        "category_id": post["category_id"],
        "version": post["version"],
    });
    for (key, value) in edit.as_object().expect("바꿀 것은 JSON 객체다") {
        request[key] = value.clone();
    }
    h.put(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(owner)
        .json(request)
        .await
}

pub async fn 발행한다(h: &Harness, owner: &Session, post: &Value) -> Reply {
    h.post(&format!(
        "/api/posts/{}/publish",
        post["id"].as_str().unwrap()
    ))
    .session(owner)
    .json(json!({ "version": post["version"] }))
    .await
}

pub async fn 비공개로_바꾼다(h: &Harness, owner: &Session, post: &Value) -> Reply {
    h.post(&format!(
        "/api/posts/{}/unpublish",
        post["id"].as_str().unwrap()
    ))
    .session(owner)
    .await
}

pub fn 글자_본문(characters: usize) -> Value {
    json!({ "type": "doc", "content": [
        { "type": "paragraph", "content": [{ "type": "text", "text": "가".repeat(characters) }] }
    ] })
}

pub async fn 본문을_쓴_공개_글(
    h: &Harness,
    owner: &Session,
    category: &str,
    body_characters: usize,
) -> Value {
    let post = 새_초안(h, owner).await;
    let edit =
        json!({ "title": "글", "body": 글자_본문(body_characters), "category_id": category });
    let saved = 글을_저장한다(h, owner, &post, edit).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let published = 발행한다(h, owner, &saved.json()).await;
    assert_eq!(published.status, StatusCode::OK, "{}", published.text());
    published.json()
}

pub async fn 카테고리(h: &Harness, owner: &Session, name: &str) -> String {
    카테고리를_만든다(h, owner, json!({ "name": name })).await
}

pub async fn 하위_카테고리(h: &Harness, owner: &Session, name: &str, parent: &str) -> String {
    카테고리를_만든다(h, owner, json!({ "name": name, "parent_id": parent })).await
}

async fn 카테고리를_만든다(h: &Harness, owner: &Session, request: Value) -> String {
    let reply = h.post("/api/categories").session(owner).json(request).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].as_str().unwrap().to_owned()
}

pub fn 그림(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/images")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("그림 fixture {}: {e}", path.display()))
}

pub const BOUNDARY: &str = "ferry-test-boundary";

pub fn 그림_본문(claimed_content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"photo\"\r\nContent-Type: {claimed_content_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

pub async fn 그림을_올린다(
    h: &Harness,
    owner: &Session,
    claimed_content_type: &str,
    bytes: &[u8],
) -> Reply {
    h.post("/api/images")
        .session(owner)
        .body(
            &format!("multipart/form-data; boundary={BOUNDARY}"),
            그림_본문(claimed_content_type, bytes),
        )
        .await
}

pub async fn 올린_그림(h: &Harness, owner: &Session, fixture: &str) -> Value {
    let reply = 그림을_올린다(h, owner, "application/octet-stream", &그림(fixture)).await;
    assert!(reply.status.is_success(), "{}", reply.text());
    reply.json()
}
