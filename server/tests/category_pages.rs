mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use scraper::{ElementRef, Selector};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

async fn 초안(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let created = h.post("/api/posts").session(owner).await.json();
    let id = created["id"].as_str().unwrap();
    let body = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "본문" }] }] });
    let reply = h
        .put(&format!("/api/posts/{id}"))
        .session(owner)
        .json(json!({
            "title": title,
            "body": body,
            "category_id": category,
            "version": created["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 발행한다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let id = post["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/publish"))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 공개_글(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let post = 초안(h, owner, title, category).await;
    발행한다(h, owner, &post).await
}

fn 글_제목(page: &Page) -> Vec<String> {
    page.texts("main .card .cv-title, main .card h3")
}

fn 카테고리_목록(page: &Page) -> Vec<(String, String)> {
    let links = Selector::parse("nav[aria-label='카테고리'] a").unwrap();
    page.html
        .select(&links)
        .map(|a| {
            let depth = a
                .ancestors()
                .filter_map(ElementRef::wrap)
                .filter(|e| e.value().name() == "li")
                .count();
            let text = a.text().collect::<String>();
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let href = a.value().attr("href").unwrap_or_default().to_owned();
            (
                format!("{}{text}", "  ".repeat(depth.saturating_sub(1))),
                href,
            )
        })
        .collect()
}

fn 줄(text: &str, href: &str) -> (String, String) {
    (text.to_owned(), href.to_owned())
}

#[sqlx::test]
async fn 카테고리_글_목록에는_그_카테고리와_하위_카테고리의_공개_글이_최근_발행일_순으로_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    let life = 카테고리(&h, &owner, "일상").await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "소유권", &rust).await;
    공개_글(&h, &owner, "산책", &life).await;
    초안(&h, &owner, "쓰는 중인 글", &dev).await;

    let reply = h.get("/categories/1").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("h1"), ["개발"]);
    assert_eq!(글_제목(&page), ["소유권", "개발 이야기"]);
    assert_eq!(
        page.attrs("main .card time", "datetime"),
        ["2026-12-05", "2026-12-04"]
    );
    let rust_page = h.get("/categories/2").await.page();
    assert_eq!(rust_page.texts("h1"), ["Rust"]);
    assert_eq!(글_제목(&rust_page), ["소유권"]);
}

#[sqlx::test]
async fn 카테고리_글_목록은_경로와_하위_카테고리_구역과_글_구역_순서로_수를_구역_머리에_둔다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    let go = 하위_카테고리(&h, &owner, "Go", &dev).await;
    하위_카테고리(&h, &owner, "빈 하위", &dev).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;
    공개_글(&h, &owner, "소유권", &rust).await;
    공개_글(&h, &owner, "고루틴", &go).await;

    let top = h.get("/categories/1").await.page();
    let sub = h.get("/categories/2").await.page();

    assert_eq!(top.texts("main .sec-h h2"), ["하위 카테고리", "글"]);
    assert_eq!(top.texts("main .sec-h .n"), ["2", "3"]);
    assert_eq!(top.texts("main a.sub"), ["Rust 1", "Go 1"]);
    assert_eq!(top.texts("main nav.path a"), ["홈"]);
    assert_eq!(sub.texts("main .sec-h h2"), ["글"]);
    assert_eq!(sub.texts("main .sec-h .n"), ["1"]);
    assert_eq!(sub.texts("main nav.path a"), ["홈", "개발"]);
    assert!(!top.text().contains("글 3개"));
}

#[sqlx::test]
async fn 카테고리_글_목록은_20편씩_이어_붙고_같은_때_발행한_글은_나중_것이_위다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    for n in 1..=21 {
        let category = if n % 2 == 0 { &dev } else { &rust };
        공개_글(&h, &owner, &format!("글 {n}"), category).await;
    }

    let first = h.get("/categories/1?sort=old").await.page();
    let second = h.get("/categories/1?page=2&sort=old").await.page();

    let expected: Vec<String> = (1..=20).map(|n| format!("글 {n}")).collect();
    assert_eq!(글_제목(&first), expected);
    assert_eq!(
        first.attrs("a[data-more-link]", "href"),
        ["/categories/1?page=2&sort=old"]
    );
    assert_eq!(글_제목(&second), ["글 21"]);
    assert!(second.attrs("a[data-more-link]", "href").is_empty());
    assert_eq!(second.texts(".end-mark"), ["21편을 모두 봤어요"]);
    for missing in [
        "/categories/1?page=3",
        "/categories/1?page=0",
        "/categories/1?page=abc",
    ] {
        assert_eq!(
            h.get(missing).await.status,
            StatusCode::NOT_FOUND,
            "{missing}"
        );
    }
}

#[sqlx::test]
async fn 홈과_글_페이지와_카테고리_글_목록에는_공개_글이_있는_카테고리의_이름과_글_수가_트리로_보인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    let ts = 하위_카테고리(&h, &owner, "TypeScript", &dev).await;
    let life = 카테고리(&h, &owner, "일상").await;
    카테고리(&h, &owner, "빈 카테고리").await;
    let hobby = 카테고리(&h, &owner, "취미").await;
    let photo = 하위_카테고리(&h, &owner, "사진", &hobby).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;
    공개_글(&h, &owner, "소유권", &rust).await;
    공개_글(&h, &owner, "빌림", &rust).await;
    초안(&h, &owner, "타입 이야기", &ts).await;
    공개_글(&h, &owner, "산책", &life).await;
    공개_글(&h, &owner, "필름 사진", &photo).await;

    let expected = [
        줄("개발 3", "/categories/1"),
        줄("  Rust 2", "/categories/2"),
        줄("일상 1", "/categories/4"),
        줄("취미 1", "/categories/6"),
        줄("  사진 1", "/categories/7"),
    ];
    for path in ["/", "/posts/1", "/categories/1", "/categories/7"] {
        let reply = h.get(path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert_eq!(카테고리_목록(&reply.page()), expected, "{path}");
    }
}

