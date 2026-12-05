//! 그림: 올리기(`POST /api/images`), 그림 주소(`GET /media/…`), 영감 카드의 그림 사용 기록.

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

/// 3×2 PNG(`ownership.png`)의 그림 주소. 파일 이름은 내용의 SHA-256이다(`shasum -a 256`으로 구한 값).
const PNG_URL: &str = "/media/6807e958f8b7d049bed4f20c9285c3481c043a8042eed28dff3c12efdc957d53.png";

const BOUNDARY: &str = "ferry-test-boundary";

/// 관리 화면처럼 `file` 칸 하나에 그림을 담은 multipart 본문. `content_type`은 올린 쪽이 말한 형식이다.
fn 그림_본문(content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"photo\"\r\nContent-Type: {content_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

/// 그림을 올린다(`POST /api/images`).
async fn 올린다(h: &Harness, owner: &Session, content_type: &str, bytes: &[u8]) -> Reply {
    h.post("/api/images")
        .session(owner)
        .body(
            &format!("multipart/form-data; boundary={BOUNDARY}"),
            그림_본문(content_type, bytes),
        )
        .await
}

#[sqlx::test]
async fn 올린_그림은_주인이_그림_주소로_연다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 그림("ownership.png");

    let reply = 올린다(&h, &owner, "image/png", &png).await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    let image = reply.json();
    assert!(image["id"].is_string(), "{image}");
    assert_eq!(image["url"], PNG_URL);
    assert_eq!(image["width"], 3);
    assert_eq!(image["height"], 2);

    let opened = h.get(PNG_URL).session(&owner).await;
    assert_eq!(opened.status, StatusCode::OK);
    assert_eq!(opened.headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(opened.headers["x-content-type-options"], "nosniff");
    assert_eq!(opened.body.as_ref(), png.as_slice());
}

#[sqlx::test]
async fn 형식은_올린_쪽이_말한_형식이_아니라_파일_앞부분으로_본다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    // (fixture, 확장자, Content-Type, 가로, 세로). 올릴 때는 모두 "application/octet-stream"이라고 말한다.
    let images = [
        ("photo.jpg", "jpg", "image/jpeg", 3, 2),
        ("ownership.png", "png", "image/png", 3, 2),
        ("photo.webp", "webp", "image/webp", 1, 1),
        ("photo.gif", "gif", "image/gif", 1, 1),
    ];

    for (name, extension, content_type, width, height) in images {
        let bytes = 그림(name);
        let reply = 올린다(&h, &owner, "application/octet-stream", &bytes).await;

        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "{name}: {}",
            reply.text()
        );
        let image = reply.json();
        let url = image["url"].as_str().unwrap();
        assert!(url.ends_with(&format!(".{extension}")), "{name}: {url}");
        assert_eq!(
            (image["width"].clone(), image["height"].clone()),
            (width.into(), height.into()),
            "{name}"
        );
        let opened = h.get(url).session(&owner).await;
        assert_eq!(opened.status, StatusCode::OK, "{name}");
        assert_eq!(opened.headers[header::CONTENT_TYPE], content_type, "{name}");
        assert_eq!(opened.body.as_ref(), bytes.as_slice(), "{name}");
    }
}

#[sqlx::test]
async fn 형식이_jpeg_png_webp_gif가_아니면_그림이라고_말해도_받지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let files = [
        ("SVG", 그림("diagram.svg")),
        ("아이폰 HEIC", 그림("photo.heic")),
        ("글자", "그림이 아니다".as_bytes().to_vec()),
        ("빈 파일", Vec::new()),
        // 앞부분만 PNG이고 헤더가 잘린 파일
        ("잘린 PNG", 그림("ownership.png")[..12].to_vec()),
    ];

    for (name, bytes) in files {
        let reply = 올린다(&h, &owner, "image/png", &bytes).await;

        assert_eq!(
            reply.status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "image_type_not_allowed", "{name}");
    }
}

/// 그림 파일 크기 한도: 10MB.
const TEN_MB: usize = 10 * 1024 * 1024;

