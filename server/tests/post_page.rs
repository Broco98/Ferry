mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn 제목(level: u8, text: &str) -> Value {
    json!({ "type": "heading", "attrs": { "level": level }, "content": [{ "type": "text", "text": text }] })
}

fn 문서(blocks: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": blocks })
}

async fn 저장한_글(
    h: &Harness,
    owner: &Session,
    title: &str,
    body: Value,
    category: &str,
) -> Value {
    let post = 새_초안(h, owner).await;
    let reply = 글을_저장한다(
        h,
        owner,
        &post,
        json!({ "title": title, "body": body, "category_id": category }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 발행했다(h: &Harness, owner: &Session, post: &Value) -> Value {
    let reply = 발행한다(h, owner, post).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

async fn 본문이_있는_공개_글(
    h: &Harness,
    owner: &Session,
    title: &str,
    body: Value,
    category: &str,
) -> Value {
    let post = 저장한_글(h, owner, title, body, category).await;
    발행했다(h, owner, &post).await
}

async fn 공개_글(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    본문이_있는_공개_글(h, owner, title, 문서(vec![문단("본문")]), category).await
}

fn 머리_정보(page: &Page) -> Vec<String> {
    page.texts("main .v-meta > :not(.dot)")
}

#[sqlx::test]
async fn 글_머리에는_카테고리_경로와_제목과_발행일과_읽는_시간이_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    본문이_있는_공개_글(&h, &owner, "Rust 소유권 정리", 글자_본문(1001), &rust).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;

    let page = h.get("/posts/1").await.page();
    let top = h.get("/posts/2").await.page();

    assert_eq!(page.texts("main .v-cat a"), ["개발", "Rust"]);
    assert_eq!(
        page.attrs("main .v-cat a", "href"),
        ["/categories/1", "/categories/2"]
    );
    assert_eq!(page.texts("main h1"), ["Rust 소유권 정리"]);
    assert_eq!(머리_정보(&page), ["2026년 12월 4일", "3분 읽기"]);
    assert_eq!(page.attrs("main .v-meta time", "datetime"), ["2026-12-04"]);
    assert_eq!(top.texts("main .v-cat a"), ["개발"]);
    assert_eq!(머리_정보(&top), ["2026년 12월 4일", "1분 읽기"]);
}

#[sqlx::test]
async fn 발행일보다_뒤의_날에_다시_발행한_글만_마지막으로_발행한_날을_고침으로_덧붙인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "한 번 발행한 글", &category).await;
    let same_day = 공개_글(&h, &owner, "같은 날 다시 발행한 글", &category).await;
    발행했다(&h, &owner, &same_day).await;
    let later = 공개_글(&h, &owner, "며칠 뒤 다시 발행한 글", &category).await;
    h.clock.advance(TimeDelta::days(2));
    발행했다(&h, &owner, &later).await;

    let once = h.get("/posts/1").await.page();
    let again_same_day = h.get("/posts/2").await.page();
    let again_later = h.get("/posts/3").await.page();

    assert_eq!(머리_정보(&once), ["2026년 12월 4일", "1분 읽기"]);
    assert_eq!(머리_정보(&again_same_day), ["2026년 12월 4일", "1분 읽기"]);
    assert_eq!(
        머리_정보(&again_later),
        ["2026년 12월 4일", "1분 읽기", "12월 6일 고침"]
    );
    assert_eq!(
        again_later.attrs("main .v-meta [title]", "title"),
        ["발행한 뒤 고쳐서 다시 발행한 날"]
    );
    assert_eq!(
        again_later.attrs("main .v-meta time", "datetime"),
        ["2026-12-04", "2026-12-06"]
    );
}

#[sqlx::test]
async fn 고친_날이_올해가_아니면_연도를_붙인다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 공개_글(&h, &owner, "해를 넘긴 글", &category).await;
    h.clock.advance(TimeDelta::days(3));
    발행했다(&h, &owner, &post).await;

    h.clock.set("2027-01-05T10:00:00+09:00");
    let page = h.get("/posts/1").await.page();

    assert_eq!(
        머리_정보(&page),
        ["2026년 12월 4일", "1분 읽기", "2026년 12월 7일 고침"]
    );
}

fn 본문_제목_id(page: &Page) -> Vec<String> {
    page.attrs("main .post-body h2, main .post-body h3", "id")
}

