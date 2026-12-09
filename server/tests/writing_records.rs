mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

async fn 고친다(h: &Harness, owner: &Session, post: &Value, title: &str, body: Value) -> Value {
    let reply = 글을_저장한다(h, owner, post, json!({ "title": title, "body": body })).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

fn 기록_칸(page: &Page) -> Vec<(String, String)> {
    page.attrs("main .record-cells i", "title")
        .into_iter()
        .zip(page.attrs("main .record-cells i", "class"))
        .collect()
}

async fn 그날(h: &Harness, day: &str) -> (String, String) {
    let prefix = format!("{day} · ");
    기록_칸(&h.get("/").await.page())
        .into_iter()
        .find_map(|(title, class)| {
            title
                .strip_prefix(&prefix)
                .map(|record| (class, record.to_owned()))
        })
        .unwrap_or_else(|| panic!("글쓰기 기록에 {day} 칸이 있다"))
}

fn 칸(class: &str, record: &str) -> (String, String) {
    (class.to_owned(), record.to_owned())
}

fn 한_줄로(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

async fn 요약_줄(h: &Harness) -> String {
    let page = h.get("/").await.page();
    한_줄로(&page.texts("main .record-summary").concat())
}

async fn 숨긴다(h: &Harness, owner: &Session, post: &Value) {
    let reply = 비공개로_바꾼다(h, owner, post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
}

#[sqlx::test]
async fn 같은_날_두_번_고치면_그날의_쓴_양에_쌓인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let post = 고친다(&h, &owner, &post, "", 글자_본문(200)).await;
    assert_eq!(그날(&h, "12월 4일").await, 칸("level-1", "글을 썼어요"));
    h.clock.advance(chrono::TimeDelta::hours(3));
    고친다(&h, &owner, &post, "", 글자_본문(300)).await;

    assert_eq!(그날(&h, "12월 4일").await, 칸("level-2", "글을 썼어요"));
}

#[sqlx::test]
async fn 날짜는_한국_시간으로_나눠_utc_14시_59분과_15시의_저장은_다른_날이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    h.clock.set("2026-12-04T14:59:00Z");
    let post = 고친다(&h, &owner, &post, "", 본문("하나")).await;
    h.clock.set("2026-12-04T15:00:00Z");
    고친다(&h, &owner, &post, "", 본문("하나 둘셋")).await;

    assert_eq!(그날(&h, "12월 4일").await, 칸("level-1", "글을 썼어요"));
    assert_eq!(그날(&h, "12월 5일").await, 칸("level-1", "글을 썼어요"));
}

#[sqlx::test]
async fn 제목과_본문이_그대로인_저장은_남지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;

    let reply = 글을_저장한다(&h, &owner, &post, json!({})).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let reply = 글을_저장한다(
        &h,
        &owner,
        &reply.json(),
        json!({ "category_id": category }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    assert_eq!(그날(&h, "12월 4일").await, 칸("level-0", "기록 없음"));
}

#[sqlx::test]
async fn 글자_수는_같은데_내용이_바뀐_저장은_쓴_양_0으로_그날을_남긴다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let post = 고친다(&h, &owner, &post, "제목", 본문("가나")).await;

    h.clock.set("2026-12-05T10:00:00+09:00");
    let post = 고친다(&h, &owner, &post, "제목", 본문("다라")).await;
    h.clock.set("2026-12-06T10:00:00+09:00");
    let 굵게 = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
        { "type": "text", "text": "다라", "marks": [{ "type": "bold" }] }
    ] }] });
    고친다(&h, &owner, &post, "제목", 굵게).await;

    assert_eq!(그날(&h, "12월 5일").await, 칸("level-1", "글을 썼어요"));
    assert_eq!(그날(&h, "12월 6일").await, 칸("level-1", "글을 썼어요"));
}