/// 이 크기(바이트)가 되도록 PNG 뒤를 0으로 채운 파일. 헤더는 3×2 PNG 그대로다.
fn 이_크기의_png(len: usize) -> Vec<u8> {
    let mut png = 그림("ownership.png");
    png.resize(len, 0);
    png
}

/// 헤더(IHDR)에 이 가로·세로를 적은 PNG. 서버는 디코딩하지 않고 헤더로 픽셀 수를 본다.
fn 헤더가_이_크기인_png(width: u32, height: u32) -> Vec<u8> {
    let mut png = 그림("ownership.png");
    png[16..20].copy_from_slice(&width.to_be_bytes());
    png[20..24].copy_from_slice(&height.to_be_bytes());
    png
}

#[sqlx::test]
async fn 그림은_10mb까지_받는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let at_limit = 올린다(&h, &owner, "image/png", &이_크기의_png(TEN_MB)).await;
    assert_eq!(at_limit.status, StatusCode::CREATED, "{}", at_limit.text());

    for (name, len) in [
        ("10MB보다 1바이트 큼", TEN_MB + 1),
        ("12MB", 12 * 1024 * 1024),
    ] {
        let reply = 올린다(&h, &owner, "image/png", &이_크기의_png(len)).await;

        assert_eq!(
            reply.status,
            StatusCode::PAYLOAD_TOO_LARGE,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "image_too_large", "{name}");
    }
}

#[sqlx::test]
async fn 헤더의_가로_세로가_4천만_픽셀을_넘는_그림은_받지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    let at_limit = 올린다(&h, &owner, "image/png", &헤더가_이_크기인_png(8000, 5000)).await;
    assert_eq!(at_limit.status, StatusCode::CREATED, "{}", at_limit.text());
    assert_eq!(at_limit.json()["width"], 8000);

    for (width, height) in [(8000, 5001), (u32::MAX, u32::MAX)] {
        let reply = 올린다(
            &h,
            &owner,
            "image/png",
            &헤더가_이_크기인_png(width, height),
        )
        .await;

        assert_eq!(
            reply.status,
            StatusCode::PAYLOAD_TOO_LARGE,
            "{width}×{height}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "image_too_large", "{width}×{height}");
    }
}

/// 모르는 주소의 404 페이지와 같은지 본다. 숨긴 그림이 있다는 사실도 드러나지 않게 한다.
async fn 모르는_주소와_같은_404다(h: &Harness, reply: &Reply, what: &str) {
    let unknown = h.get("/no-such-address").await;
    assert_eq!(
        reply.status,
        StatusCode::NOT_FOUND,
        "{what}: {}",
        reply.text()
    );
    assert_eq!(reply.text(), unknown.text(), "{what}");
}

#[sqlx::test]
async fn 로그인하지_않은_사람은_그림을_올릴_수_없고_어느_글에도_발행하지_않은_그림은_열_수_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 그림("ownership.png");
    let url = 올린다(&h, &owner, "image/png", &png).await.json()["url"]
        .as_str()
        .unwrap()
        .to_owned();

    let upload = h
        .post("/api/images")
        .body(
            &format!("multipart/form-data; boundary={BOUNDARY}"),
            그림_본문("image/png", &png),
        )
        .await;
    assert_eq!(upload.status, StatusCode::UNAUTHORIZED, "{}", upload.text());
    assert_eq!(upload.error_code(), "unauthorized");

    // 공개 글의 발행본이 쓰는 그림은 독자도 연다(`reader_images.rs`). 이 그림은 어느 문서에도 없다.
    모르는_주소와_같은_404다(&h, &h.get(&url).await, "로그인하지 않음").await;
    let ended = Session {
        cookie: format!("{SESSION_COOKIE}=ended-or-made-up-session"),
    };
    모르는_주소와_같은_404다(&h, &h.get(&url).session(&ended).await, "없는 세션").await;
}

