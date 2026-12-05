//! 테스트 준비 도우미: 여러 테스트 파일이 API로 만드는 글, 카테고리, 그림.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{Harness, Reply, Session};

/// 새 초안을 만들고(`POST /api/posts`) 그 글을 돌려준다.
pub async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// 글을 저장한다(`PUT /api/posts/<id>`, 자동 저장처럼).
/// `edit`에 적은 것(`title`, `body`, `category_id`, `version`)만 바꾸고, 나머지는 `post`(마지막으로 받은 글)의
/// 값을 그대로 보낸다.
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

/// 맨 위 카테고리를 만들고(`POST /api/categories`) 그 ID를 돌려준다.
pub async fn 카테고리(h: &Harness, owner: &Session, name: &str) -> String {
    카테고리를_만든다(h, owner, json!({ "name": name })).await
}

/// 이 카테고리 아래에 하위 카테고리를 만들고 그 ID를 돌려준다.
pub async fn 하위_카테고리(h: &Harness, owner: &Session, name: &str, parent: &str) -> String {
    카테고리를_만든다(h, owner, json!({ "name": name, "parent_id": parent })).await
}

async fn 카테고리를_만든다(h: &Harness, owner: &Session, request: Value) -> String {
    let reply = h.post("/api/categories").session(owner).json(request).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].as_str().unwrap().to_owned()
}

/// `server/tests/fixtures/images/<name>`의 바이트.
pub fn 그림(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/images")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("그림 fixture {}: {e}", path.display()))
}

/// 그림을 올리는 multipart 본문의 경계.
pub const BOUNDARY: &str = "ferry-test-boundary";

/// 관리 화면처럼 `file` 칸 하나에 그림을 담은 multipart 본문. `content_type`은 올린 쪽이 말한 형식이다.
pub fn 그림_본문(content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"photo\"\r\nContent-Type: {content_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

/// 그림을 올린다(`POST /api/images`). 새로 보관하면 201, 이미 있는 그림이면 200이다.
pub async fn 그림을_올린다(
    h: &Harness,
    owner: &Session,
    content_type: &str,
    bytes: &[u8],
) -> Reply {
    h.post("/api/images")
        .session(owner)
        .body(
            &format!("multipart/form-data; boundary={BOUNDARY}"),
            그림_본문(content_type, bytes),
        )
        .await
}

/// `server/tests/fixtures/images/<fixture>`의 그림을 올리고 응답(`{id, url, width, height}`)을 돌려준다.
pub async fn 올린_그림(h: &Harness, owner: &Session, fixture: &str) -> Value {
    let reply = 그림을_올린다(h, owner, "application/octet-stream", &그림(fixture)).await;
    assert!(reply.status.is_success(), "{}", reply.text());
    reply.json()
}