#[sqlx::test]
async fn 글_페이지와_글_목록의_카테고리_이름은_카테고리_주소로_링크된다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    공개_글(&h, &owner, "소유권", &rust).await;

    let post = h.get("/posts/1").await.page();
    let links = "main a[href^='/categories/']";
    assert_eq!(post.texts(links), ["개발", "Rust"]);
    assert_eq!(
        post.attrs(links, "href"),
        ["/categories/1", "/categories/2"]
    );
    let category = h.get("/categories/1").await.page();
    assert_eq!(category.texts("main a.sub"), ["Rust 1"]);
    assert_eq!(category.attrs("main a.sub", "href"), ["/categories/2"]);
}

#[sqlx::test]
async fn 비공개로_바꾼_글은_카테고리_글_목록과_글_수에서_빠진다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;
    let hidden = 공개_글(&h, &owner, "소유권", &rust).await;

    let id = hidden["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/unpublish"))
        .session(&owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    let page = h.get("/categories/1").await.page();
    assert_eq!(글_제목(&page), ["개발 이야기"]);
    assert_eq!(카테고리_목록(&page), [줄("개발 1", "/categories/1")]);
    assert_eq!(h.get("/categories/2").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn 카테고리_이름을_바꿔도_카테고리_주소는_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "소유권", &dev).await;

    let reply = h
        .patch(&format!("/api/categories/{dev}"))
        .session(&owner)
        .json(json!({ "name": "프로그래밍" }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    let page = h.get("/categories/1").await.page();
    assert_eq!(page.texts("h1"), ["프로그래밍"]);
    assert_eq!(글_제목(&page), ["소유권"]);
    assert_eq!(카테고리_목록(&page), [줄("프로그래밍 1", "/categories/1")]);
    let post = h.get("/posts/1").await.page();
    assert_eq!(post.texts("main a[href='/categories/1']"), ["프로그래밍"]);
}

#[sqlx::test]
async fn 카테고리_글_목록과_카테고리_목록에는_요청의_블로그_카테고리만_보인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let mine_number_1 = 카테고리(&h, &owner, "개발").await;
    let theirs_number_1 = 카테고리(&h, &other.owner, "남의 카테고리").await;
    let theirs_number_2 = 카테고리(&h, &other.owner, "남의 둘째 카테고리").await;
    공개_글(&h, &owner, "내 글", &mine_number_1).await;
    공개_글(&h, &other.owner, "남의 글", &theirs_number_1).await;
    공개_글(&h, &other.owner, "남의 둘째 글", &theirs_number_2).await;

    let page = h.get("/categories/1").await.page();

    assert_eq!(page.texts("h1"), ["개발"]);
    assert_eq!(글_제목(&page), ["내 글"]);
    assert_eq!(카테고리_목록(&page), [줄("개발 1", "/categories/1")]);
    let reply = h.get("/categories/2").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert!(!reply.text().contains("남의"), "{}", reply.text());
    assert_eq!(
        카테고리_목록(&h.get("/").await.page()),
        [줄("개발 1", "/categories/1")]
    );
}

#[sqlx::test]
async fn 하위까지_공개_글이_없는_카테고리와_없는_카테고리는_주소로_열면_같은_404_페이지다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    카테고리(&h, &owner, "빈 카테고리").await;
    let life = 카테고리(&h, &owner, "일상").await;
    초안(&h, &owner, "쓰는 중인 글", &rust).await;
    공개_글(&h, &owner, "산책", &life).await;
    let not_found = h.get("/posts/999").await;
    assert_eq!(not_found.status, StatusCode::NOT_FOUND);

    for path in [
        "/categories/1",
        "/categories/2",
        "/categories/3",
        "/categories/999",
        "/categories/0",
        "/categories/04",
        "/categories/abc",
        "/categories/",
    ] {
        for session in [None, Some(&owner)] {
            let call = h.get(path);
            let reply = match session {
                Some(s) => call.session(s).await,
                None => call.await,
            };
            assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
            assert_eq!(reply.text(), not_found.text(), "{path}");
        }
    }
    assert_eq!(h.get("/categories/4").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn 카테고리_글_목록은_발행본의_카테고리를_기준으로_한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let published = 공개_글(&h, &owner, "옮길 글", &dev).await;
    let id = published["id"].as_str().unwrap();
    let edited = h
        .put(&format!("/api/posts/{id}"))
        .session(&owner)
        .json(json!({
            "title": published["title"],
            "body": published["body"],
            "category_id": life,
            "version": published["version"],
        }))
        .await;
    assert_eq!(edited.status, StatusCode::OK, "{}", edited.text());

    assert_eq!(글_제목(&h.get("/categories/1").await.page()), ["옮길 글"]);
    assert_eq!(h.get("/categories/2").await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        카테고리_목록(&h.get("/").await.page()),
        [줄("개발 1", "/categories/1")]
    );

    발행한다(&h, &owner, &edited.json()).await;

    assert_eq!(h.get("/categories/1").await.status, StatusCode::NOT_FOUND);
    assert_eq!(글_제목(&h.get("/categories/2").await.page()), ["옮길 글"]);
    assert_eq!(
        카테고리_목록(&h.get("/").await.page()),
        [줄("일상 1", "/categories/2")]
    );
}
