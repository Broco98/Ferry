//! `carry(글 링크)`의 그림 나르기: 한 번의 나르기 안에서 Notion 그림을 내려받아 티스토리에 올리고,
//! 받은 `kage@` 참조를 본문 자리표시자와 글 만들기의 `attachments` 양쪽에 넣는다.
//!
//! Notion 글의 그림 주소는 가짜 파일 서버를 가리킨다(`support/files.rs`).

mod support;

use ferry::core::Outcome;
use serde_json::{Value, json};
use support::{
    Harness,
    files::{FakeFiles, image_bytes},
    fixture, notion, threads,
    tistory::FakeTistory,
};
use wiremock::ResponseTemplate;

/// fixture의 Notion에 올린 그림(서명된 주소)과 바깥 주소 그림의 경로.
const NOTION_PNG: &str = "/secure/00000000-0000-4000-8000-00000000000a/f1000000-0000-4000-8000-000000000001/ownership.png";
const EXTERNAL_PHOTO: &str = "/photos/photo-123";

/// 첫째·둘째 그림을 올린 응답(`tistory/attach_first.json`, `attach_second.json`)으로 만든 `kage@` 참조.
/// 서명 query는 응답 주소 그대로이고 `&`만 `&amp;`다.
const FIRST_REF: &str = "kage@fake01/aaaaaaaaaaa/AAAAAAAAAAAAAAAAAAAAAFAKEKEY1/img.png?credential=fakecredential1&amp;expires=1796050799&amp;allow_ip=&amp;allow_referer=&amp;signature=fakesignature1%3D";
const SECOND_REF: &str = "kage@fake02/bbbbbbbbbbb/BBBBBBBBBBBBBBBBBBBBBFAKEKEY2/img.gif?credential=fakecredential2&amp;expires=1796050799&amp;allow_ip=&amp;allow_referer=&amp;signature=fakesignature2%3D";

/// 준비, Threads 연결, 티스토리 연결을 마친 컴퓨터. 가짜 Notion은 아직 나르지 않은 글과 이 본문을 돌려준다.
async fn ready(body: Value) -> Harness {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    let post = fixture("notion/page_post.json");
    notion::page(&h.notion, notion::POST_ID, post.clone()).await;
    notion::children(&h.notion, notion::POST_ID, body).await;
    notion::update_page(&h.notion, notion::POST_ID, 200, post).await;
    h
}

fn json_body(request: &wiremock::Request) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

