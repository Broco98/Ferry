mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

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

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn 그림이_든_본문(text: &str, figures: &[Value]) -> Value {
    let mut content = vec![문단(text)];
    content.extend(figures.iter().cloned());
    content.push(json!({ "type": "paragraph" }));
    json!({ "type": "doc", "content": content })
}

fn 글_주소(post: &Value) -> String {
    format!("/api/posts/{}", post["id"].as_str().unwrap())
}

async fn 저장한다(h: &Harness, owner: &Session, post: &Value, body: Value) -> Value {
    let reply = 글을_저장한다(
        h,
        owner,
        post,
        json!({ "title": "그림이 든 글", "body": body }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 글에_넣은_그림은_캡션과_함께_글을_다시_열어도_그대로다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    let post = 새_초안(&h, &owner).await;
    let body = 그림이_든_본문(
        "사진 두 장",
        &[그림_노드(&png, "바다에서 찍은 사진"), 그림_노드(&gif, "")],
    );

    저장한다(&h, &owner, &post, body.clone()).await;

    let reopened = h.get(&글_주소(&post)).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::OK);
    assert_eq!(reopened.json()["body"], body);
    let url = png["url"].as_str().unwrap();
    assert_eq!(h.get(url).session(&owner).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn 글의_그림은_그림_주소와_올릴_때_받은_크기를_가져야_한다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 새_초안(&h, &owner).await;
    let 속성을_바꾼_그림 = |attr: &str, value: Value| {
        let mut figure = 그림_노드(&png, "캡션");
        figure["attrs"][attr] = value;
        figure
    };
    let 속성을_뺀_그림 = |attr: &str| {
        let mut figure = 그림_노드(&png, "캡션");
        figure["attrs"].as_object_mut().unwrap().remove(attr);
        figure
    };
    let figures = [
        (
            "다른 사이트의 그림",
            속성을_바꾼_그림("src", json!("https://example.com/photo.png")),
        ),
        (
            "data 주소",
            속성을_바꾼_그림("src", json!("data:image/png;base64,iVBORw0KGgo=")),
        ),
        (
            "그림 주소 모양이 아님",
            속성을_바꾼_그림("src", json!("/media/photo.png")),
        ),
        ("주소 없음", 속성을_뺀_그림("src")),
        ("가로 없음", 속성을_뺀_그림("width")),
        ("세로가 null", 속성을_바꾼_그림("height", Value::Null)),
        ("가로가 0", 속성을_바꾼_그림("width", json!(0))),
        ("세로가 음수", 속성을_바꾼_그림("height", json!(-2))),
        ("가로가 글자", 속성을_바꾼_그림("width", json!("3"))),
        ("가로가 소수", 속성을_바꾼_그림("width", json!(2.5))),
        (
            "캡션이 글자가 아님",
            속성을_바꾼_그림("caption", json!(["캡션"])),
        ),
    ];

    for (name, figure) in figures {
        저장하지_못한다(&h, &owner, &post, 그림이_든_본문("", &[figure]), name).await;
    }
}

#[sqlx::test]
async fn 그림은_본문의_맨_위에만_둔다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 새_초안(&h, &owner).await;
    let figure = 그림_노드(&png, "");
    let bodies = [
        (
            "문단 안(글자 사이)",
            json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
                { "type": "text", "text": "글자" }, figure
            ] }] }),
        ),
        (
            "인용 안",
            json!({ "type": "doc", "content": [{ "type": "blockquote", "content": [figure] }] }),
        ),
        (
            "목록 항목 안",
            json!({ "type": "doc", "content": [{ "type": "bulletList", "content": [
                { "type": "listItem", "content": [문단("항목"), figure] }
            ] }] }),
        ),
        (
            "캡션을 그림 안의 글자로",
            json!({ "type": "doc", "content": [{
                "type": "figure",
                "attrs": figure["attrs"],
                "content": [{ "type": "text", "text": "캡션은 속성이다" }]
            }] }),
        ),
    ];

    for (name, body) in bodies {
        저장하지_못한다(&h, &owner, &post, body, name).await;
    }
}

async fn 그림이_있다(h: &Harness, owner: &Session, image: &Value) -> bool {
    let url = image["url"].as_str().unwrap();
    let reply = h.get(url).session(owner).await;
    match reply.status {
        StatusCode::OK => true,
        StatusCode::NOT_FOUND => false,
        other => panic!("그림 {url}: {other} {}", reply.text()),
    }
}

async fn 그림이_든_초안(h: &Harness, owner: &Session, images: &[&Value]) -> Value {
    let post = 새_초안(h, owner).await;
    let figures: Vec<Value> = images.iter().map(|image| 그림_노드(image, "")).collect();
    저장한다(h, owner, &post, 그림이_든_본문("그림", &figures)).await
}

async fn 글을_지운다(h: &Harness, owner: &Session, post: &Value) {
    let reply = h.delete(&글_주소(post)).session(owner).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
}

#[sqlx::test]
async fn 초안을_지우면_그_글만_쓰던_그림도_지워지고_다시_올리면_새로_보관한다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;

    글을_지운다(&h, &owner, &post).await;

    assert!(!그림이_있다(&h, &owner, &png).await);
    let again = 그림을_올린다(&h, &owner, "image/png", &그림("ownership.png")).await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.text());
}