fn 차례(page: &Page) -> Vec<(String, String)> {
    let texts = page.texts("nav[aria-label='차례'] a");
    let hrefs = page.attrs("nav[aria-label='차례'] a", "href");
    texts.into_iter().zip(hrefs).collect()
}

fn 줄(text: &str, href: &str) -> (String, String) {
    (text.to_owned(), href.to_owned())
}

#[sqlx::test]
async fn 본문_제목_1단계와_2단계에_겹치지_않는_id와_고리를_달고_차례는_그_id로_간다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let body = 문서(vec![
        제목(1, "들어가며"),
        문단("첫 문단"),
        제목(2, "준비할 것"),
        제목(3, "차례에 없는 제목"),
        제목(1, "들어가며"),
        json!({ "type": "heading", "attrs": { "level": 1 }, "content": [
            { "type": "text", "text": "Rust 1.97의 " },
            { "type": "text", "marks": [{ "type": "code" }], "text": "let" },
            { "type": "text", "text": " 체인!" },
        ] }),
    ]);
    본문이_있는_공개_글(&h, &owner, "제목이 많은 글", body, &category).await;

    let page = h.get("/posts/1").await.page();

    assert_eq!(
        본문_제목_id(&page),
        ["들어가며", "준비할-것", "들어가며-2", "rust-197의-let-체인"]
    );
    assert!(page.attrs("main .post-body h4", "id").is_empty());
    assert_eq!(
        page.attrs("main .post-body a[data-anchor]", "href"),
        [
            "#들어가며",
            "#준비할-것",
            "#들어가며-2",
            "#rust-197의-let-체인"
        ]
    );
    assert_eq!(
        차례(&page),
        [
            줄("들어가며", "#들어가며"),
            줄("준비할 것", "#준비할-것"),
            줄("들어가며", "#들어가며-2"),
            줄("Rust 1.97의 let 체인!", "#rust-197의-let-체인"),
        ]
    );
    assert_eq!(
        page.texts("nav[aria-label='차례'] a.toc-sub"),
        ["준비할 것"],
        "2단계 제목은 들여 쓴다"
    );
}

#[sqlx::test]
async fn 본문_제목의_id는_화면_틀의_id와_겹치지_않는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "사이드바 최근 글이 보이게 하는 글", &category).await;
    let body = 문서(vec![
        제목(1, "Sidebar"),
        제목(1, "side recent title"),
        제목(1, "content"),
        제목(2, "menu close"),
    ]);
    본문이_있는_공개_글(&h, &owner, "틀과 같은 이름의 제목", body, &category).await;

    let page = h.get("/posts/2").await.page();

    let mut ids = page.attrs("[id]", "id");
    let all = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), all, "{}", page.source);
    assert_eq!(
        본문_제목_id(&page),
        [
            "sidebar-2",
            "side-recent-title-2",
            "content-2",
            "menu-close-2"
        ]
    );
}

#[sqlx::test]
async fn 본문에_제목이_없으면_차례도_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    본문이_있는_공개_글(
        &h,
        &owner,
        "제목 없는 본문",
        문서(vec![문단("문단만"), 제목(3, "3단계 제목만")]),
        &category,
    )
    .await;

    let page = h.get("/posts/1").await.page();

    assert!(
        page.texts("nav[aria-label='차례']").is_empty(),
        "{}",
        page.source
    );
}

fn 다른_글(page: &Page) -> Vec<(String, String)> {
    let titles = page.texts("main .post-end .rel-list a b");
    let dates = page.texts("main .post-end .rel-list a time");
    titles.into_iter().zip(dates).collect()
}

#[sqlx::test]
async fn 글_끝에는_같은_카테고리의_다른_공개_글_가운데_최근_4편과_모두_보기_단추가_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    let go = 하위_카테고리(&h, &owner, "Go", &dev).await;
    for n in 1..=6 {
        공개_글(&h, &owner, &format!("Rust 글 {n}"), &rust).await;
        h.clock.advance(TimeDelta::days(1));
    }
    공개_글(&h, &owner, "Go 글", &go).await;
    저장한_글(&h, &owner, "Rust 초안", 문서(vec![문단("초안")]), &rust).await;

    let page = h.get("/posts/3").await.page();

    assert_eq!(
        다른_글(&page),
        [
            줄("Rust 글 6", "12월 9일"),
            줄("Rust 글 5", "12월 8일"),
            줄("Rust 글 4", "12월 7일"),
            줄("Rust 글 2", "12월 5일"),
        ]
    );
    assert_eq!(
        page.attrs("main .post-end .rel-list a", "href"),
        ["/posts/6", "/posts/5", "/posts/4", "/posts/2"]
    );
    assert_eq!(page.texts("main .post-end .rel-kicker a"), ["개발"]);
    assert_eq!(
        page.attrs("main .post-end .rel-kicker a", "href"),
        ["/categories/1"]
    );
    assert_eq!(page.texts("main .post-end h2"), ["Rust의 다른 글"]);
    assert_eq!(page.attrs("main .post-end h2 a", "href"), ["/categories/2"]);
    assert_eq!(page.texts("main .post-end a.rel-all"), ["6편 모두 보기"]);
    assert_eq!(
        page.attrs("main .post-end a.rel-all", "href"),
        ["/categories/2"]
    );
}

