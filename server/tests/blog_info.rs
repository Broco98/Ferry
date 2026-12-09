mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 블로그_정보(page: &Page) -> Vec<(String, String)> {
    page.texts("main .blog-info dt")
        .into_iter()
        .zip(page.texts("main .blog-info dd"))
        .collect()
}

fn 정보(pairs: [(&str, &str); 6]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

async fn 홈의_정보(h: &Harness, name: &str) -> String {
    블로그_정보(&h.get("/").await.page())
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("블로그 정보에 {name} 칸이 있다"))
}

async fn 이날_발행한다(h: &Harness, owner: &Session, category: &str, at: &str) -> Value {
    h.clock.set(at);
    본문을_쓴_공개_글(h, owner, category, 10).await
}

async fn 숨긴다(h: &Harness, owner: &Session, post: &Value) {
    let reply = 비공개로_바꾼다(h, owner, post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
}

async fn 고친다(h: &Harness, owner: &Session, post: &Value, body_characters: usize) -> Value {
    let reply = 글을_저장한다(
        h,
        owner,
        post,
        json!({ "body": 글자_본문(body_characters) }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

#[sqlx::test]
async fn 공개_글이_없는_블로그의_홈도_나오고_첫_글은_비고_나머지는_0이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    let reply = h.get("/").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        블로그_정보(&reply.page()),
        정보([
            ("발행한 글", "0편"),
            ("글 쓴 날 (1년)", "0일"),
            ("다 읽는 데", "0분"),
            ("첫 글", "—"),
            ("최장 연속 발행", "0주"),
            ("지금 연속 발행", "0주"),
        ])
    );
}

#[sqlx::test]
async fn 발행한_글과_다_읽는_데는_지금_공개_중인_글만_세고_글마다_분당_500자로_올림한_분을_더한다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    for _ in 0..3 {
        본문을_쓴_공개_글(&h, &owner, &category, 501).await;
    }
    let hidden = 본문을_쓴_공개_글(&h, &owner, &category, 30_000).await;
    숨긴다(&h, &owner, &hidden).await;
    let draft = 새_초안(&h, &owner).await;
    고친다(&h, &owner, &draft, 30_000).await;

    assert_eq!(홈의_정보(&h, "발행한 글").await, "3편");
    assert_eq!(홈의_정보(&h, "다 읽는 데").await, "6분");
}

#[sqlx::test]
async fn 다_읽는_데가_1시간을_넘으면_시간과_분으로_쓰고_딱_맞으면_시간만_쓴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    본문을_쓴_공개_글(&h, &owner, &category, 25_000).await;
    본문을_쓴_공개_글(&h, &owner, &category, 5_000).await;

    assert_eq!(홈의_정보(&h, "다 읽는 데").await, "1시간");

    본문을_쓴_공개_글(&h, &owner, &category, 3_500).await;

    assert_eq!(홈의_정보(&h, "다 읽는 데").await, "1시간 7분");
}

#[sqlx::test]
async fn 첫_글은_공개_글의_가장_이른_발행일이고_올해가_아니면_연도를_붙인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let hidden = 이날_발행한다(&h, &owner, &category, "2024-05-01T10:00:00+09:00").await;
    숨긴다(&h, &owner, &hidden).await;
    let last_year = 이날_발행한다(&h, &owner, &category, "2025-03-02T10:00:00+09:00").await;
    이날_발행한다(&h, &owner, &category, "2026-08-01T10:00:00+09:00").await;
    h.clock.set(CLOCK_START);

    assert_eq!(홈의_정보(&h, "첫 글").await, "2025년 3월 2일");

    숨긴다(&h, &owner, &last_year).await;

    assert_eq!(홈의_정보(&h, "첫 글").await, "8월 1일");
}

