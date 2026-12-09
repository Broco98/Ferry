mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn 그림(image: &Value) -> Value {
    json!({
        "type": "figure",
        "attrs": {
            "src": image["url"],
            "width": image["width"],
            "height": image["height"],
            "caption": "",
        }
    })
}

fn 본문(blocks: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": blocks })
}

async fn 공개_글(
    h: &Harness,
    owner: &Session,
    title: &str,
    body: Value,
    category: &str,
) -> Value {
    let created = h.post("/api/posts").session(owner).await.json();
    let id = created["id"].as_str().unwrap();
    let saved = h
        .put(&format!("/api/posts/{id}"))
        .session(owner)
        .json(json!({
            "title": title,
            "body": body,
            "category_id": category,
            "version": created["version"],
        }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let saved = saved.json();
    let published = h
        .post(&format!("/api/posts/{id}/publish"))
        .session(owner)
        .json(json!({ "version": saved["version"] }))
        .await;
    assert_eq!(published.status, StatusCode::OK, "{}", published.text());
    published.json()
}

fn 글자(count: usize) -> String {
    "가".repeat(count)
}

fn 점으로_나눈_줄(line: &str) -> String {
    line.replace('·', " · ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn 카드_아래_줄(page: &Page) -> Vec<String> {
    page.texts("main .card .m")
        .iter()
        .map(|line| 점으로_나눈_줄(line))
        .collect()
}

#[sqlx::test]
async fn 읽는_시간은_500자까지_1분이고_501자부터_2분이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "오백", 본문(vec![문단(&글자(500))]), &category).await;
    공개_글(
        &h,
        &owner,
        "오백일",
        본문(vec![문단(&글자(501))]),
        &category,
    )
    .await;
    공개_글(&h, &owner, "천", 본문(vec![문단(&글자(1000))]), &category).await;
    공개_글(&h, &owner, "천일", 본문(vec![문단(&글자(1001))]), &category).await;

    let page = h.get("/posts?sort=old").await.page();

    let minutes: Vec<String> = 카드_아래_줄(&page)
        .into_iter()
        .map(|line| line.rsplit(" · ").next().unwrap().to_owned())
        .collect();
    assert_eq!(minutes, ["1분", "2분", "2분", "3분"]);
}

#[sqlx::test]
async fn 첫_그림이_있는_글은_그림_표지와_제목을_쓰고_없는_글은_글자_표지에_제목을_쓴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "사진").await;
    let first = 올린_그림(&h, &owner, "ownership.png").await;
    let second = 올린_그림(&h, &owner, "ownership.png").await;
    공개_글(
        &h,
        &owner,
        "글자만",
        본문(vec![문단("그림이 없는 글")]),
        &category,
    )
    .await;
    공개_글(
        &h,
        &owner,
        "그림 글",
        본문(vec![문단("앞 글"), 그림(&first), 그림(&second)]),
        &category,
    )
    .await;

    let page = h.get("/posts?sort=old").await.page();

    assert_eq!(page.texts("main .card .cover:not(.img) .cv-cat"), ["사진"]);
    assert_eq!(
        page.texts("main .card .cover:not(.img) .cv-title"),
        ["글자만"]
    );
    assert_eq!(page.texts("main .card h3"), ["그림 글"]);
    let covers = page.attrs("main .card .cover.img", "style");
    assert_eq!(covers.len(), 1);
    assert!(
        covers[0].contains(first["url"].as_str().unwrap()),
        "{covers:?}"
    );
    assert_eq!(page.attrs("main .row .cover.img", "style"), covers);
    assert_eq!(page.attrs("main .row.nocover", "href"), ["/posts/1"]);
}

#[sqlx::test]
async fn 카드와_목록의_한_줄은_본문_첫_문단의_앞부분을_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let image = 올린_그림(&h, &owner, "ownership.png").await;
    공개_글(
        &h,
        &owner,
        "글",
        본문(vec![그림(&image), 문단("첫 문단입니다"), 문단("둘째 문단")]),
        &category,
    )
    .await;

    let page = h.get("/posts").await.page();

    assert_eq!(page.texts("main .card p"), ["첫 문단입니다"]);
    assert_eq!(page.texts("main .row-intro"), ["첫 문단입니다"]);
}

#[sqlx::test]
async fn 카드_아래_줄은_카테고리_발행일_읽는_시간이고_올해가_아니면_연도를_쓴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "회고").await;
    공개_글(&h, &owner, "작년 글", 본문(vec![문단("본문")]), &category).await;
    h.clock.advance(TimeDelta::days(40));
    let owner = h.log_in().await;
    공개_글(&h, &owner, "올해 글", 본문(vec![문단("본문")]), &category).await;

    let page = h.get("/posts?sort=old").await.page();

    assert_eq!(
        카드_아래_줄(&page),
        ["회고 · 2026년 12월 4일 · 1분", "회고 · 1월 13일 · 1분"]
    );
    assert_eq!(
        page.texts("main .row-meta")
            .iter()
            .map(|line| 점으로_나눈_줄(line))
            .collect::<Vec<_>>(),
        ["회고 · 2026년 12월 4일 · 1분", "회고 · 1월 13일 · 1분"]
    );
}

#[sqlx::test]
async fn 글자_표지의_색은_상위_카테고리를_번호_순으로_돌려_쓰고_하위는_상위를_따른다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let mut tops = Vec::new();
    for n in 1..=7 {
        tops.push(카테고리(&h, &owner, &format!("분류 {n}")).await);
    }
    let child = 하위_카테고리(&h, &owner, "하위", &tops[1]).await;
    for (n, top) in tops.iter().enumerate() {
        공개_글(
            &h,
            &owner,
            &format!("글 {n}"),
            본문(vec![문단("본문")]),
            top,
        )
        .await;
    }
    공개_글(&h, &owner, "하위 글", 본문(vec![문단("본문")]), &child).await;

    let page = h.get("/posts?sort=old").await.page();

    let classes = page.attrs("main .card .cover", "class");
    let color = |class: &str| class.rsplit("cover-color-").next().unwrap().to_owned();
    let colors: Vec<String> = classes.iter().map(|c| color(c)).collect();
    assert_eq!(colors, ["0", "1", "2", "3", "4", "5", "0", "1"]);
}
