mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use scraper::Selector;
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

async fn 공개_글(h: &Harness, owner: &Session, title: &str, category: &str) -> Value {
    let post = 초안(h, owner, title, category).await;
    let id = post["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/publish"))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

const SIDEBAR: &str = "aside[aria-label='사이드바']";

fn 사이드바(selector: &str) -> String {
    format!("{SIDEBAR} {selector}")
}

#[sqlx::test]
async fn 사이드바에는_어느_화면에서나_블로그_이름과_한_줄_소개와_링크가_있고_비운_것은_빠진다(
    pool: PgPool,
) {
    let mut h = Harness::with(
        pool,
        Setup {
            threads_url: "https://www.threads.net/@broco".into(),
            github_url: "https://github.com/broco".into(),
            ..Setup::default()
        },
    )
    .await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;
    let paths = ["/", "/posts/1", "/categories/1", "/posts/999"];

    for path in paths {
        let page = h.get(path).await.page();
        assert!(
            page.texts(&사이드바("a[href='/']"))
                .contains(&BLOG_NAME.to_owned()),
            "{path}: {}",
            page.source
        );
        assert_eq!(page.texts(&사이드바("p")), [BLOG_TAGLINE], "{path}");
        assert_eq!(
            page.attrs(&사이드바("a[aria-label='Threads']"), "href"),
            ["https://www.threads.net/@broco"],
            "{path}"
        );
        assert_eq!(
            page.attrs(&사이드바("a[aria-label='GitHub']"), "href"),
            ["https://github.com/broco"],
            "{path}"
        );
        assert_eq!(
            page.texts(&사이드바("a[href='https://github.com/Broco98/Ferry']")),
            ["Ferry로 만든 블로그"],
            "{path}"
        );
    }

    h.restart(Setup {
        blog_tagline: String::new(),
        ..Setup::default()
    })
    .await;

    for path in paths {
        let page = h.get(path).await.page();
        assert!(page.texts(&사이드바("p")).is_empty(), "{path}");
        assert!(
            page.attrs(
                &사이드바("a[aria-label='Threads'], a[aria-label='GitHub']"),
                "href"
            )
            .is_empty(),
            "{path}"
        );
    }
}

fn 카테고리_표시(page: &Page) -> Vec<(String, String)> {
    let links = Selector::parse("nav[aria-label='카테고리'] a").unwrap();
    page.html
        .select(&links)
        .map(|a| {
            let text = a.text().collect::<String>();
            let name = text
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned();
            let mark = a.value().attr("aria-current").unwrap_or("-").to_owned();
            (name, mark)
        })
        .collect()
}

fn 펼친_카테고리(page: &Page) -> Vec<String> {
    page.texts("nav[aria-label='카테고리'] details[open] > summary a")
        .iter()
        .map(|text| {
            text.split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

fn 표시(name: &str, mark: &str) -> (String, String) {
    (name.to_owned(), mark.to_owned())
}

#[sqlx::test]
async fn 홈_맨_위에는_휴대폰에서_보일_블로그_이름과_한_줄_소개가_있고_다른_화면에는_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;

    let home = h.get("/").await.page();

    assert_eq!(home.texts("main h1"), [BLOG_NAME]);
    assert_eq!(home.texts("main h1 + p"), [BLOG_TAGLINE]);
    for path in ["/posts/1", "/categories/1", "/posts/999"] {
        let page = h.get(path).await.page();
        let main = page.texts("main").join(" ");
        assert!(!main.contains(BLOG_TAGLINE), "{path}: {main}");
    }
}

#[sqlx::test]
async fn 카테고리_목록은_보고_있는_카테고리와_보고_있는_글의_카테고리를_표시하고_그_상위를_펼쳐_둔다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    let life = 카테고리(&h, &owner, "일상").await;
    let walk = 하위_카테고리(&h, &owner, "산책", &life).await;
    공개_글(&h, &owner, "소유권", &rust).await;
    공개_글(&h, &owner, "공원", &walk).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;

    let rust_page = h.get("/categories/2").await.page();
    assert_eq!(
        카테고리_표시(&rust_page),
        [
            표시("개발", "-"),
            표시("Rust", "page"),
            표시("일상", "-"),
            표시("산책", "-"),
        ]
    );
    assert_eq!(펼친_카테고리(&rust_page), ["개발"]);

    let dev_page = h.get("/categories/1").await.page();
    assert_eq!(
        카테고리_표시(&dev_page),
        [
            표시("개발", "page"),
            표시("Rust", "-"),
            표시("일상", "-"),
            표시("산책", "-"),
        ]
    );
    assert_eq!(펼친_카테고리(&dev_page), ["개발"]);

    let walk_post = h.get("/posts/2").await.page();
    assert_eq!(
        카테고리_표시(&walk_post),
        [
            표시("개발", "-"),
            표시("Rust", "-"),
            표시("일상", "-"),
            표시("산책", "true"),
        ]
    );
    assert_eq!(펼친_카테고리(&walk_post), ["일상"]);

    for path in ["/", "/posts/999"] {
        let page = h.get(path).await.page();
        assert!(
            카테고리_표시(&page).iter().all(|(_, mark)| mark == "-"),
            "{path}"
        );
        assert!(펼친_카테고리(&page).is_empty(), "{path}");
    }
}

#[sqlx::test]
async fn 사이드바의_최근_글은_발행일_최신순_3편이고_공개_글이_없으면_그_구역이_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    for path in ["/", "/posts/1"] {
        let page = h.get(path).await.page();
        assert!(
            page.texts("aside .side-recent").is_empty(),
            "{path}: {}",
            page.source
        );
    }
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;
    h.clock.advance(TimeDelta::days(2));
    let hidden = 공개_글(&h, &owner, "숨길 글", &category).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "셋째 날 글", &category).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "같은 날 먼저 낸 글", &category).await;
    공개_글(&h, &owner, "같은 날 나중 낸 글", &category).await;
    초안(&h, &owner, "쓰는 중인 글", &category).await;
    let id = hidden["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/unpublish"))
        .session(&owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    for path in ["/", "/posts/1", "/categories/1"] {
        let page = h.get(path).await.page();
        let recent = 사이드바("section a[href^='/posts/']");
        assert_eq!(
            page.texts(&recent),
            ["같은 날 나중 낸 글", "같은 날 먼저 낸 글", "셋째 날 글"],
            "{path}"
        );
        assert_eq!(
            page.attrs(&recent, "href"),
            ["/posts/5", "/posts/4", "/posts/3"],
            "{path}"
        );
    }
}

