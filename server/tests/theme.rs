mod support;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use support::*;

async fn 공개_글(h: &Harness, owner: &Session, title: &str, category: &str) {
    let post = 새_초안(h, owner).await;
    let body = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "본문" }] }] });
    let saved = 글을_저장한다(
        h,
        owner,
        &post,
        json!({ "title": title, "body": body, "category_id": category }),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let saved = saved.json();
    let reply = h
        .post(&format!(
            "/api/posts/{}/publish",
            saved["id"].as_str().unwrap()
        ))
        .session(owner)
        .json(json!({ "version": saved["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
}

const PUBLIC_PAGES: [&str; 4] = ["/", "/posts/1", "/categories/1", "/posts/999"];

#[sqlx::test]
async fn 모든_공개_화면의_사이드바_맨_아래와_접은_아이콘_줄에_테마를_바꾸는_단추가_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;

    for path in PUBLIC_PAGES {
        let page = h.get(path).await.page();
        let buttons = "aside[aria-label='사이드바'] button[data-theme-toggle]";
        assert_eq!(
            page.attrs(buttons, "aria-label"),
            ["다크 모드", "다크 모드"],
            "{path}: {}",
            page.source
        );
        assert_eq!(
            page.attrs(
                "aside[aria-label='사이드바'] a[href='https://github.com/Broco98/Ferry'] + button[data-theme-toggle]",
                "aria-label"
            ),
            ["다크 모드"],
            "{path}: 사이드바 맨 아래 \"Ferry로 만든 블로그\" 오른쪽"
        );
    }
}

#[sqlx::test]
async fn 테마를_그리기_전에_걸도록_공개_페이지는_기기의_밝기를_따른다고_알리고_스크립트를_head에서_바로_돌린다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", &category).await;

    for path in PUBLIC_PAGES {
        let page = h.get(path).await.page();
        assert_eq!(
            page.attrs("head meta[name='color-scheme']", "content"),
            ["light dark"],
            "{path}"
        );
        let scripts = page.attrs("head script[src]", "src");
        assert_eq!(scripts.len(), 1, "{path}: {}", page.source);
        for waits in ["defer", "async", "type"] {
            assert!(
                page.attrs("head script[src]", waits).is_empty(),
                "{path}: 스크립트에 {waits}가 있으면 화면을 먼저 그린다"
            );
        }
    }
}
