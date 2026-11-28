//! `carry(글 링크)`의 티스토리 나르기: 아직 나르지 않은 글을 티스토리에 공개 글로 올리고, 그 주소를 곧바로
//! Notion에 적은 뒤 Threads로 이어 나른다. 그림 나르기는 `carry_images.rs`에서 본다.

mod support;

use std::time::Duration;

use ferry::{
    core::{Outcome, Problem},
    secrets::SecretKey,
};
use serde_json::{Value, json};
use support::{Harness, fixture, notion, threads, tistory, tistory::FakeTistory};
use wiremock::ResponseTemplate;

/// fixture 글(`notion/page_post.json`)의 제목, 태그.
const TITLE: &str = "Rust 소유권 정리";

/// fixture 카테고리 목록(`tistory/category.json`)에서 '공부'의 ID.
const CATEGORY_STUDY: u64 = 1000001;

/// 준비, Threads 연결, 티스토리 연결을 마친 컴퓨터. 가짜 Notion은 이 글과 그 본문을 돌려주고 속성 쓰기를 받는다.
async fn ready(post: Value, body: Value) -> Harness {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    notion::page(&h.notion, notion::POST_ID, post.clone()).await;
    notion::children(&h.notion, notion::POST_ID, body).await;
    notion::update_page(&h.notion, notion::POST_ID, 200, post).await;
    h
}

/// 아직 아무 데도 나르지 않은 글과 문단 하나짜리 본문.
async fn ready_with_a_new_post() -> Harness {
    ready(
        fixture("notion/page_post.json"),
        fixture("notion/children_paragraph.json"),
    )
    .await
}

fn json_body(request: &wiremock::Request) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

/// 가짜 Threads가 받은 컨테이너 만들기 요청의 파라미터.
async fn threads_containers(h: &Harness) -> Vec<Vec<(String, String)>> {
    h.threads
        .requests()
        .await
        .into_iter()
        .filter(|r| {
            r.method.as_str() == "POST"
                && r.url.path() == format!("/v1.0/{}/threads", threads::USER_ID)
        })
        .map(|r| {
            let mut params: Vec<(String, String)> = r.url.query_pairs().into_owned().collect();
            params.extend(url::form_urlencoded::parse(&r.body).into_owned());
            params
        })
        .collect()
}

fn param<'a>(params: &'a [(String, String)], name: &str) -> &'a str {
    params
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("{name} 파라미터가 없다: {params:?}"))
}

#[tokio::test]
async fn carry_makes_a_public_tistory_post_records_its_address_then_carries_on_to_threads() {
    let h = ready_with_a_new_post().await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert!(!carried.login_window_opened);
    let tistory_url = h.tistory.created_post_url();
    assert_eq!(
        carried.tistory,
        Some(Outcome::Carried {
            url: Some(tistory_url.clone()),
            not_recorded: None,
        })
    );
    assert_eq!(
        carried.threads,
        Some(Outcome::Carried {
            url: Some(threads::PERMALINK.into()),
            not_recorded: None,
        })
    );

    // 티스토리: 공개 글 하나. 제목, 렌더링한 HTML, 카테고리, 태그. 글 주소와 대표 이미지는 기본값.
    let creations = h.tistory.post_creations().await;
    assert_eq!(creations.len(), 1, "{creations:?}");
    let created = json_body(&creations[0]);
    assert_eq!(created["title"], TITLE);
    assert_eq!(
        created["content"],
        r#"<p data-ke-size="size16">소유권은 값마다 주인이 하나라는 규칙이다.</p>"#
    );
    assert_eq!(created["visibility"], 20);
    assert_eq!(created["category"], CATEGORY_STUDY);
    assert_eq!(created["tag"], "Rust,소유권");
    assert_eq!(created["published"], 1);
    assert_eq!(created["type"], "post");
    assert_eq!(created["id"], "0");
    assert_eq!(created["slogan"], "");
    assert_eq!(created["attachments"], json!([]));
    assert!(created.get("thumbnail").is_none(), "{created}");
    assert_eq!(
        creations[0].headers.get("cookie").unwrap(),
        "TSSESSION=test-tistory-session"
    );

    // Notion: 티스토리 주소와 나른 날짜를 먼저, 그다음 Threads 주소만.
    let writes = h.notion_writes().await;
    assert_eq!(writes.len(), 2, "{writes:?}");
    assert_eq!(
        json_body(&writes[0]),
        json!({ "properties": {
            "Ts%7Bt": { "url": tistory_url },
            "Dt%3Ad": { "date": { "start": "2026-11-28" } },
        } })
    );
    assert_eq!(
        json_body(&writes[1]),
        json!({ "properties": { "Th%7Dr": { "url": threads::PERMALINK } } })
    );

    // Threads: 소개 문구에 티스토리 나른 글 링크를 붙인다.
    let containers = threads_containers(&h).await;
    assert_eq!(containers.len(), 1, "{containers:?}");
    assert_eq!(param(&containers[0], "link_attachment"), tistory_url);
}

