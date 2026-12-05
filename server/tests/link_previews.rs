mod support;

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn html(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.as_bytes().to_vec(), "text/html; charset=utf-8")
}

async fn 페이지를_둔다(page: &MockServer, at: &str, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(at))
        .respond_with(response)
        .mount(page)
        .await;
}

async fn 미리보기(h: &Harness, owner: &Session, url: &str) -> Reply {
    h.post("/api/link-previews")
        .session(owner)
        .json(json!({ "url": url }))
        .await
}

async fn 가져온_미리보기(h: &Harness, owner: &Session, url: &str) -> Value {
    let reply = 미리보기(h, owner, url).await;
    assert_eq!(reply.status, StatusCode::OK, "{url}: {}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 로컬_가짜_페이지에서_제목_대표_그림_사이트_이름을_가져온다(
    pool: PgPool,
) {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/article",
        html(
            r#"<!doctype html>
            <html><head>
              <title>문서 제목</title>
              <meta property="og:title" content="Open Graph 제목">
              <meta property="og:image" content="https://cdn.example.com/og.png">
              <meta property="og:site_name" content="예시 블로그">
            </head><body><p>본문</p></body></html>"#,
        ),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/article", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(
        preview,
        json!({
            "url": url,
            "title": "Open Graph 제목",
            "image_url": "https://cdn.example.com/og.png",
            "site_name": "예시 블로그",
        })
    );
}

#[sqlx::test]
async fn og_title이_없으면_title에서_제목을_읽고_겹친_공백은_한_칸으로_줄인다(
    pool: PgPool,
) {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/plain",
        html("<!doctype html><html><head><title>\n  그냥   문서 제목\n</title></head><body></body></html>"),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/plain", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url, "title": "그냥 문서 제목" }));
}

#[sqlx::test]
async fn 대표_그림은_페이지_주소에_붙인_http나_https_주소로만_준다(
    pool: PgPool,
) {
    let page = MockServer::start().await;
    let with_image = |image: &str| {
        html(&format!(
            r#"<html><head><meta property="og:title" content="그림 있는 글"><meta property="og:image" content="{image}"></head></html>"#
        ))
    };
    페이지를_둔다(&page, "/posts/1", with_image("../images/og.png")).await;
    페이지를_둔다(
        &page,
        "/posts/2",
        with_image("data:image/png;base64,iVBORw0KGgo="),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;

    let relative = 가져온_미리보기(&h, &owner, &format!("{}/posts/1", page.uri())).await;
    let data = 가져온_미리보기(&h, &owner, &format!("{}/posts/2", page.uri())).await;

    assert_eq!(
        relative["image_url"],
        format!("{}/images/og.png", page.uri())
    );
    assert_eq!(data["title"], "그림 있는 글");
    assert!(data.get("image_url").is_none(), "{data}");
}

#[sqlx::test]
async fn 없는_페이지면_오류_없이_주소만_돌려준다(pool: PgPool) {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/gone",
        ResponseTemplate::new(404).set_body_raw(
            "<html><head><title>페이지를 찾을 수 없습니다</title></head></html>",
            "text/html; charset=utf-8",
        ),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/gone", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url }));
}

#[sqlx::test]
async fn 페이지가_5초_안에_오지_않으면_주소만_돌려준다(pool: PgPool) {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/slow",
        html("<html><head><title>늦게 온 페이지</title></head></html>")
            .set_delay(Duration::from_secs(6)),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/slow", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url }));
}

#[sqlx::test]
async fn html이_아니면_주소만_돌려준다(pool: PgPool) {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/photo.png",
        ResponseTemplate::new(200).set_body_raw(b"<title>PNG\x89</title>".to_vec(), "image/png"),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/photo.png", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url }));
}

#[sqlx::test]
async fn html은_앞의_1mb까지만_읽는다(pool: PgPool) {
    let page = MockServer::start().await;
    let padding_1_2mb = "가".repeat(400_000);
    페이지를_둔다(
        &page,
        "/huge",
        html(&format!(
            r#"<html><head><title>앞쪽 제목</title><!-- {padding_1_2mb} --><meta property="og:title" content="1MB 뒤의 제목"></head></html>"#
        )),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;
    let url = format!("{}/huge", page.uri());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url, "title": "앞쪽 제목" }));
}

async fn 옮겨_가게_한다(page: &MockServer, from: &str, to: &str) {
    페이지를_둔다(
        page,
        from,
        ResponseTemplate::new(302).insert_header("location", to),
    )
    .await;
}