#[sqlx::test]
async fn 글_쓴_날은_오늘까지_지난_365일_가운데_글쓰기_기록이_있는_날_수다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let mut post = 새_초안(&h, &owner).await;
    let saves = [
        "2025-12-04T10:00:00+09:00",
        "2025-12-05T10:00:00+09:00",
        "2026-06-01T09:00:00+09:00",
        "2026-06-01T21:00:00+09:00",
        "2026-12-04T09:00:00+09:00",
    ];
    for (n, at) in saves.iter().enumerate() {
        h.clock.set(at);
        post = 고친다(&h, &owner, &post, n + 1).await;
    }
    h.clock.set(CLOCK_START);

    assert_eq!(홈의_정보(&h, "글 쓴 날 (1년)").await, "3일");
}

async fn 연속_발행을_준비한다(h: &Harness, owner: &Session, category: &str) {
    let 다섯_주_이어서 = [
        "2026-09-08T10:00:00+09:00",
        "2026-09-15T10:00:00+09:00",
        "2026-09-22T10:00:00+09:00",
        "2026-09-29T10:00:00+09:00",
        "2026-10-06T10:00:00+09:00",
        "2026-10-07T10:00:00+09:00",
    ];
    for at in 다섯_주_이어서 {
        이날_발행한다(h, owner, category, at).await;
    }
    let hidden = 이날_발행한다(h, owner, category, "2026-11-03T10:00:00+09:00").await;
    숨긴다(h, owner, &hidden).await;
    let 지난_세_주_월요일부터_일요일까지 = [
        "2026-11-10T10:00:00+09:00",
        "2026-11-22T23:00:00+09:00",
        "2026-11-23T10:00:00+09:00",
    ];
    for at in 지난_세_주_월요일부터_일요일까지 {
        이날_발행한다(h, owner, category, at).await;
    }
}

#[sqlx::test]
async fn 이번_주에_발행했으면_지금_연속_발행은_이번_주까지_센다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    연속_발행을_준비한다(&h, &owner, &category).await;
    이날_발행한다(&h, &owner, &category, "2026-11-30T00:30:00+09:00").await;
    h.clock.set(CLOCK_START);

    assert_eq!(홈의_정보(&h, "지금 연속 발행").await, "4주");
    assert_eq!(홈의_정보(&h, "최장 연속 발행").await, "5주");
}

#[sqlx::test]
async fn 이번_주에_아직_발행하지_않았으면_지금_연속_발행은_지난주까지_이어진_것을_센다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    연속_발행을_준비한다(&h, &owner, &category).await;
    h.clock.set(CLOCK_START);

    assert_eq!(홈의_정보(&h, "지금 연속 발행").await, "3주");
    assert_eq!(홈의_정보(&h, "최장 연속 발행").await, "5주");
}

#[sqlx::test]
async fn 지난주에도_발행하지_않았으면_지금_연속_발행은_0주다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    이날_발행한다(&h, &owner, &category, "2026-11-22T10:00:00+09:00").await;
    h.clock.set(CLOCK_START);

    assert_eq!(홈의_정보(&h, "지금 연속 발행").await, "0주");
    assert_eq!(홈의_정보(&h, "최장 연속 발행").await, "1주");
}

#[sqlx::test]
async fn 요청한_블로그의_글과_기록만_세고_주인이_로그인해서_봐도_같다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let mine = 카테고리(&h, &owner, "개발").await;
    let theirs = 카테고리(&h, &other.owner, "남의 카테고리").await;
    본문을_쓴_공개_글(&h, &owner, &mine, 10).await;
    for _ in 0..3 {
        본문을_쓴_공개_글(&h, &other.owner, &theirs, 30_000).await;
    }
    h.clock.set("2026-11-27T10:00:00+09:00");
    본문을_쓴_공개_글(&h, &other.owner, &theirs, 10).await;
    h.clock.set(CLOCK_START);

    let expected = 정보([
        ("발행한 글", "1편"),
        ("글 쓴 날 (1년)", "1일"),
        ("다 읽는 데", "1분"),
        ("첫 글", "12월 4일"),
        ("최장 연속 발행", "1주"),
        ("지금 연속 발행", "1주"),
    ]);
    assert_eq!(블로그_정보(&h.get("/").await.page()), expected);
    assert_eq!(
        블로그_정보(&h.get("/").session(&owner).await.page()),
        expected
    );
}