#[sqlx::test]
async fn 다른_블로그의_주인은_이_블로그의_그림을_열_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let url = 올린다(&h, &owner, "image/png", &그림("ownership.png"))
        .await
        .json()["url"]
        .as_str()
        .unwrap()
        .to_owned();

    모르는_주소와_같은_404다(
        &h,
        &h.get(&url).session(&other.owner).await,
        "다른 블로그의 주인",
    )
    .await;
}

#[sqlx::test]
async fn 다른_블로그의_카드가_그림_주소를_적어도_이_블로그의_그림을_쓰는_것이_아니다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let url = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let card = 카드를_만든다(&h, &owner, "내 카드", 그림이_든_메모("", &[&url])).await;

    // 다른 블로그의 주인이 이 그림 주소를 메모에 적는다. 저장은 되지만 그 그림을 열 수는 없다.
    카드를_만든다(
        &h,
        &other.owner,
        "남의 그림 주소",
        그림이_든_메모("", &[&url]),
    )
    .await;
    모르는_주소와_같은_404다(
        &h,
        &h.get(&url).session(&other.owner).await,
        "다른 블로그의 주인",
    )
    .await;

    // 이 블로그에서 그림을 쓰던 카드를 지우면 그림도 지워진다(다른 블로그의 카드는 사용 기록이 아니다).
    카드를_지운다(&h, &owner, &card).await;
    assert!(!그림이_있다(&h, &owner, &url).await);
}

#[sqlx::test]
async fn 없는_그림이나_그림_주소_모양이_아닌_주소는_404다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    올린다(&h, &owner, "image/png", &그림("ownership.png")).await;
    let addresses = [
        // 올리지 않은 그림
        "/media/f477b3c31241226316b96689f807b46600dda400ab44405ea45b1a466ee30618.jpg".to_owned(),
        // 올린 그림과 해시는 같지만 확장자가 다름
        PNG_URL.replace(".png", ".gif"),
        PNG_URL.replace(".png", ".PNG"),
        PNG_URL.to_uppercase().replace("/MEDIA/", "/media/"),
        "/media/ownership.png".to_owned(),
        "/media/..%2F..%2Fetc%2Fpasswd".to_owned(),
        "/media/".to_owned(),
    ];

    for address in addresses {
        let reply = h.get(&address).session(&owner).await;
        모르는_주소와_같은_404다(&h, &reply, &address).await;
    }
}

#[sqlx::test]
async fn 그림을_담은_file_칸이_없거나_multipart가_아니면_validation이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other_field = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"photo\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\n"
    );
    let requests = [
        (
            "file 칸 없음",
            format!("multipart/form-data; boundary={BOUNDARY}"),
            format!("{other_field}x\r\n--{BOUNDARY}--\r\n").into_bytes(),
        ),
        (
            "빈 multipart",
            format!("multipart/form-data; boundary={BOUNDARY}"),
            format!("--{BOUNDARY}--\r\n").into_bytes(),
        ),
        ("JSON", "application/json".to_owned(), b"{}".to_vec()),
        (
            "그림 바이트 그대로",
            "image/png".to_owned(),
            그림("ownership.png"),
        ),
    ];

    for (name, content_type, body) in requests {
        let reply = h
            .post("/api/images")
            .session(&owner)
            .body(&content_type, body)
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

// ---- 영감 카드의 그림 ----

/// 메모 에디터가 그림을 넣은 메모: 문단, 그림(블록), 문단. 그림 노드는 Tiptap Image의 attrs 그대로다.
fn 그림이_든_메모(text: &str, urls: &[&str]) -> Value {
    let mut content =
        vec![json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })];
    for url in urls {
        content.push(json!({
            "type": "image",
            "attrs": { "src": url, "alt": null, "title": null, "width": 3, "height": 2 }
        }));
    }
    content.push(json!({ "type": "paragraph" }));
    json!({ "type": "doc", "content": content })
}

/// 그림을 올리고 그 그림 주소를 돌려준다.
async fn 올린_그림_주소(h: &Harness, owner: &Session, fixture: &str) -> String {
    let reply = 올린다(h, owner, "image/png", &그림(fixture)).await;
    assert!(reply.status.is_success(), "{}", reply.text());
    reply.json()["url"].as_str().unwrap().to_owned()
}