#[sqlx::test]
async fn 리다이렉트는_3번까지_따라가고_주소는_처음_받은_주소_그대로다(
    pool: PgPool,
) {
    let page = MockServer::start().await;
    for (from, to) in [("/a1", "/a2"), ("/a2", "/a3"), ("/a3", "/a-end")] {
        옮겨_가게_한다(&page, from, to).await;
    }
    for (from, to) in [
        ("/b1", "/b2"),
        ("/b2", "/b3"),
        ("/b3", "/b4"),
        ("/b4", "/b-end"),
    ] {
        옮겨_가게_한다(&page, from, to).await;
    }
    let end = html("<html><head><title>마지막 페이지</title></head></html>");
    페이지를_둔다(&page, "/a-end", end.clone()).await;
    페이지를_둔다(&page, "/b-end", end).await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;

    let three = 가져온_미리보기(&h, &owner, &format!("{}/a1", page.uri())).await;
    let four = 가져온_미리보기(&h, &owner, &format!("{}/b1", page.uri())).await;

    assert_eq!(
        three,
        json!({ "url": format!("{}/a1", page.uri()), "title": "마지막 페이지" })
    );
    assert_eq!(four, json!({ "url": format!("{}/b1", page.uri()) }));
}

async fn 제목이_있는_페이지_서버() -> MockServer {
    let page = MockServer::start().await;
    페이지를_둔다(
        &page,
        "/inside",
        html("<html><head><title>안쪽 페이지</title></head></html>"),
    )
    .await;
    page
}

#[sqlx::test]
async fn 기본_설정에서는_루프백_주소로_요청하지_않는다(pool: PgPool) {
    let page = 제목이_있는_페이지_서버().await;
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let port = page.address().port();

    let 모두_127_0_0_1인_주소 = [
        "127.0.0.1".to_owned(),
        "[::ffff:127.0.0.1]".to_owned(),
        "0x7f.0.0.1".to_owned(),
        "2130706433".to_owned(),
    ];
    for host in 모두_127_0_0_1인_주소 {
        let url = format!("http://{host}:{port}/inside");

        let preview = 가져온_미리보기(&h, &owner, &url).await;

        assert_eq!(preview, json!({ "url": url }));
    }
    assert_eq!(page.received_requests().await.unwrap_or_default().len(), 0);
}

#[sqlx::test]
async fn 이름을_dns로_푼_ip가_루프백이면_요청하지_않는다(pool: PgPool) {
    let page = 제목이_있는_페이지_서버().await;
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let url = format!("http://localhost:{}/inside", page.address().port());

    let preview = 가져온_미리보기(&h, &owner, &url).await;

    assert_eq!(preview, json!({ "url": url }));
    assert_eq!(page.received_requests().await.unwrap_or_default().len(), 0);
}

#[sqlx::test]
async fn 리다이렉트로_루프백_주소로_옮겨_가면_따라가지_않는다(pool: PgPool) {
    let outside = MockServer::start().await;
    let inside = 제목이_있는_페이지_서버().await;
    let port = inside.address().port();
    옮겨_가게_한다(
        &outside,
        "/to-ip",
        &format!("http://127.0.0.1:{port}/inside"),
    )
    .await;
    옮겨_가게_한다(
        &outside,
        "/to-name",
        &format!("http://localhost:{port}/inside"),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&outside])).await;
    let owner = h.log_in().await;

    for to in ["/to-ip", "/to-name"] {
        let url = format!("{}{to}", outside.uri());

        let preview = 가져온_미리보기(&h, &owner, &url).await;

        assert_eq!(preview, json!({ "url": url }));
    }
    assert_eq!(
        inside.received_requests().await.unwrap_or_default().len(),
        0
    );
}

#[sqlx::test]
async fn http나_https_주소가_아니면_validation이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for url in [
        "ftp://example.com/file",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "example.com/글",
        "",
    ] {
        let reply = 미리보기(&h, &owner, url).await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{url:?}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation", "{url:?}");
    }
}

#[sqlx::test]
async fn 로그인하지_않으면_링크_미리보기를_가져올_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h
        .post("/api/link-previews")
        .json(json!({ "url": "https://example.com/" }))
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.error_code(), "unauthorized");
}

#[sqlx::test]
async fn euc_kr_페이지의_한글_제목을_content_type이나_meta_charset의_문자_집합으로_읽는다(
    pool: PgPool,
) {
    let page = MockServer::start().await;
    let (euc_kr, _, _) = encoding_rs::EUC_KR
        .encode("<html><head><meta charset=\"euc-kr\"><title>옛 한글 사이트</title></head></html>");
    페이지를_둔다(
        &page,
        "/header",
        ResponseTemplate::new(200).set_body_raw(euc_kr.to_vec(), "text/html; charset=EUC-KR"),
    )
    .await;
    페이지를_둔다(
        &page,
        "/meta",
        ResponseTemplate::new(200).set_body_raw(euc_kr.to_vec(), "text/html"),
    )
    .await;
    let h = Harness::with(pool, Setup::with_fake_pages(&[&page])).await;
    let owner = h.log_in().await;

    for at in ["/header", "/meta"] {
        let preview = 가져온_미리보기(&h, &owner, &format!("{}{at}", page.uri())).await;

        assert_eq!(preview["title"], "옛 한글 사이트", "{at}");
    }
}
