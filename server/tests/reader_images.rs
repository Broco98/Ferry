//! 독자가 보는 그림: 독자는 공개 글의 발행본이 쓰는 그림만 그림 주소로 연다. 나머지는 모르는 주소와 같은 404다.
//!
//! 주인이 여는 그림과 그림 올리기는 `images.rs`, 글의 그림 노드와 저장할 때의 사용 기록은 `post_images.rs`가 본다.

mod support;

use axum::http::{StatusCode, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// `server/tests/fixtures/images/<name>`의 바이트.
fn 그림(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/images")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("그림 fixture {}: {e}", path.display()))
}

const BOUNDARY: &str = "ferry-test-boundary";

/// 그림을 올리고 응답(`{id, url, width, height}`)을 돌려준다.
async fn 올린_그림(h: &Harness, owner: &Session, fixture: &str) -> Value {
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"photo\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(&그림(fixture));
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    let reply = h
        .post("/api/images")
        .session(owner)
        .body(&format!("multipart/form-data; boundary={BOUNDARY}"), body)
        .await;
    assert!(reply.status.is_success(), "{}", reply.text());
    reply.json()
}

fn 그림_주소(image: &Value) -> &str {
    image["url"].as_str().unwrap()
}

/// 글쓰기 화면이 올린 그림으로 만드는 그림 노드(캡션 있는 그림).
fn 그림_노드(image: &Value, caption: &str) -> Value {
    json!({
        "type": "figure",
        "attrs": {
            "src": image["url"],
            "width": image["width"],
            "height": image["height"],
            "caption": caption,
        }
    })
}

/// 문단 하나와 그림들(캡션은 "사진 1", "사진 2"…)로 된 본문.
fn 그림이_든_본문(images: &[&Value]) -> Value {
    let mut content =
        vec![json!({ "type": "paragraph", "content": [{ "type": "text", "text": "그림" }] })];
    for (i, image) in images.iter().enumerate() {
        content.push(그림_노드(image, &format!("사진 {}", i + 1)));
    }
    json!({ "type": "doc", "content": content })
}

fn 글_주소(post: &Value) -> String {
    format!("/api/posts/{}", post["id"].as_str().unwrap())
}

/// 맨 위 카테고리를 만들고 그 ID를 돌려준다.
async fn 카테고리(h: &Harness, owner: &Session) -> Value {
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": "사진" }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].clone()
}

/// 지금 받은 `version`으로 본문을 이 그림들로 바꿔 저장하고(자동 저장처럼), 저장한 글을 돌려준다.
async fn 저장한다(h: &Harness, owner: &Session, post: &Value, images: &[&Value]) -> Value {
    let reply = h
        .put(&글_주소(post))
        .session(owner)
        .json(json!({
            "title": "그림이 든 글",
            "body": 그림이_든_본문(images),
            "category_id": post["category_id"],
            "version": post["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 카테고리를 고르고 그림들을 넣어 저장한 초안.
async fn 그림이_든_초안(h: &Harness, owner: &Session, images: &[&Value]) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let mut post = reply.json();
    post["category_id"] = 카테고리(h, owner).await;
    저장한다(h, owner, &post, images).await
}

/// 지금 받은 `version`으로 발행하고, 발행한 글을 돌려준다.
async fn 발행한다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .post(&format!("{}/publish", 글_주소(post)))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 독자는_공개_글의_그림을_글_페이지에서_연다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;

    let post = 발행한다(&h, &owner, &post).await;

    let page = h.get(&format!("/posts/{}", post["number"])).await.page();
    assert_eq!(page.attrs("figure img", "src"), [그림_주소(&png)]);
    assert_eq!(page.attrs("figure img", "loading"), ["lazy"]);
    assert_eq!(page.attrs("figure img", "width"), ["3"]);
    assert_eq!(page.attrs("figure img", "height"), ["2"]);
    assert_eq!(page.texts("figure figcaption"), ["사진 1"]);

    let reply = h.get(그림_주소(&png)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(reply.headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(reply.headers["x-content-type-options"], "nosniff");
    assert_eq!(reply.body.as_ref(), 그림("ownership.png").as_slice());
}

/// 독자(로그인하지 않은 사람)가 그림 주소로 열면 모르는 주소와 같은 404 페이지다.
async fn 독자는_열_수_없다(h: &Harness, image: &Value, what: &str) {
    let reply = h.get(그림_주소(image)).await;
    let unknown = h.get("/no-such-address").await;
    assert_eq!(
        reply.status,
        StatusCode::NOT_FOUND,
        "{what}: {}",
        reply.text()
    );
    assert_eq!(reply.text(), unknown.text(), "{what}");
}

/// 독자(로그인하지 않은 사람)가 그림 주소로 열면 200이다.
async fn 독자가_연다(h: &Harness, image: &Value, what: &str) {
    let reply = h.get(그림_주소(image)).await;
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.text());
}

/// 메모에 그림들을 넣어 영감 카드를 만들고 그 카드 주소(`/api/cards/<id>`)를 돌려준다.
async fn 그림이_든_카드(h: &Harness, owner: &Session, images: &[&Value]) -> String {
    let mut memo =
        vec![json!({ "type": "paragraph", "content": [{ "type": "text", "text": "카드" }] })];
    memo.extend(images.iter().map(|image| {
        json!({
            "type": "image",
            "attrs": { "src": image["url"], "alt": null, "title": null, "width": image["width"], "height": image["height"] }
        })
    }));
    let reply = h
        .post("/api/cards")
        .session(owner)
        .json(json!({ "title": "카드", "tags": [], "memo": { "type": "doc", "content": memo } }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    format!("/api/cards/{}", reply.json()["id"].as_str().unwrap())
}

#[sqlx::test]
async fn 독자는_영감_카드의_그림을_열_수_없지만_공개_글도_쓰는_그림은_연다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    그림이_든_카드(&h, &owner, &[&png, &gif]).await;

    독자는_열_수_없다(&h, &png, "카드만 쓰는 그림").await;

    let post = 그림이_든_초안(&h, &owner, &[&gif]).await;
    발행한다(&h, &owner, &post).await;

    독자는_열_수_없다(&h, &png, "카드만 쓰는 그림").await;
    독자가_연다(&h, &gif, "카드와 공개 글이 같이 쓰는 그림").await;
}

#[sqlx::test]
async fn 독자는_초안의_그림을_열_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    그림이_든_초안(&h, &owner, &[&png]).await;

    독자는_열_수_없다(&h, &png, "초안의 그림").await;
}

#[sqlx::test]
async fn 독자는_발행_뒤_새로_넣고_아직_다시_발행하지_않은_그림을_열_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;
    let post = 발행한다(&h, &owner, &post).await;

    let post = 저장한다(&h, &owner, &post, &[&png, &gif]).await;

    독자가_연다(&h, &png, "발행본의 그림").await;
    독자는_열_수_없다(&h, &gif, "고친 내용에만 있는 그림").await;

    발행한다(&h, &owner, &post).await;

    독자가_연다(&h, &gif, "다시 발행한 그림").await;
}

#[sqlx::test]
async fn 다시_발행하면_발행본에서_뺀_그림은_독자가_열_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    let post = 그림이_든_초안(&h, &owner, &[&png, &gif]).await;
    let post = 발행한다(&h, &owner, &post).await;

    let post = 저장한다(&h, &owner, &post, &[&gif]).await;
    독자가_연다(&h, &png, "다시 발행하기 전에는 발행본의 그림").await;
    발행한다(&h, &owner, &post).await;

    독자는_열_수_없다(&h, &png, "새 발행본에서 뺀 그림").await;
    독자가_연다(&h, &gif, "새 발행본에도 있는 그림").await;
    let reply = h.get(그림_주소(&png)).session(&owner).await;
    assert_eq!(reply.status, StatusCode::OK, "주인은 여전히 연다");
}

async fn 비공개로_바꾼다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .post(&format!("{}/unpublish", 글_주소(post)))
        .session(owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 글을_지운다(h: &Harness, owner: &Session, post: &Value) {
    let reply = h.delete(&글_주소(post)).session(owner).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
}

#[sqlx::test]
async fn 비공개로_바꾸거나_지운_글의_그림은_독자가_열_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    // 카드도 같은 그림을 써서, 글을 지워도 그림은 남는다(그래도 독자는 열 수 없다).
    그림이_든_카드(&h, &owner, &[&png]).await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;
    let post = 발행한다(&h, &owner, &post).await;
    let opened = h.get(그림_주소(&png)).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.text());
    // 독자의 그림도 공용 캐시(프록시, CDN)가 들고 있지 않게 한다. 비공개로 바꾸면 바로 404여야 한다.
    assert_eq!(
        opened.headers[header::CACHE_CONTROL],
        "private, max-age=3600"
    );

    let post = 비공개로_바꾼다(&h, &owner, &post).await;
    독자는_열_수_없다(&h, &png, "비공개 글의 그림").await;

    let post = 발행한다(&h, &owner, &post).await;
    독자가_연다(&h, &png, "비공개 글을 다시 발행한 그림").await;

    let post = 비공개로_바꾼다(&h, &owner, &post).await;
    글을_지운다(&h, &owner, &post).await;
    독자는_열_수_없다(&h, &png, "지운 글의 그림").await;
    let reply = h.get(그림_주소(&png)).session(&owner).await;
    assert_eq!(reply.status, StatusCode::OK, "카드가 쓰는 그림은 남는다");
}

#[sqlx::test]
async fn 다른_블로그의_공개_글_그림은_이_블로그의_그림_주소로_열_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let png = 올린_그림(&h, &other.owner, "ownership.png").await;
    let post = 그림이_든_초안(&h, &other.owner, &[&png]).await;
    발행한다(&h, &other.owner, &post).await;

    독자는_열_수_없다(&h, &png, "다른 블로그의 공개 글 그림").await;

    // 이 블로그에도 같은 그림이 있다(카드가 쓴다). 그래도 이 블로그의 공개 글이 쓰지 않으니 열 수 없다.
    let same = 올린_그림(&h, &owner, "ownership.png").await;
    assert_eq!(same["url"], png["url"]);
    그림이_든_카드(&h, &owner, &[&same]).await;

    독자는_열_수_없다(&h, &png, "이 블로그에서는 카드만 쓰는 그림").await;
}