/// 바이트열 안에 `needle`이 들어 있는가.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[tokio::test]
async fn carry_downloads_the_pictures_uploads_them_to_tistory_and_puts_the_same_reference_in_the_body_and_attachments()
 {
    let files = FakeFiles::start().await;
    files.serve(NOTION_PNG, "ownership.png", "image/png").await;
    // 확장자가 없는 바깥 주소 그림. 내려받은 파일로 형식(GIF)을 안다.
    files
        .serve(EXTERNAL_PHOTO, "photo.gif", "application/octet-stream")
        .await;
    let h = ready(files.notion_children("children_images_to_carry.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![
            FakeTistory::attached("attach_first"),
            FakeTistory::attached("attach_second"),
        ])
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert_eq!(
        carried.tistory,
        Some(Outcome::Carried {
            url: Some(h.tistory.created_post_url()),
            not_recorded: None,
        })
    );
    assert!(
        matches!(carried.threads, Some(Outcome::Carried { .. })),
        "{carried:?}"
    );

    // 그림은 나르기 안에서 Notion 그림 주소로 내려받는다. Notion 토큰은 보내지 않는다.
    // 확장자가 없는 그림은 검사에서 내려받아 실제 형식을 보고, 그 파일을 그대로 올린다(다시 내려받지 않는다).
    let downloads = files.requests().await;
    let paths: Vec<&str> = downloads.iter().map(|r| r.url.path()).collect();
    assert_eq!(paths, [EXTERNAL_PHOTO, NOTION_PNG]);
    assert!(
        downloads
            .iter()
            .all(|r| r.headers.get("authorization").is_none())
    );

    // 티스토리에 그림을 차례로 하나씩 올린다. multipart 필드 이름은 `file`이다.
    let uploads = h.tistory.image_uploads().await;
    assert_eq!(uploads.len(), 2, "{uploads:?}");
    for (upload, file_name, content_type, image) in [
        (&uploads[0], "ownership.png", "image/png", "ownership.png"),
        // 확장자가 없는 그림은 실제 형식의 확장자를 붙여 올린다.
        (&uploads[1], "photo-123.gif", "image/gif", "photo.gif"),
    ] {
        let disposition =
            format!(r#"Content-Disposition: form-data; name="file"; filename="{file_name}""#);
        assert!(
            contains(&upload.body, disposition.as_bytes()),
            "{file_name}"
        );
        let part_type = format!("Content-Type: {content_type}");
        assert!(contains(&upload.body, part_type.as_bytes()), "{file_name}");
        assert!(contains(&upload.body, &image_bytes(image)), "{file_name}");
        assert_eq!(
            upload.headers.get("cookie").unwrap(),
            "TSSESSION=test-tistory-session"
        );
    }

    // 글은 그림을 모두 올린 뒤에 하나 만든다. 본문 자리표시자와 attachments에 같은 참조를 넣는다.
    let creations = h.tistory.post_creations().await;
    assert_eq!(creations.len(), 1, "{creations:?}");
    let created = json_body(&creations[0]);
    assert_eq!(
        created["content"],
        [
            r#"<p data-ke-size="size16">그림 두 장</p>"#.to_owned(),
            // 픽셀 크기는 내려받은 그림에서 읽는다(3×2 PNG, 1×1 GIF). 캡션은 그림 바로 아래 문단으로 둔다.
            format!(
                r#"[##_Image|{FIRST_REF}|CDM|1.3|{{"originWidth":3,"originHeight":2,"style":"alignCenter"}}_##]"#
            ),
            r#"<p data-ke-size="size16">소유권 <em>그림</em></p>"#.to_owned(),
            format!(
                r#"[##_Image|{SECOND_REF}|CDM|1.3|{{"originWidth":1,"originHeight":1,"style":"alignCenter"}}_##]"#
            ),
        ]
        .join("\n")
    );
    assert_eq!(created["attachments"], json!([FIRST_REF, SECOND_REF]));
    let posted: Vec<String> = h
        .tistory
        .requests()
        .await
        .iter()
        .filter(|r| r.method.as_str() == "POST")
        .map(|r| {
            r.url
                .path()
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(posted, ["attach.json", "attach.json", "post.json"]);
}

/// 티스토리에 아무것도 올리지 않았다: 그림 올리기, 글 만들기, Threads 올리기, Notion 쓰기가 없다.
async fn assert_nothing_uploaded(h: &Harness) {
    assert!(h.tistory.image_uploads().await.is_empty());
    assert!(h.tistory.post_creations().await.is_empty());
    let threads_post = format!("/v1.0/{}/threads", threads::USER_ID);
    assert!(
        h.threads
            .requests()
            .await
            .iter()
            .all(|r| r.url.path() != threads_post)
    );
    assert!(h.notion_writes().await.is_empty());
}

/// `children_disguised_images.json`의 둘째 그림: 주소의 확장자는 jpg다.
const EXTERNAL_JPG: &str = "/photos/photo-123.jpg";

#[tokio::test]
async fn carry_posts_nothing_when_a_downloaded_picture_is_in_a_format_tistory_does_not_take() {
    let files = FakeFiles::start().await;
    // 주소의 확장자는 png, jpg지만 실제로는 둘 다 SVG다.
    files
        .serve(NOTION_PNG, "diagram.svg", "image/svg+xml")
        .await;
    files
        .serve(EXTERNAL_JPG, "diagram.svg", "image/svg+xml; charset=utf-8")
        .await;
    let h = ready(files.notion_children("children_disguised_images.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![FakeTistory::attached("attach_first")])
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 티스토리는 확장자가 아니라 실제 형식을 본다. 걸린 그림을 모두 알린다.
    assert_eq!(
        serde_json::to_value(&carried.problems).unwrap(),
        json!([
            { "kind": "unsupported_image_format", "format": "svg", "file_name": "ownership.png", "caption": "소유권 그림" },
            { "kind": "unsupported_image_format", "format": "svg", "file_name": "photo-123.jpg" },
        ])
    );
    assert_eq!(carried.tistory, None);
    assert_eq!(carried.threads, None);
    assert_eq!(files.requests().await.len(), 2);
    assert_nothing_uploaded(&h).await;
}

#[tokio::test]
async fn preview_and_carry_judge_a_picture_without_an_extension_the_same_by_downloading_only_it() {
    let files = FakeFiles::start().await;
    files.serve(NOTION_PNG, "ownership.png", "image/png").await;
    // 확장자가 없는 바깥 주소 그림이 실제로는 SVG다.
    files
        .serve(
            EXTERNAL_PHOTO,
            "diagram.svg",
            "image/svg+xml; charset=utf-8",
        )
        .await;
    let h = ready(files.notion_children("children_images_to_carry.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![FakeTistory::attached("attach_first")])
        .await;
    threads::accepts_posts(&h.threads.server).await;
    let expected = json!([
        { "kind": "unsupported_image_format", "format": "svg", "file_name": "photo-123" },
    ]);

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(serde_json::to_value(&preview.problems).unwrap(), expected);
    // 미리보기도 그 그림만 내려받는다. 내려받기는 올리기가 아니다.
    let paths: Vec<String> = files
        .requests()
        .await
        .iter()
        .map(|r| r.url.path().to_owned())
        .collect();
    assert_eq!(paths, [EXTERNAL_PHOTO]);
    assert_nothing_uploaded(&h).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 나르기 전 검사에서 같은 판단으로 걸린다. 같은 제목의 글도 찾지 않는다.
    assert_eq!(serde_json::to_value(&carried.problems).unwrap(), expected);
    assert_eq!(files.requests().await.len(), 2);
    assert!(h.tistory.post_searches().await.is_empty());
    assert_nothing_uploaded(&h).await;
}

#[tokio::test]
async fn carry_stops_at_the_check_on_a_picture_address_tistory_does_not_take_without_downloading_it()
 {
    let files = FakeFiles::start().await;
    files
        .serve("/diagrams/borrow.svg", "diagram.svg", "image/svg+xml")
        .await;
    files.serve(EXTERNAL_PHOTO, "photo.gif", "image/gif").await;
    let h = ready(files.notion_children("children_svg_to_carry.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![FakeTistory::attached("attach_first")])
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // `preview`와 같은 검사(주소의 확장자)에서 걸린다. 그 그림은 내려받지 않는다.
    // 확장자가 없는 그림만 검사에서 내려받아 실제 형식(GIF)을 본다.
    assert_eq!(
        serde_json::to_value(&carried.problems).unwrap(),
        json!([
            { "kind": "unsupported_image_format", "format": "svg", "file_name": "borrow.svg" },
        ])
    );
    let paths: Vec<String> = files
        .requests()
        .await
        .iter()
        .map(|r| r.url.path().to_owned())
        .collect();
    assert_eq!(paths, [EXTERNAL_PHOTO]);
    assert!(h.tistory.post_searches().await.is_empty());
    assert_nothing_uploaded(&h).await;
}

fn failure_reason(outcome: Option<Outcome>) -> String {
    match outcome {
        Some(Outcome::Failed { reason }) => reason,
        other => panic!("실패가 아니다: {other:?}"),
    }
}

/// 두 그림을 모두 받을 수 있는 가짜 파일 서버.
async fn files_with_both_pictures() -> FakeFiles {
    let files = FakeFiles::start().await;
    files.serve(NOTION_PNG, "ownership.png", "image/png").await;
    files.serve(EXTERNAL_PHOTO, "photo.gif", "image/gif").await;
    files
}

#[tokio::test]
async fn carry_makes_no_post_when_a_picture_upload_fails_and_leaves_the_uploaded_ones() {
    let files = files_with_both_pictures().await;
    let h = ready(files.notion_children("children_images_to_carry.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![
            FakeTistory::attached("attach_first"),
            ResponseTemplate::new(500),
        ])
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    let reason = failure_reason(carried.tistory);
    assert!(reason.contains("photo-123.gif"), "{reason}");
    assert!(reason.contains("500"), "{reason}");
    assert!(reason.contains("글을 만들지 않았다"), "{reason}");
    assert!(reason.contains("앞서 올린 그림 1개"), "{reason}");
    assert!(
        matches!(carried.threads, Some(Outcome::NotAttempted { .. })),
        "{:?}",
        carried.threads
    );
    // 실패한 그림을 다시 올리지 않고, 이미 올린 그림을 지우지도 않는다.
    assert_eq!(h.tistory.image_uploads().await.len(), 2);
    assert!(
        h.tistory
            .requests()
            .await
            .iter()
            .all(|r| r.method.as_str() != "DELETE")
    );
    assert!(h.tistory.post_creations().await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_makes_no_post_when_the_picture_upload_answers_strangely() {
    for (strange, why) in [
        // 올리는 사이 로그인이 끊겼다.
        (FakeTistory::login_page(), "Chrome 창"),
        // 서명 없는 주소로는 그림이 깨지므로 참조를 만들지 않는다.
        (
            ResponseTemplate::new(200).set_body_json(json!({
                "name": "ownership.png",
                "url": "https://blog.kakaocdn.net/dna/fake01/aaaaaaaaaaa/AAAAAAAAAAAAAAAAAAAAAFAKEKEY1/img.png",
                "key": "fake01/aaaaaaaaaaa/AAAAAAAAAAAAAAAAAAAAAFAKEKEY1",
                "filename": "img.png",
                "size": 70,
            })),
            "key·filename과 맞지 않는다",
        ),
    ] {
        let files = files_with_both_pictures().await;
        let h = ready(files.notion_children("children_images_to_carry.json")).await;
        h.tistory.accepts_posts().await;
        h.tistory.attach_json(vec![strange]).await;
        threads::accepts_posts(&h.threads.server).await;

        let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

        let reason = failure_reason(carried.tistory);
        assert!(reason.contains("글을 만들지 않았다"), "{reason}");
        assert!(reason.contains(why), "{reason}");
        assert_eq!(h.tistory.image_uploads().await.len(), 1);
        assert!(h.tistory.post_creations().await.is_empty());
        assert!(h.notion_writes().await.is_empty());
    }
}

#[tokio::test]
async fn carry_uploads_nothing_when_a_picture_cannot_be_downloaded() {
    let files = FakeFiles::start().await;
    // Notion 그림 주소가 만료됐다.
    files.respond(NOTION_PNG, ResponseTemplate::new(403)).await;
    files.serve(EXTERNAL_PHOTO, "photo.gif", "image/gif").await;
    let h = ready(files.notion_children("children_images_to_carry.json")).await;
    h.tistory.accepts_posts().await;
    h.tistory
        .attach_json(vec![FakeTistory::attached("attach_first")])
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    let reason = failure_reason(carried.tistory);
    assert!(reason.contains("ownership.png"), "{reason}");
    assert!(reason.contains("403"), "{reason}");
    assert!(reason.contains("내려받지 못해"), "{reason}");
    assert!(
        matches!(carried.threads, Some(Outcome::NotAttempted { .. })),
        "{:?}",
        carried.threads
    );
    assert_nothing_uploaded(&h).await;
}