#[sqlx::test]
async fn 없는_글_번호와_비공개_글은_홈으로_가는_단추와_최근_글이_있는_같은_없는_페이지다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let empty_blog = h.get("/posts/1").await;
    assert_eq!(empty_blog.status, StatusCode::NOT_FOUND);
    let page = empty_blog.page();
    assert_eq!(page.texts("main h1"), ["없는 페이지예요"]);
    assert!(page.texts("main a[href^='/posts/']").is_empty());
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let hidden = 공개_글(&h, &owner, "숨길 글", &category).await;
    공개_글(&h, &owner, "작년에 쓴 글", &category).await;
    h.clock.advance(TimeDelta::days(30));
    let owner = h.log_in().await;
    공개_글(&h, &owner, "올해 쓴 글", &category).await;
    let id = hidden["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/unpublish"))
        .session(&owner)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());

    let missing = h.get("/posts/999").await;
    let private = h.get("/posts/1").await;

    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(private.status, StatusCode::NOT_FOUND);
    assert_eq!(private.text(), missing.text());
    let page = missing.page();
    assert_eq!(page.texts("main h1"), ["없는 페이지예요"]);
    assert!(
        page.text().contains("주소가 맞는지 확인해 주세요."),
        "{}",
        page.source
    );
    assert_eq!(page.texts("main a[href='/']"), ["홈으로"]);
    assert_eq!(
        page.texts("main a[href^='/posts/'] time"),
        ["1월 3일", "2026년 12월 4일"]
    );
    assert_eq!(
        page.attrs("main a[href^='/posts/']", "href"),
        ["/posts/3", "/posts/2"]
    );
    assert!(!page.text().contains("숨길 글"), "{}", page.source);
}

const CRUMBS: &str = "header nav[aria-label='경로']";

fn 경로(page: &Page) -> (Vec<String>, Vec<String>) {
    (
        page.texts(&format!("{CRUMBS} a, {CRUMBS} [aria-current='page']")),
        page.attrs(&format!("{CRUMBS} a"), "href"),
    )
}

#[sqlx::test]
async fn 위쪽_막대의_경로는_상위_카테고리와_하위_카테고리와_글_제목이고_카테고리는_링크다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let dev = 카테고리(&h, &owner, "개발").await;
    let rust = 하위_카테고리(&h, &owner, "Rust", &dev).await;
    공개_글(&h, &owner, "소유권 정리", &rust).await;
    공개_글(&h, &owner, "개발 이야기", &dev).await;

    assert_eq!(
        경로(&h.get("/posts/1").await.page()),
        (
            vec!["개발".into(), "Rust".into(), "소유권 정리".into()],
            vec!["/categories/1".into(), "/categories/2".into()]
        )
    );
    assert_eq!(
        경로(&h.get("/posts/2").await.page()),
        (
            vec!["개발".into(), "개발 이야기".into()],
            vec!["/categories/1".into()]
        )
    );
    assert_eq!(
        경로(&h.get("/categories/2").await.page()),
        (
            vec!["개발".into(), "Rust".into()],
            vec!["/categories/1".into()]
        )
    );
    assert_eq!(
        경로(&h.get("/categories/1").await.page()),
        (vec!["개발".into()], vec![])
    );
    assert_eq!(
        경로(&h.get("/posts/999").await.page()),
        (vec!["없는 페이지".into()], vec![])
    );
    let home = h.get("/").await.page();
    assert!(home.texts(CRUMBS).is_empty(), "{}", home.source);
}

