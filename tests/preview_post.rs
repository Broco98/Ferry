//! `preview(글 링크)`의 글 검사와 Threads 본문: 글이 글 DB에 있는지, 글 DB가 규격에 맞는지,
//! 소개 문구가 있고 500자 안인지 보고, Threads에 올라갈 본문(소개 문구)과 링크 자리를 보여 준다.

mod support;

use chrono::TimeDelta;
use ferry::core::{Problem, SpecMismatch, ThreadsPreview};
use serde_json::{Map, Value, json};
use support::{Harness, fixture, notion, threads, tistory, tistory::FakeTistory};

/// 티스토리에 나르기 전, Threads 본문에 붙을 링크 자리.
const LINK_PLACEHOLDER: &str = "{티스토리 나른 글 주소}";

/// fixture 글의 속성 맵을 고친 페이지 응답.
fn post_with(change: impl FnOnce(&mut Map<String, Value>)) -> Value {
    let mut page = fixture("notion/page_post.json");
    change(page["properties"].as_object_mut().unwrap());
    page
}

fn intro(text: &str) -> Value {
    json!({
        "id": "In%3Ft",
        "type": "rich_text",
        "rich_text": [
            { "type": "text", "text": { "content": text, "link": null }, "annotations": { "bold": false, "italic": false, "strikethrough": false, "underline": false, "code": false, "color": "default" }, "plain_text": text, "href": null }
        ]
    })
}

/// 준비와 연결을 마친 컴퓨터에서, 이 페이지 응답과 문단 하나짜리 본문으로 미리보기를 한다.
async fn preview_of(page: Option<Value>) -> (Harness, ferry::core::Preview) {
    let h = Harness::ready_to_carry().await;
    if let Some(page) = page {
        notion::page(&h.notion, notion::POST_ID, page).await;
    }
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();
    (h, preview)
}