/// fixture 글의 속성 하나를 바꾼 페이지 응답.
fn post_with(name: &str, value: Value) -> Value {
    let mut page = fixture("notion/page_post.json");
    page["properties"][name] = value;
    page
}

fn category(name: Option<&str>) -> Value {
    let select = name
        .map(|n| json!({"id": "5e100000-0000-4000-8000-000000000009", "name": n, "color": "gray"}));
    json!({"id": "Ca%3Bt", "type": "select", "select": select})
}

#[tokio::test]
async fn carry_posts_a_post_without_a_category_as_uncategorized_without_reading_the_categories() {
    let h = ready(
        post_with("카테고리", category(None)),
        fixture("notion/children_paragraph.json"),
    )
    .await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(
        matches!(carried.tistory, Some(Outcome::Carried { .. })),
        "{carried:?}"
    );
    let creations = h.tistory.post_creations().await;
    assert_eq!(creations.len(), 1, "{creations:?}");
    assert_eq!(json_body(&creations[0])["category"], 0);
    // 세션 확인으로 한 번만 읽는다.
    let category_reads: Vec<_> = h
        .tistory
        .requests()
        .await
        .into_iter()
        .filter(|r| r.url.path().ends_with("/manage/category.json"))
        .collect();
    assert_eq!(category_reads.len(), 1, "{category_reads:?}");
}

#[tokio::test]
async fn carry_finds_a_subcategory_by_its_name() {
    let h = ready(
        post_with("카테고리", category(Some("Rust"))),
        fixture("notion/children_paragraph.json"),
    )
    .await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    h.ferry().carry(notion::POST_LINK).await.unwrap();

    let creations = h.tistory.post_creations().await;
    assert_eq!(creations.len(), 1, "{creations:?}");
    assert_eq!(json_body(&creations[0])["category"], 1000002);
}