/// 카드를 만들고 그 카드 주소(`/api/cards/<id>`)를 돌려준다.
async fn 카드를_만든다(h: &Harness, owner: &Session, title: &str, memo: Value) -> String {
    let reply = h
        .post("/api/cards")
        .session(owner)
        .json(json!({ "title": title, "tags": [], "memo": memo }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    format!("/api/cards/{}", reply.json()["id"].as_str().unwrap())
}

#[sqlx::test]
async fn 메모에_넣은_그림은_카드를_다시_열어도_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let gif = 올린_그림_주소(&h, &owner, "photo.gif").await;
    let memo = 그림이_든_메모("사진 두 장", &[&png, &gif]);

    let card = 카드를_만든다(&h, &owner, "사진", memo.clone()).await;

    let reopened = h.get(&card).session(&owner).await;
    assert_eq!(reopened.status, StatusCode::OK);
    assert_eq!(reopened.json()["memo"], memo);
    assert_eq!(h.get(&png).session(&owner).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn 메모의_그림은_그림_주소를_가리켜야_한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let memos = [
        (
            "다른 사이트의 그림",
            그림이_든_메모("", &["https://example.com/photo.png"]),
        ),
        (
            "data 주소",
            그림이_든_메모("", &["data:image/png;base64,iVBORw0KGgo="]),
        ),
        (
            "그림 주소 모양이 아님",
            그림이_든_메모("", &["/media/photo.png"]),
        ),
        (
            "주소 없음",
            json!({ "type": "doc", "content": [{ "type": "image", "attrs": { "alt": null } }] }),
        ),
        // 메모의 그림은 블록이다. 문단 안(글자 사이)에는 두지 않는다.
        (
            "문단 안의 그림",
            json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
                { "type": "text", "text": "글자" },
                { "type": "image", "attrs": { "src": png } }
            ] }] }),
        ),
    ];

    for (name, memo) in memos {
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

async fn 카드를_지운다(h: &Harness, owner: &Session, card: &str) {
    let reply = h.delete(card).session(owner).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
}

async fn 그림이_있다(h: &Harness, owner: &Session, url: &str) -> bool {
    let reply = h.get(url).session(owner).await;
    match reply.status {
        StatusCode::OK => true,
        StatusCode::NOT_FOUND => false,
        other => panic!("그림 {url}: {other} {}", reply.text()),
    }
}

#[sqlx::test]
async fn 카드를_지우면_그_카드만_쓰던_그림도_지워진다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let card = 카드를_만든다(&h, &owner, "사진", 그림이_든_메모("", &[&png])).await;

    카드를_지운다(&h, &owner, &card).await;

    assert!(!그림이_있다(&h, &owner, &png).await);
    // 지운 그림을 다시 올리면 새로 보관한다.
    let again = 올린다(&h, &owner, "image/png", &그림("ownership.png")).await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.text());
    assert!(그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 카드를_지워도_다른_카드가_쓰는_그림은_남는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let gif = 올린_그림_주소(&h, &owner, "photo.gif").await;
    let first = 카드를_만든다(&h, &owner, "첫 카드", 그림이_든_메모("", &[&png, &gif])).await;
    let second = 카드를_만든다(&h, &owner, "둘째 카드", 그림이_든_메모("", &[&png])).await;

    카드를_지운다(&h, &owner, &first).await;

    assert!(그림이_있다(&h, &owner, &png).await, "둘째 카드가 쓰는 그림");
    assert!(!그림이_있다(&h, &owner, &gif).await, "첫 카드만 쓰던 그림");

    카드를_지운다(&h, &owner, &second).await;
    assert!(
        !그림이_있다(&h, &owner, &png).await,
        "이제 아무도 쓰지 않는 그림"
    );
}