#[tokio::test]
async fn preview_shows_the_intro_as_the_threads_text_with_a_placeholder_for_the_tistory_link() {
    let (h, preview) = preview_of(None).await;

    assert_eq!(
        preview.threads,
        Some(ThreadsPreview {
            text: "소유권을 처음 공부하며 헷갈렸던 세 가지를 정리했다.".into(),
            link: LINK_PLACEHOLDER.into(),
        })
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn preview_links_the_threads_text_to_the_tistory_post_once_it_has_been_carried() {
    let (_, preview) = preview_of(Some(post_with(|p| {
        p["티스토리"] =
            json!({"id": "Ts%7Bt", "type": "url", "url": "https://example-blog.tistory.com/12"});
    })))
    .await;

    assert_eq!(
        preview.threads.unwrap().link,
        "https://example-blog.tistory.com/12"
    );
}

#[tokio::test]
async fn preview_finds_properties_by_id_even_after_they_are_renamed() {
    let (_, preview) = preview_of(Some(post_with(|p| {
        let intro = p.remove("소개 문구").unwrap();
        p.insert("Threads 문구".into(), intro);
        let tistory = p.remove("티스토리").unwrap();
        p.insert("Tistory 주소".into(), tistory);
    })))
    .await;

    assert_eq!(
        preview.threads.unwrap().text,
        "소유권을 처음 공부하며 헷갈렸던 세 가지를 정리했다."
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_of_a_page_outside_the_posts_db_says_it_is_not_in_the_posts_db() {
    let mut page = fixture("notion/page_ferry.json");
    page["id"] = json!(notion::POST_ID);
    page["parent"] = json!({"type": "page_id", "page_id": notion::FERRY_PAGE_ID});
    let (_, preview) = preview_of(Some(page)).await;

    assert_eq!(preview.problems, [Problem::NotInPostsDb]);
    assert_eq!(preview.threads, None);
    // 본문은 그래도 보여 준다.
    assert_eq!(
        preview.tistory_html,
        r#"<p data-ke-size="size16">소유권은 값마다 주인이 하나라는 규칙이다.</p>"#
    );
}

#[tokio::test]
async fn preview_of_a_post_in_another_db_says_it_is_not_in_the_posts_db() {
    let (_, preview) = preview_of(Some({
        let mut page = fixture("notion/page_post.json");
        page["parent"]["data_source_id"] = json!("d5000000-0000-4000-8000-0000000000ee");
        page
    }))
    .await;

    assert_eq!(preview.problems, [Problem::NotInPostsDb]);
}

#[tokio::test]
async fn preview_says_what_differs_when_the_posts_db_does_not_match_the_spec() {
    let (_, preview) = preview_of(Some(post_with(|p| {
        p.remove("나른 날짜");
        p["티스토리"] = json!({"id": "Ts%7Bt", "type": "rich_text", "rich_text": []});
    })))
    .await;

    assert_eq!(
        preview.problems,
        [
            Problem::PostsDbMismatch {
                mismatch: SpecMismatch::WrongType {
                    property: "티스토리".into(),
                    name: "티스토리".into(),
                    expected_type: "url".into(),
                    found_type: "rich_text".into(),
                }
            },
            Problem::PostsDbMismatch {
                mismatch: SpecMismatch::Missing {
                    property: "나른 날짜".into(),
                    expected_type: "date".into(),
                }
            },
        ]
    );
    // 소개 문구는 규격대로라서 그대로 보여 준다. 티스토리 칸을 읽을 수 없으니 링크는 자리표시다.
    assert_eq!(
        preview.threads,
        Some(ThreadsPreview {
            text: "소유권을 처음 공부하며 헷갈렸던 세 가지를 정리했다.".into(),
            link: LINK_PLACEHOLDER.into(),
        })
    );
}

#[tokio::test]
async fn preview_says_when_the_intro_is_empty() {
    for empty in [
        json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []}),
        intro("  \n "),
    ] {
        let (_, preview) = preview_of(Some(post_with(|p| {
            p["소개 문구"] = empty;
        })))
        .await;

        assert_eq!(preview.problems, [Problem::IntroEmpty]);
    }
}

#[tokio::test]
async fn preview_counts_the_intro_in_graphemes_and_says_when_it_is_over_500() {
    // 조합형 한글 '한'(코드포인트 셋)과 가족 이모지(코드포인트 일곱)는 글자 하나다.
    let hangul = "\u{1112}\u{1161}\u{11AB}";
    let family = "👨‍👩‍👧‍👦";
    let exactly_500 = format!("{}{}", hangul.repeat(499), family);
    let (_, preview) = preview_of(Some(post_with(|p| {
        p["소개 문구"] = intro(&exactly_500);
    })))
    .await;
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
    assert_eq!(preview.threads.unwrap().text, exactly_500);

    let (_, preview) = preview_of(Some(post_with(|p| {
        p["소개 문구"] = intro(&format!("{exactly_500}!"));
    })))
    .await;
    assert_eq!(
        preview.problems,
        [Problem::IntroTooLong {
            length: 501,
            limit: 500
        }]
    );
}

#[tokio::test]
async fn preview_lists_post_problems_together_with_blocks_it_cannot_carry() {
    let h = Harness::prepared().await;
    notion::page(
        &h.notion,
        notion::POST_ID,
        post_with(|p| {
            p["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
        }),
    )
    .await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_with_to_do.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert!(
        preview.problems.contains(&Problem::IntroEmpty),
        "{:?}",
        preview.problems
    );
    assert!(
        preview.problems.iter().any(|p| matches!(
            p,
            Problem::UnsupportedBlock { block_type, .. } if block_type == "to_do"
        )),
        "{:?}",
        preview.problems
    );
}

#[tokio::test]
async fn preview_without_a_ferry_page_says_to_run_ferry_connect_notion() {
    let h = Harness::with_notion_connected().await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("Ferry 페이지"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn preview_before_prepare_says_to_prepare_the_posts_db() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("글 DB가 아직 없다"), "{message}");
    assert!(message.contains("Ferry 준비해 줘"), "{message}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn preview_shows_the_connection_checks_of_carry_without_opening_the_login_window() {
    // Threads는 연결하지 않았고, 티스토리는 로그인이 끊겼다.
    let h = Harness::prepared().await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::redirect_to_login(tistory::BLOG))
        .await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(preview.problems.len(), 2, "{:?}", preview.problems);
    assert!(
        matches!(&preview.problems[0], Problem::ThreadsNotConnected { message } if message.contains("`ferry setup`")),
        "{:?}",
        preview.problems
    );
    assert_eq!(preview.problems[1], Problem::TistoryLoggedOut);
    // 미리보기는 창을 띄우지 않는다. 세션 확인(읽기)만 한다.
    assert_eq!(h.tistory.window.opened(), 0);
    assert!(
        h.tistory
            .requests()
            .await
            .iter()
            .all(|r| r.method.as_str() == "GET")
    );
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn preview_asks_to_connect_threads_again_when_threads_rejects_the_token() {
    let h = Harness::ready_to_carry().await;
    threads::rejects_the_token(&h.threads.server).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(
        preview.problems,
        [Problem::ThreadsNotConnected {
            message: ferry::core::Error::ThreadsTokenRejected.to_string()
        }]
    );
    assert_eq!(threads::token_checks(&h).await.len(), 1);
}

#[tokio::test]
async fn preview_says_when_the_category_is_not_on_tistory() {
    let (h, preview) = preview_of(Some(post_with(|p| {
        p["카테고리"] = json!({"id": "Ca%3Bt", "type": "select", "select": {"id": "5e100000-0000-4000-8000-000000000009", "name": "여행", "color": "gray"}});
    })))
    .await;

    assert_eq!(
        preview.problems,
        [Problem::TistoryCategoryMissing {
            category: "여행".into()
        }]
    );
    assert!(
        h.tistory
            .requests()
            .await
            .iter()
            .all(|r| r.method.as_str() == "GET")
    );
}

#[tokio::test]
async fn preview_does_not_check_destinations_already_carried_but_still_shows_the_html() {
    // 연결은 하나도 하지 않았고, 소개 문구는 비었고, 본문에는 지원하지 않는 블록이 있다.
    let h = Harness::prepared().await;
    notion::page(
        &h.notion,
        notion::POST_ID,
        post_with(|p| {
            p["티스토리"] =
                json!({"id": "Ts%7Bt", "type": "url", "url": "https://example-blog.tistory.com/12"});
            p["Threads"] = json!({"id": "Th%7Dr", "type": "url", "url": "https://www.threads.com/@example_user/post/AbCdEf12345"});
            p["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
        }),
    )
    .await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_with_to_do.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // `carry`처럼 이미 나른 도착지의 검사는 하지 않는다.
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
    assert!(!preview.tistory_html.is_empty());
    assert!(h.tistory.requests().await.is_empty());
    assert!(h.threads.requests().await.is_empty());
}

#[tokio::test]
async fn preview_renews_the_threads_token_after_24_hours_and_is_not_stopped_when_renewal_fails() {
    for (status, body, renewed) in threads::renewal_cases() {
        let h = Harness::ready_to_carry().await;
        // Threads에 이미 나른 글이라 Threads 검사는 하지 않는다.
        notion::page(
            &h.notion,
            notion::POST_ID,
            post_with(|p| {
                p["Threads"] = json!({"id": "Th%7Dr", "type": "url", "url": "https://www.threads.com/@example_user/post/AbCdEf12345"});
            }),
        )
        .await;
        notion::children(
            &h.notion,
            notion::POST_ID,
            fixture("notion/children_paragraph.json"),
        )
        .await;
        threads::refresh_token(&h.threads.server, status, body).await;
        h.clock.advance(TimeDelta::hours(25));

        let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

        // 도구가 돌 때 갱신 규칙은 돈다. 갱신에 실패해도 미리보기를 막지 않는다.
        assert!(preview.problems.is_empty(), "{:?}", preview.problems);
        assert_eq!(threads::refreshes(&h).await.len(), 1);
        let expected = if renewed {
            threads::REFRESHED_TOKEN
        } else {
            threads::LONG_LIVED_TOKEN
        };
        assert_eq!(threads::kept_access_token(&h), expected);
    }
}