#[sqlx::test]
async fn 다른_글이_4편뿐이면_모두_보기_단추가_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    for n in 1..=5 {
        공개_글(&h, &owner, &format!("글 {n}"), &category).await;
    }

    let page = h.get("/posts/1").await.page();

    assert_eq!(다른_글(&page).len(), 4);
    assert!(page.texts("main .post-end a.rel-all").is_empty());
}

#[sqlx::test]
async fn 상위_카테고리가_없는_글의_다른_글에는_경로_줄이_없고_하위_카테고리의_글도_든다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "소유권", &rust).await;

    let page = h.get("/posts/1").await.page();

    assert_eq!(다른_글(&page), [줄("소유권", "12월 5일")]);
    assert!(page.texts("main .post-end .rel-kicker").is_empty());
    assert_eq!(page.texts("main .post-end h2"), ["개발의 다른 글"]);
    assert!(page.texts("main .post-end a.rel-all").is_empty());
}

#[sqlx::test]
async fn 같은_카테고리에_다른_공개_글이_없으면_다른_글_구역이_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    공개_글(&h, &owner, "혼자인 글", &dev).await;
    공개_글(&h, &owner, "산책", &life).await;

    let page = h.get("/posts/1").await.page();

    assert!(
        page.texts("main .post-end h2").is_empty(),
        "{}",
        page.source
    );
    assert!(다른_글(&page).is_empty());
}

fn 이전_다음(page: &Page) -> (Vec<String>, Vec<String>) {
    (
        page.attrs("main .pn a[rel='prev']", "href"),
        page.attrs("main .pn a[rel='next']", "href"),
    )
}

#[sqlx::test]
async fn 이전_글과_다음_글은_모든_공개_글을_발행일_순으로_놓은_바로_앞과_뒤의_글이다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let life = 카테고리(&h, &owner, "일상").await;
    let first = 공개_글(&h, &owner, "첫 글", &dev).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "둘째 글", &life).await;
    let hidden = 공개_글(&h, &owner, "숨긴 글", &dev).await;
    let hidden = 비공개로_바꾼다(&h, &owner, &hidden).await;
    assert_eq!(hidden.status, StatusCode::OK, "{}", hidden.text());
    공개_글(&h, &owner, "셋째 글", &dev).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "넷째 글", &dev).await;
    발행했다(&h, &owner, &first).await;

    let oldest = h.get("/posts/1").await.page();
    let middle = h.get("/posts/4").await.page();
    let newest = h.get("/posts/5").await.page();

    assert_eq!(이전_다음(&oldest), (vec![], vec!["/posts/2".to_owned()]));
    assert_eq!(
        이전_다음(&middle),
        (vec!["/posts/2".to_owned()], vec!["/posts/5".to_owned()])
    );
    assert_eq!(이전_다음(&newest), (vec!["/posts/4".to_owned()], vec![]));
    assert_eq!(middle.texts("main .pn a[rel='prev'] b"), ["둘째 글"]);
    assert_eq!(middle.texts("main .pn a[rel='next'] b"), ["넷째 글"]);
}

#[sqlx::test]
async fn 링크_복사_단추는_자바스크립트가_있을_때만_보이고_서버_주소로_된_글_주소를_담는다(
    pool: PgPool,
) {
    let setup = Setup {
        public_url: "https://blog.example.com".into(),
        ..Setup::default()
    };
    let h = Harness::with(pool, setup).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "나눌 글", &category).await;

    let page = h.get("/posts/1").await.page();

    let button = "header[data-top-bar] .top-end button.needs-js[data-copy-link]";
    assert_eq!(
        page.attrs(button, "data-copy-link"),
        ["https://blog.example.com/posts/1"]
    );
    assert_eq!(page.texts(button), ["링크 복사"]);
}