#[sqlx::test]
async fn 카드를_저장할_때마다_그_카드가_쓰는_그림을_다시_적는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let gif = 올린_그림_주소(&h, &owner, "photo.gif").await;
    // 첫 카드는 처음에 그림이 없다가, 고칠 때 PNG를 넣는다.
    let first = 카드를_만든다(&h, &owner, "첫 카드", 그림이_든_메모("아직 그림 없음", &[])).await;
    // 둘째 카드는 처음에 두 그림을 쓰다가, 고칠 때 GIF를 뺀다.
    let second = 카드를_만든다(&h, &owner, "둘째 카드", 그림이_든_메모("", &[&png, &gif])).await;
    let third = 카드를_만든다(&h, &owner, "셋째 카드", 그림이_든_메모("", &[&gif])).await;
    for (card, title, memo) in [
        (&first, "첫 카드", 그림이_든_메모("그림을 넣었다", &[&png])),
        (&second, "둘째 카드", 그림이_든_메모("GIF를 뺐다", &[&png])),
    ] {
        let reply = h
            .put(card)
            .session(&owner)
            .json(json!({ "title": title, "tags": [], "memo": memo, "version": 1 }))
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    }

    카드를_지운다(&h, &owner, &third).await;
    assert!(
        !그림이_있다(&h, &owner, &gif).await,
        "둘째 카드가 고칠 때 뺀 그림은 셋째 카드만 쓰고 있었다"
    );

    카드를_지운다(&h, &owner, &second).await;
    assert!(
        그림이_있다(&h, &owner, &png).await,
        "첫 카드가 고칠 때 넣은 그림"
    );
}

#[sqlx::test]
async fn 메모에서_뺀_그림은_카드를_지울_때까지_남는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let card = 카드를_만든다(&h, &owner, "카드", 그림이_든_메모("", &[&png])).await;

    let reply = h
        .put(&card)
        .session(&owner)
        .json(json!({ "title": "카드", "tags": [], "memo": 그림이_든_메모("그림을 뺐다", &[]), "version": 1 }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert!(
        그림이_있다(&h, &owner, &png).await,
        "고칠 때는 정리하지 않는다"
    );

    // 카드를 지울 때 그 카드가 쓰던 그림만 정리한다. 이미 뺀 그림은 정리하지 않는다(어느 문서에도 없는 그림은 지우지 않는다).
    카드를_지운다(&h, &owner, &card).await;
    assert!(그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 올렸지만_어느_카드에도_저장하지_않은_그림은_카드를_지워도_남는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let card = 카드를_만든다(&h, &owner, "그림 없는 카드", 그림이_든_메모("글자만", &[])).await;

    카드를_지운다(&h, &owner, &card).await;

    assert!(그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 카드가_쓰는_그림을_다시_올리면_그_카드를_지워도_다시_올린_그림은_남는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 올린_그림_주소(&h, &owner, "ownership.png").await;
    let card = 카드를_만든다(&h, &owner, "먼저 쓴 카드", 그림이_든_메모("", &[&png])).await;
    // 새 카드 화면에서 같은 사진을 다시 올렸다. 새 카드는 아직 저장하지 않았다.
    let again = 올린_그림_주소(&h, &owner, "ownership.png").await;
    assert_eq!(again, png);

    카드를_지운다(&h, &owner, &card).await;

    assert!(
        그림이_있다(&h, &owner, &png).await,
        "올렸지만 어느 문서에도 저장하지 않은 그림"
    );
    // 새 카드에 저장한 뒤에는 그 카드를 지울 때 함께 정리한다.
    let new_card = 카드를_만든다(&h, &owner, "새 카드", 그림이_든_메모("", &[&png])).await;
    assert!(그림이_있다(&h, &owner, &png).await);
    카드를_지운다(&h, &owner, &new_card).await;
    assert!(!그림이_있다(&h, &owner, &png).await);
}

#[sqlx::test]
async fn 같은_그림을_두_번_올리면_하나로_보관한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let png = 그림("ownership.png");

    let first = 올린다(&h, &owner, "image/png", &png).await;
    let second = 올린다(&h, &owner, "image/png", &png).await;

    assert_eq!(first.status, StatusCode::CREATED, "{}", first.text());
    assert_eq!(second.status, StatusCode::OK, "{}", second.text());
    assert_eq!(second.json(), first.json());
}