#[sqlx::test]
async fn 글을_줄이면_줄인_글자_수만큼_쓴_양에_더한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let post = 고친다(&h, &owner, &post, "", 글자_본문(200)).await;
    고친다(&h, &owner, &post, "", 글자_본문(100)).await;

    assert_eq!(그날(&h, "12월 4일").await, 칸("level-2", "글을 썼어요"));
}

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn 모든_블록과_채우는_문단(image: &Value, filler: usize) -> Value {
    let 칸 = |kind: &str, text: &str| json!({ "type": kind, "content": [문단(text)] });
    json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "level": 2 }, "content": [{ "type": "text", "text": "머리" }] },
        { "type": "bulletList", "content": [{ "type": "listItem", "content": [
            문단("하나"),
            { "type": "orderedList", "attrs": { "start": 1 }, "content": [
                { "type": "listItem", "content": [문단("둘")] }
            ] }
        ] }] },
        { "type": "blockquote", "content": [문단("인용")] },
        { "type": "callout", "content": [문단("콜아웃")] },
        { "type": "codeBlock", "attrs": { "language": "rust" }, "content": [{ "type": "text", "text": "let x = 1;" }] },
        { "type": "horizontalRule" },
        { "type": "table", "content": [{ "type": "tableRow", "content": [
            칸("tableHeader", "칸"),
            칸("tableCell", "두 칸")
        ] }] },
        { "type": "figure", "attrs": {
            "src": image["url"], "width": image["width"], "height": image["height"], "caption": "캡션"
        } },
        문단(&"가".repeat(filler))
    ] })
}

#[sqlx::test]
async fn 코드_블록과_표_칸과_그림_캡션까지_본문의_모든_글자를_센다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let image = 올린_그림(&h, &owner, "ownership.png").await;
    let 머리 = 2;
    let 목록 = 2 + 1;
    let 인용과_콜아웃 = 2 + 3;
    let 코드 = 10;
    let 표 = 1 + 3;
    let 캡션 = 2;
    let 모든_블록의_글자 = 머리 + 목록 + 인용과_콜아웃 + 코드 + 표 + 캡션;

    h.clock.set("2026-12-03T10:00:00+09:00");
    let post = 새_초안(&h, &owner).await;
    let body = 모든_블록과_채우는_문단(&image, 299 - 모든_블록의_글자);
    고친다(&h, &owner, &post, "", body).await;
    h.clock.set(CLOCK_START);
    let post = 새_초안(&h, &owner).await;
    let body = 모든_블록과_채우는_문단(&image, 300 - 모든_블록의_글자);
    고친다(&h, &owner, &post, "", body).await;

    assert_eq!(그날(&h, "12월 3일").await, 칸("level-1", "글을 썼어요"));
    assert_eq!(그날(&h, "12월 4일").await, 칸("level-2", "글을 썼어요"));
}

#[sqlx::test]
async fn 발행하면_쓴_양_0으로_그날을_남기고_비공개로_바꿔도_그날은_남는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let edit = json!({ "title": "글", "body": 본문("본문"), "category_id": category });
    let post = 글을_저장한다(&h, &owner, &post, edit).await.json();

    h.clock.set("2026-12-05T10:00:00+09:00");
    let reply = 발행한다(&h, &owner, &post).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(
        그날(&h, "12월 5일").await,
        칸("level-3 published", "글을 쓰고 1편 발행")
    );
    숨긴다(&h, &owner, &reply.json()).await;
    assert_eq!(그날(&h, "12월 5일").await, 칸("level-1", "글을 썼어요"));
}