fn 오래_캐시해도_된다(reply: &Reply) {
    let cache = reply.headers["cache-control"].to_str().unwrap();
    assert!(cache.contains("max-age=31536000"), "{cache}");
    assert!(cache.contains("immutable"), "{cache}");
}

fn 내용_종류(reply: &Reply) -> &str {
    reply.headers["content-type"].to_str().unwrap()
}

fn 글꼴_주소(css: &str, folder: &str) -> Vec<String> {
    css.match_indices("url(")
        .map(|(at, _)| {
            let rest = &css[at + "url(".len()..];
            let address = &rest[..rest.find(')').unwrap()];
            address.trim_matches(['"', '\'']).to_owned()
        })
        .map(|address| match address.strip_prefix("./") {
            Some(relative) => format!("{folder}/{relative}"),
            None => address,
        })
        .filter(|address| address.starts_with("/fonts/"))
        .collect()
}

async fn 글꼴_파일을_모두_낸다(h: &Harness, addresses: &[String]) {
    for address in addresses {
        let reply = h.get(address).await;
        assert_eq!(reply.status, StatusCode::OK, "{address}");
        assert_eq!(내용_종류(&reply), "font/woff2", "{address}");
        assert!(reply.body.starts_with(b"wOF2"), "{address}");
        오래_캐시해도_된다(&reply);
    }
}

#[sqlx::test]
async fn 글꼴은_블로그_서버가_오래_캐시해도_되게_내고_글꼴마다_라이선스_전문을_함께_낸다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let page = h.get("/").await.page();
    let sheets = page.attrs("link[rel='stylesheet']", "href");
    let pretendard = sheets
        .iter()
        .find(|href| href.starts_with("/fonts/"))
        .unwrap_or_else(|| panic!("글꼴 CSS: {sheets:?}"));
    let public_css = sheets
        .iter()
        .find(|href| href.starts_with("/assets/public.css"))
        .unwrap_or_else(|| panic!("공개 CSS: {sheets:?}"));

    let reply = h.get(pretendard).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(내용_종류(&reply).starts_with("text/css"));
    오래_캐시해도_된다(&reply);
    let css = reply.text();
    assert!(css.contains("'Pretendard Variable'"), "{css}");
    let folder = pretendard.rsplit_once('/').unwrap().0;
    let pieces = 글꼴_주소(&css, folder);
    assert_eq!(pieces.len(), 92);
    글꼴_파일을_모두_낸다(&h, &pieces).await;

    let css = h.get(public_css).await.text();
    let mono = 글꼴_주소(&css, "");
    assert!(
        !mono.is_empty() && mono.iter().all(|a| a.contains("JetBrainsMono")),
        "{mono:?}"
    );
    글꼴_파일을_모두_낸다(&h, &mono).await;

    for license in [
        format!("{folder}/LICENSE.txt"),
        format!("{}/OFL.txt", mono[0].rsplit_once('/').unwrap().0),
    ] {
        let reply = h.get(&license).await;
        assert_eq!(reply.status, StatusCode::OK, "{license}");
        assert!(내용_종류(&reply).starts_with("text/plain"), "{license}");
        assert!(
            reply.text().contains("SIL OPEN FONT LICENSE Version 1.1"),
            "{license}"
        );
    }
    assert_eq!(
        h.get("/fonts/pretendard-1.3.9/없는-글꼴.woff2")
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test]
async fn 공개_페이지의_자바스크립트는_파일_하나를_내용_해시를_붙인_주소로_오래_캐시해도_되게_낸다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    for path in ["/", "/posts/999"] {
        let page = h.get(path).await.page();
        let scripts = page.attrs("script", "src");
        assert_eq!(scripts.len(), 1, "{path}: {scripts:?}");
        let (address, hash) = scripts[0].split_once("?v=").unwrap();
        assert_eq!(address, "/assets/public.js");
        assert_eq!(hash.len(), 16, "{hash}");
        assert!(page.texts("script").iter().all(String::is_empty), "{path}");

        let reply = h.get(&scripts[0]).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert!(내용_종류(&reply).starts_with("text/javascript"));
        오래_캐시해도_된다(&reply);
        assert!(!reply.body.is_empty());
    }
}