/// 도착지 어디에도 올리지 않았다: 티스토리 글 만들기, Threads 올리기, Notion 쓰기가 없다.
async fn assert_nothing_carried(h: &Harness) {
    assert!(h.tistory.post_creations().await.is_empty());
    assert!(threads_containers(h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_posts_nothing_when_the_category_is_not_on_tistory_and_says_which() {
    let h = ready(
        post_with("카테고리", category(Some("여행"))),
        fixture("notion/children_paragraph.json"),
    )
    .await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert_eq!(
        carried.problems,
        [Problem::TistoryCategoryMissing {
            category: "여행".into()
        }]
    );
    assert_eq!(carried.tistory, None);
    assert_eq!(carried.threads, None);
    assert!(!carried.login_window_opened);
    assert_nothing_carried(&h).await;
}

#[tokio::test]
async fn carry_lists_the_block_intro_and_category_problems_at_once_and_posts_nothing() {
    let mut post = post_with("카테고리", category(Some("여행")));
    post["properties"]["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
    let h = ready(post, fixture("notion/children_with_to_do.json")).await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert_eq!(
        carried.problems,
        [
            Problem::IntroEmpty,
            Problem::UnsupportedBlock {
                block_type: "to_do".into(),
                text: Some("할 일 하나".into()),
                after: None,
                inside: None,
            },
            Problem::TistoryCategoryMissing {
                category: "여행".into()
            },
        ]
    );
    assert_nothing_carried(&h).await;
    assert!(h.tistory.post_searches().await.is_empty());
}

/// 다시 로그인한 뒤의 가짜 티스토리 세션 쿠키 값.
const NEW_SESSION: &str = "test-tistory-session-2";

#[tokio::test]
async fn carry_with_an_expired_tistory_session_opens_the_ferry_window_posts_nothing_then_carries_after_login()
 {
    let h = ready_with_a_new_post().await;
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::redirect_to_login(tistory::BLOG))
        .await;
    threads::accepts_posts(&h.threads.server).await;
    let login = h.tistory.window.will_log_in_later();

    let carried = tokio::time::timeout(Duration::from_secs(1), h.ferry().carry(notion::POST_LINK))
        .await
        .expect("broco의 로그인을 기다리지 않고 돌아온다")
        .unwrap();

    assert_eq!(carried.problems, [Problem::TistoryLoggedOut]);
    assert!(carried.login_window_opened);
    assert_eq!(carried.tistory, None);
    assert_eq!(carried.threads, None);
    assert_eq!(h.tistory.window.opened(), 1);
    assert!(h.tistory.post_searches().await.is_empty());
    assert_nothing_carried(&h).await;

    // broco가 창에서 로그인하면 Ferry가 뒤에서 새 세션을 키체인에 넣는다. 다시 부탁하면 이어서 나른다.
    login.log_in(NEW_SESSION);
    let kept = wait_for(|| {
        h.secrets
            .value(SecretKey::TistorySession)
            .filter(|s| s == NEW_SESSION)
    })
    .await;
    assert!(kept.is_some(), "새 세션이 키체인에 들어가지 않았다");
    h.tistory.server.reset().await;
    h.tistory.accepts_posts().await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert!(!carried.login_window_opened);
    assert!(matches!(carried.tistory, Some(Outcome::Carried { .. })));
    assert!(matches!(carried.threads, Some(Outcome::Carried { .. })));
    let creations = h.tistory.post_creations().await;
    assert_eq!(creations.len(), 1, "{creations:?}");
    assert_eq!(
        creations[0].headers.get("cookie").unwrap(),
        "TSSESSION=test-tistory-session-2"
    );
    assert_eq!(h.tistory.window.opened(), 1);
}

/// 뒤에서 일어나는 일이 끝날 때까지 잠깐 기다린다.
async fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    for _ in 0..100 {
        if let Some(found) = probe() {
            return Some(found);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

fn failure_reason(outcome: Option<Outcome>) -> String {
    match outcome {
        Some(Outcome::Failed { reason }) => reason,
        other => panic!("실패가 아니다: {other:?}"),
    }
}

/// 티스토리가 실패해 Threads는 하지 않았고, 어디에도 기록하지 않았다.
async fn assert_threads_not_attempted(h: &Harness, threads: Option<Outcome>) {
    assert!(
        matches!(threads, Some(Outcome::NotAttempted { .. })),
        "{threads:?}"
    );
    assert!(threads_containers(h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_stops_before_posting_when_tistory_already_has_a_post_with_the_same_title() {
    let h = ready_with_a_new_post().await;
    h.tistory.accepts_posts().await;
    h.tistory
        .posts_titled(TITLE, 1, fixture("tistory/posts_titled.json"))
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    let reason = failure_reason(carried.tistory);
    assert!(reason.contains("같은 제목의 글이 이미 있다"), "{reason}");
    assert!(
        reason.contains("https://example-blog.tistory.com/12"),
        "{reason}"
    );
    assert!(h.tistory.post_creations().await.is_empty());
    assert_threads_not_attempted(&h, carried.threads).await;

    // 비공개 글까지 제목으로 찾는다.
    let searches = h.tistory.post_searches().await;
    assert_eq!(searches.len(), 1, "{searches:?}");
    let query: Vec<(String, String)> = searches[0].url.query_pairs().into_owned().collect();
    for (name, value) in [
        ("searchKeyword", TITLE),
        ("searchType", "title"),
        ("visibility", "all"),
        ("category", "-3"),
        ("page", "1"),
    ] {
        assert_eq!(param(&query, name), value, "{query:?}");
    }
}

#[tokio::test]
async fn carry_posts_when_tistory_only_has_posts_whose_titles_merely_contain_the_title() {
    let h = ready_with_a_new_post().await;
    h.tistory.accepts_posts().await;
    h.tistory
        .posts_titled(TITLE, 1, fixture("tistory/posts_similar_titles.json"))
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(matches!(carried.tistory, Some(Outcome::Carried { .. })));
    assert_eq!(h.tistory.post_creations().await.len(), 1);
    // 첫 쪽에 같은 제목이 없으면 다음 쪽도 본다(가짜 티스토리의 둘째 쪽은 비어 있다).
    assert_eq!(h.tistory.post_searches().await.len(), 2);
}

#[tokio::test]
async fn carry_does_not_send_again_when_tistory_times_out_and_says_the_post_may_be_up() {
    let mut h = ready_with_a_new_post().await;
    h.tistory.timeout = Duration::from_millis(300);
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::category_list())
        .await;
    h.tistory.posts_json(FakeTistory::no_posts()).await;
    h.tistory
        .post_json(h.tistory.created().set_delay(Duration::from_secs(3)))
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    let reason = failure_reason(carried.tistory);
    assert!(reason.contains("글이 생겼을 수 있다"), "{reason}");
    assert!(reason.contains("시간 초과"), "{reason}");
    assert_eq!(h.tistory.post_creations().await.len(), 1);
    assert_threads_not_attempted(&h, carried.threads).await;
}

#[tokio::test]
async fn carry_does_not_send_again_when_tistory_answers_strangely_and_says_the_post_may_be_up() {
    for (strange, why) in [
        (ResponseTemplate::new(500), "500"),
        (
            ResponseTemplate::new(200).set_body_json(json!({ "entryUrl": "" })),
            "주소 없음",
        ),
        (
            ResponseTemplate::new(200)
                .set_body_json(json!({ "entryUrl": "https://other-blog.tistory.com/3" })),
            "other-blog",
        ),
        (
            ResponseTemplate::new(200).set_body_raw("busy", "text/plain"),
            "읽지 못했다",
        ),
    ] {
        let h = ready_with_a_new_post().await;
        h.tistory
            .category_json(tistory::BLOG, FakeTistory::category_list())
            .await;
        h.tistory.posts_json(FakeTistory::no_posts()).await;
        h.tistory.post_json(strange).await;
        threads::accepts_posts(&h.threads.server).await;

        let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

        let reason = failure_reason(carried.tistory);
        assert!(reason.contains("글이 생겼을 수 있다"), "{reason}");
        assert!(reason.contains(why), "{reason}");
        assert_eq!(h.tistory.post_creations().await.len(), 1);
        assert_threads_not_attempted(&h, carried.threads).await;
    }
}

#[tokio::test]
async fn carry_returns_the_tistory_address_when_it_cannot_be_recorded_in_notion() {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    notion::page(&h.notion, notion::POST_ID, fixture("notion/page_post.json")).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    notion::update_page(
        &h.notion,
        notion::POST_ID,
        502,
        json!({"object": "error", "status": 502, "code": "bad_gateway", "message": "Bad gateway."}),
    )
    .await;
    h.tistory.accepts_posts().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    match carried.tistory {
        Some(Outcome::Carried {
            url: Some(url),
            not_recorded: Some(reason),
        }) => {
            assert_eq!(url, h.tistory.created_post_url());
            assert!(reason.contains("티스토리 칸"), "{reason}");
        }
        other => panic!("기록하지 못한 나르기가 아니다: {other:?}"),
    }
    // 티스토리 주소는 있으니 Threads로 이어 나른다.
    assert_eq!(threads_containers(&h).await.len(), 1);
}

#[tokio::test]
async fn carry_before_connecting_tistory_posts_nothing_and_guides_to_ferry_setup() {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 다른 검사 결과와 함께 돌려주도록 실패가 아니라 검사에서 걸린 것이다. 문구가 할 일을 안내한다.
    let message = match carried.problems.as_slice() {
        [Problem::TistoryNotConnected { message }] => message,
        other => panic!("티스토리 연결에서만 걸린 것이 아니다: {other:?}"),
    };
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(message.contains("티스토리"), "{message}");
    assert!(!carried.login_window_opened);
    assert!(h.tistory.requests().await.is_empty());
    assert_eq!(h.tistory.window.opened(), 0);
    assert_nothing_carried(&h).await;
}

#[tokio::test]
async fn carry_opens_the_ferry_window_for_an_expired_session_even_when_other_checks_fail() {
    let mut post = fixture("notion/page_post.json");
    post["properties"]["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
    let h = ready(post, fixture("notion/children_with_to_do.json")).await;
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::redirect_to_login(tistory::BLOG))
        .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 걸린 것을 모두 알리고, 다시 부탁하기 전에 로그인할 수 있게 창도 띄운다.
    assert_eq!(
        carried.problems,
        [
            Problem::IntroEmpty,
            Problem::UnsupportedBlock {
                block_type: "to_do".into(),
                text: Some("할 일 하나".into()),
                after: None,
                inside: None,
            },
            Problem::TistoryLoggedOut,
        ]
    );
    assert!(carried.login_window_opened);
    assert_eq!(h.tistory.window.opened(), 1);
    assert_nothing_carried(&h).await;
}

#[tokio::test]
async fn carry_checks_the_threads_connection_and_the_category_even_when_the_posts_db_differs() {
    let mut post = post_with("카테고리", category(Some("여행")));
    post["properties"]
        .as_object_mut()
        .unwrap()
        .remove("나른 날짜");
    // Threads는 연결하지 않은 컴퓨터다.
    let h = Harness::prepared().await;
    h.mark_tistory_connected();
    notion::page(&h.notion, notion::POST_ID, post).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    h.tistory.accepts_posts().await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 글 DB에서 걸렸어도 아직 나르지 않은 도착지의 검사를 건너뛰지 않는다.
    assert_eq!(carried.problems.len(), 3, "{:?}", carried.problems);
    assert_eq!(
        carried.problems[0],
        Problem::PostsDbMismatch {
            mismatch: ferry::core::SpecMismatch::Missing {
                property: "나른 날짜".into(),
                expected_type: "date".into(),
            }
        }
    );
    assert!(
        matches!(&carried.problems[1], Problem::ThreadsNotConnected { message } if message.contains("Threads를 연결")),
        "{:?}",
        carried.problems
    );
    assert_eq!(
        carried.problems[2],
        Problem::TistoryCategoryMissing {
            category: "여행".into()
        }
    );
    assert_nothing_carried(&h).await;
    assert!(h.tistory.post_searches().await.is_empty());
}