#[sqlx::test]
async fn 거절된_저장과_발행은_기록을_남기지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let draft = 새_초안(&h, &owner).await;
    let post = 새_초안(&h, &owner).await;
    let moved = 글을_저장한다(&h, &owner, &post, json!({ "category_id": category })).await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.text());
    let 쓴_글 = json!({ "title": "쓴 제목", "body": 본문("쓴 본문") });
    let 모르는_블록 = json!({ "type": "doc", "content": [{ "type": "taskList", "content": [] }] });
    let mut 없는_글 = post.clone();
    없는_글["id"] = json!("01936f1e-0000-7000-8000-000000000000");
    let mut 쓴_글_없는_카테고리 = 쓴_글.clone();
    쓴_글_없는_카테고리["category_id"] = json!("01936f1e-0000-7000-8000-000000000000");
    let mut 쓴_글_모르는_블록 = 쓴_글.clone();
    쓴_글_모르는_블록["body"] = 모르는_블록;

    let rejected = [
        (
            글을_저장한다(&h, &owner, &moved.json(), 쓴_글_모르는_블록).await,
            "validation",
        ),
        (
            글을_저장한다(&h, &owner, &없는_글, 쓴_글.clone()).await,
            "not_found",
        ),
        (
            글을_저장한다(&h, &owner, &moved.json(), 쓴_글_없는_카테고리).await,
            "not_found",
        ),
        (
            글을_저장한다(&h, &owner, &post, 쓴_글).await,
            "version_conflict",
        ),
        (발행한다(&h, &owner, &post).await, "version_conflict"),
        (발행한다(&h, &owner, &draft).await, "category_required"),
    ];

    for (reply, code) in rejected {
        assert!(!reply.status.is_success(), "{code}: {}", reply.text());
        assert_eq!(reply.error_code(), code);
    }
    assert_eq!(그날(&h, "12월 4일").await, 칸("level-0", "기록 없음"));
    assert_eq!(
        요약_줄(&h).await,
        "지난 1년 동안 0일 글을 썼고, 0편을 발행했어요"
    );
}

#[sqlx::test]
async fn 글을_지워도_글쓰기_기록은_그대로다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let post = 고친다(&h, &owner, &post, "지울 글", 본문("본문")).await;

    let reply = h
        .delete(&format!("/api/posts/{}", post["id"].as_str().unwrap()))
        .session(&owner)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text());
    assert_eq!(그날(&h, "12월 4일").await, 칸("level-1", "글을 썼어요"));
}

#[sqlx::test]
async fn 홈에는_요청한_블로그의_글쓰기_기록만_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let other = h.another_blog().await;
    let mine = 새_초안(&h, &owner).await;
    let theirs = 새_초안(&h, &other.owner).await;

    고친다(&h, &owner, &mine, "", 본문("가나다")).await;
    let theirs = 고친다(&h, &other.owner, &theirs, "", 글자_본문(5_000)).await;
    h.clock.set("2026-12-03T10:00:00+09:00");
    고친다(&h, &other.owner, &theirs, "", 글자_본문(10)).await;
    h.clock.set(CLOCK_START);

    assert_eq!(그날(&h, "12월 4일").await, 칸("level-1", "글을 썼어요"));
    assert_eq!(그날(&h, "12월 3일").await, 칸("level-0", "기록 없음"));
}

#[sqlx::test]
async fn 칸은_그날_쓴_양이_300자_1500자_5000자를_넘을_때마다_한_단계씩_진해진다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let days = [
        ("2026-11-28", "11월 28일", 299, "level-1"),
        ("2026-11-29", "11월 29일", 300, "level-2"),
        ("2026-11-30", "11월 30일", 1_499, "level-2"),
        ("2026-12-01", "12월 1일", 1_500, "level-3"),
        ("2026-12-02", "12월 2일", 4_999, "level-3"),
        ("2026-12-03", "12월 3일", 5_000, "level-4"),
    ];
    for (date, _, amount, _) in days {
        h.clock.set(&format!("{date}T10:00:00+09:00"));
        let post = 새_초안(&h, &owner).await;
        고친다(&h, &owner, &post, "", 글자_본문(amount)).await;
    }
    h.clock.set(CLOCK_START);

    for (_, day, _, level) in days {
        assert_eq!(그날(&h, day).await, 칸(level, "글을 썼어요"), "{day}");
    }
}

#[sqlx::test]
async fn 공개_글을_발행한_날은_점을_찍고_적어도_3단계로_칠하며_발행한_편_수를_보인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    h.clock.set("2026-12-01T10:00:00+09:00");
    본문을_쓴_공개_글(&h, &owner, &category, 10).await;
    본문을_쓴_공개_글(&h, &owner, &category, 10).await;
    h.clock.set("2026-12-02T10:00:00+09:00");
    본문을_쓴_공개_글(&h, &owner, &category, 5_000).await;
    h.clock.set(CLOCK_START);
    let draft = 새_초안(&h, &owner).await;
    고친다(&h, &owner, &draft, "", 글자_본문(10)).await;

    assert_eq!(
        그날(&h, "12월 1일").await,
        칸("level-3 published", "글을 쓰고 2편 발행")
    );
    assert_eq!(
        그날(&h, "12월 2일").await,
        칸("level-4 published", "글을 쓰고 1편 발행")
    );
    assert_eq!(그날(&h, "12월 4일").await, 칸("level-1", "글을 썼어요"));
}