async fn 그림이_든_카드(h: &Harness, owner: &Session, images: &[&Value]) -> String {
    let mut memo = vec![문단("카드")];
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

async fn 카드를_지운다(h: &Harness, owner: &Session, card: &str) {
    let reply = h.delete(card).session(owner).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
}

#[sqlx::test]
async fn 글을_지워도_카드나_다른_글이_쓰는_그림은_남는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    let jpg = 올린_그림(&h, &owner, "photo.jpg").await;
    let post = 그림이_든_초안(&h, &owner, &[&png, &gif, &jpg]).await;
    let card = 그림이_든_카드(&h, &owner, &[&png]).await;
    let other_post = 그림이_든_초안(&h, &owner, &[&gif]).await;

    글을_지운다(&h, &owner, &post).await;

    assert!(그림이_있다(&h, &owner, &png).await, "카드가 쓰는 그림");
    assert!(그림이_있다(&h, &owner, &gif).await, "다른 글이 쓰는 그림");
    assert!(!그림이_있다(&h, &owner, &jpg).await, "지운 글만 쓰던 그림");

    카드를_지운다(&h, &owner, &card).await;
    글을_지운다(&h, &owner, &other_post).await;
    assert!(
        !그림이_있다(&h, &owner, &png).await,
        "이제 아무도 쓰지 않는 그림"
    );
    assert!(
        !그림이_있다(&h, &owner, &gif).await,
        "이제 아무도 쓰지 않는 그림"
    );
}

#[sqlx::test]
async fn 글을_저장할_때마다_지금_본문이_쓰는_그림을_다시_적는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let gif = 올린_그림(&h, &owner, "photo.gif").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;
    저장한다(
        &h,
        &owner,
        &post,
        그림이_든_본문("PNG를 빼고 GIF를 넣었다", &[그림_노드(&gif, "")]),
    )
    .await;
    let png_card = 그림이_든_카드(&h, &owner, &[&png]).await;
    let gif_card = 그림이_든_카드(&h, &owner, &[&gif]).await;

    카드를_지운다(&h, &owner, &png_card).await;
    카드를_지운다(&h, &owner, &gif_card).await;

    assert!(
        !그림이_있다(&h, &owner, &png).await,
        "글에서 뺀 그림은 카드만 쓰고 있었다"
    );
    assert!(
        그림이_있다(&h, &owner, &gif).await,
        "글이 고칠 때 넣은 그림"
    );
}

#[sqlx::test]
async fn 본문에서_뺀_그림은_글을_지워도_남는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;

    let post = 저장한다(&h, &owner, &post, 그림이_든_본문("그림을 뺐다", &[])).await;
    assert!(
        그림이_있다(&h, &owner, &png).await,
        "저장할 때는 정리하지 않는다"
    );

    글을_지운다(&h, &owner, &post).await;
    assert!(그림이_있다(&h, &owner, &png).await);
}

async fn 발행할_글(h: &Harness, owner: &Session, images: &[&Value]) -> Value {
    let category = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": "사진" }))
        .await
        .json();
    let mut post = 새_초안(h, owner).await;
    post["category_id"] = category["id"].clone();
    let figures: Vec<Value> = images.iter().map(|image| 그림_노드(image, "")).collect();
    저장한다(h, owner, &post, 그림이_든_본문("그림", &figures)).await
}

async fn 발행한다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .post(&format!("{}/publish", 글_주소(post)))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 비공개로_바꾼다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = h
        .post(&format!("{}/unpublish", 글_주소(post)))
        .session(owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 비공개_글을_지우면_그_글만_쓰던_그림도_지워진다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 발행할_글(&h, &owner, &[&png]).await;
    let post = 발행한다(&h, &owner, &post).await;
    let post = 비공개로_바꾼다(&h, &owner, &post).await;

    글을_지운다(&h, &owner, &post).await;

    assert!(!그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 발행_뒤_본문에서_뺀_그림도_발행본이_쓰면_비공개로_바꿔_지울_때_지워진다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 발행할_글(&h, &owner, &[&png]).await;
    let post = 발행한다(&h, &owner, &post).await;
    let post = 저장한다(&h, &owner, &post, 그림이_든_본문("그림을 뺐다", &[])).await;
    let post = 비공개로_바꾼다(&h, &owner, &post).await;

    글을_지운다(&h, &owner, &post).await;

    assert!(!그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 발행본이_쓰는_그림은_본문에서_빼고_카드를_지워도_남는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 발행할_글(&h, &owner, &[&png]).await;
    let post = 발행한다(&h, &owner, &post).await;
    저장한다(&h, &owner, &post, 그림이_든_본문("그림을 뺐다", &[])).await;
    let card = 그림이_든_카드(&h, &owner, &[&png]).await;

    카드를_지운다(&h, &owner, &card).await;

    assert!(
        그림이_있다(&h, &owner, &png).await,
        "공개 글의 발행본이 쓴다"
    );
    let reply = h.get(png["url"].as_str().unwrap()).await;
    assert_eq!(reply.status, StatusCode::OK, "독자도 연다");
}

#[sqlx::test]
async fn 다른_블로그의_글이_그림_주소를_적어도_이_블로그의_그림을_쓰는_것이_아니다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let png = 올린_그림(&h, &owner, "ownership.png").await;
    let post = 그림이_든_초안(&h, &owner, &[&png]).await;

    그림이_든_초안(&h, &other.owner, &[&png]).await;
    let url = png["url"].as_str().unwrap();
    assert_eq!(
        h.get(url).session(&other.owner).await.status,
        StatusCode::NOT_FOUND
    );

    글을_지운다(&h, &owner, &post).await;
    assert!(!그림이_있다(&h, &owner, &png).await);
}

async fn 저장하지_못한다(
    h: &Harness,
    owner: &Session,
    post: &Value,
    body: Value,
    what: &str,
) {
    let reply = h
        .put(&글_주소(post))
        .session(owner)
        .json(json!({ "title": "고친 제목", "body": body, "version": post["version"] }))
        .await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "{what}: {}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "validation", "{what}");
    let now = h.get(&글_주소(post)).session(owner).await.json();
    assert_eq!(&now, post, "거절한 저장은 글을 바꾸지 않는다: {what}");
}