#[sqlx::test]
async fn 오늘까지_53주를_일요일부터_한_열에_한_주씩_그리고_달이_바뀐_주에_달_이름을_단다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    let page = h.get("/").await.page();

    assert_eq!(page.attrs("main .record-grid", "style"), ["--weeks: 53"]);
    let cells = 기록_칸(&page);
    assert_eq!(cells.len(), 52 * 7 + 6);
    assert_eq!(cells[0].0, "2025년 11월 30일 · 기록 없음");
    assert_eq!(cells[cells.len() - 1].0, "12월 4일 · 기록 없음");
    assert_eq!(
        page.texts("main .record-months span"),
        [
            "12월", "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월"
        ]
    );
    assert_eq!(
        page.attrs("main .record-months span", "style"),
        [2, 6, 10, 14, 19, 23, 28, 32, 36, 41, 45, 49]
            .map(|column| format!("grid-column: {column}"))
    );

    h.clock.set("2026-12-06T10:00:00+09:00");
    let page = h.get("/").await.page();

    assert_eq!(page.attrs("main .record-grid", "style"), ["--weeks: 53"]);
    let cells = 기록_칸(&page);
    assert_eq!(cells.len(), 52 * 7 + 1);
    assert_eq!(cells[0].0, "2025년 12월 7일 · 기록 없음");
}

#[sqlx::test]
async fn 맨_끝_주가_새_달이어도_달_이름이_들어갈_3열이_남지_않으면_달지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    h.clock.set("2026-12-06T10:00:00+09:00");

    let page = h.get("/").await.page();

    assert_eq!(
        page.texts("main .record-months span"),
        [
            "12월", "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월"
        ]
    );
    assert_eq!(
        page.attrs("main .record-months span", "style"),
        [1, 5, 9, 13, 18, 22, 27, 31, 35, 40, 44, 48]
            .map(|column| format!("grid-column: {column}"))
    );
}

#[sqlx::test]
async fn 요약_줄은_지난_365일의_글_쓴_날과_그동안_발행한_공개_글_수다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    h.clock.set("2025-12-04T10:00:00+09:00");
    본문을_쓴_공개_글(&h, &owner, &category, 10).await;
    h.clock.set("2025-12-05T10:00:00+09:00");
    본문을_쓴_공개_글(&h, &owner, &category, 10).await;
    h.clock.set("2026-06-01T10:00:00+09:00");
    let hidden = 본문을_쓴_공개_글(&h, &owner, &category, 10).await;
    숨긴다(&h, &owner, &hidden).await;
    h.clock.set(CLOCK_START);
    본문을_쓴_공개_글(&h, &owner, &category, 10).await;

    assert_eq!(
        요약_줄(&h).await,
        "지난 1년 동안 3일 글을 썼고, 2편을 발행했어요"
    );
    assert_eq!(
        그날(&h, "2025년 12월 4일").await,
        칸("level-3 published", "글을 쓰고 1편 발행")
    );
}

#[sqlx::test]
async fn 공개_글과_기록이_없으면_모든_칸이_기록_없음이고_범례는_다섯_단계와_발행한_날이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    let page = h.get("/").await.page();

    let cells = 기록_칸(&page);
    assert!(
        cells
            .iter()
            .all(|(title, class)| class == "level-0" && title.ends_with(" · 기록 없음")),
        "{cells:?}"
    );
    assert_eq!(
        요약_줄(&h).await,
        "지난 1년 동안 0일 글을 썼고, 0편을 발행했어요"
    );
    assert_eq!(
        한_줄로(&page.texts("main .record-legend").concat()),
        "글 쓴 날 적음 많음 발행한 날"
    );
    assert_eq!(
        page.attrs("main .record-legend i", "class"),
        [
            "level-0",
            "level-1",
            "level-2",
            "level-3",
            "level-4",
            "level-3 published"
        ]
    );
}
