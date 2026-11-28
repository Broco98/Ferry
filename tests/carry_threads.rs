//! `carry(글 링크)`의 Threads 나르기: 티스토리 칸이 이미 채워진 글의 소개 문구를 본문으로,
//! 그 티스토리 주소를 링크로 Threads에 올리고, Threads 주소와 나른 날짜를 Notion에 적는다.
//! 티스토리 칸이 빈 글은 `carry_tistory.rs`에서 본다.

mod support;

use std::collections::HashMap;

use chrono::TimeDelta;
use ferry::core::{Error, Outcome, Problem, SpecMismatch};
use serde_json::{Map, Value, json};
use support::{Harness, fixture, notion, threads};

/// 손으로 올려 두고 Notion 티스토리 칸에 넣었다고 치는 티스토리 글 주소.
const TISTORY_URL: &str = "https://example-blog.tistory.com/12";

/// fixture 글의 소개 문구(`notion/page_post.json`).
const INTRO: &str = "소유권을 처음 공부하며 헷갈렸던 세 가지를 정리했다.";

/// fixture 글의 속성 맵을 고친 페이지 응답.
fn post_with(change: impl FnOnce(&mut Map<String, Value>)) -> Value {
    let mut page = fixture("notion/page_post.json");
    change(page["properties"].as_object_mut().unwrap());
    page
}

/// 티스토리 칸만 채워진 글.
fn post_carried_to_tistory() -> Value {
    post_with(|p| {
        p["티스토리"] = json!({"id": "Ts%7Bt", "type": "url", "url": TISTORY_URL});
        p["나른 날짜"] = json!({"id": "Dt%3Ad", "type": "date", "date": {"start": "2026-11-20", "end": null, "time_zone": null}});
    })
}

/// 준비와 Threads 연결을 마친 컴퓨터. 가짜 Notion은 이 글을 돌려준다.
async fn ready(post: Value) -> Harness {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    notion::page(&h.notion, notion::POST_ID, post).await;
    h
}

/// [`ready`]에 더해 가짜 Notion이 속성 쓰기를 받는다.
async fn ready_with(post: Value) -> Harness {
    let h = ready(post.clone()).await;
    notion::update_page(&h.notion, notion::POST_ID, 200, post).await;
    h
}

/// 가짜 Threads가 이 메서드와 경로로 받은 요청.
async fn threads_requests_to(h: &Harness, method: &str, path: &str) -> Vec<wiremock::Request> {
    h.threads
        .requests()
        .await
        .into_iter()
        .filter(|r| r.method.as_str() == method && r.url.path() == path)
        .collect()
}

fn container_path() -> String {
    format!("/v1.0/{}/threads", threads::USER_ID)
}

fn publish_path() -> String {
    format!("/v1.0/{}/threads_publish", threads::USER_ID)
}

/// 요청의 파라미터(query와 form 본문을 합친 것).
fn params(request: &wiremock::Request) -> HashMap<String, String> {
    let mut params: HashMap<String, String> = request.url.query_pairs().into_owned().collect();
    params.extend(url::form_urlencoded::parse(&request.body).into_owned());
    params
}

fn json_body(request: &wiremock::Request) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

#[tokio::test]
async fn carry_posts_the_intro_with_the_tistory_link_to_threads_and_records_the_threads_address() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert_eq!(
        carried.tistory,
        Some(Outcome::Skipped {
            url: TISTORY_URL.into()
        })
    );
    assert_eq!(
        carried.threads,
        Some(Outcome::Carried {
            url: Some(threads::PERMALINK.into()),
            not_recorded: None,
        })
    );
    // 티스토리는 건너뛰므로 티스토리 연결이 없어도 되고, 티스토리에 아무것도 묻지 않는다.
    assert!(h.tistory.requests().await.is_empty());
    assert_eq!(h.tistory.window.opened(), 0);

    let containers = threads_requests_to(&h, "POST", &container_path()).await;
    assert_eq!(containers.len(), 1, "{containers:?}");
    let container = params(&containers[0]);
    assert_eq!(container["media_type"], "TEXT");
    assert_eq!(container["text"], INTRO);
    assert_eq!(container["link_attachment"], TISTORY_URL);
    assert_eq!(container["access_token"], threads::LONG_LIVED_TOKEN);

    let publishes = threads_requests_to(&h, "POST", &publish_path()).await;
    assert_eq!(publishes.len(), 1, "{publishes:?}");
    let publish = params(&publishes[0]);
    assert_eq!(publish["creation_id"], threads::CONTAINER_ID);
    assert_eq!(publish["access_token"], threads::LONG_LIVED_TOKEN);

    // 나른 날짜는 이미 있으니 Threads 주소만 적는다.
    let writes = h.notion_writes().await;
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert_eq!(writes[0].method.as_str(), "PATCH");
    assert_eq!(
        writes[0].url.path(),
        format!("/v1/pages/{}", notion::POST_ID)
    );
    assert_eq!(
        json_body(&writes[0]),
        json!({ "properties": { "Th%7Dr": { "url": threads::PERMALINK } } })
    );
}

/// 두 도착지에 모두 나른 글.
fn post_carried_everywhere() -> Value {
    let mut post = post_carried_to_tistory();
    post["properties"]["Threads"] =
        json!({"id": "Th%7Dr", "type": "url", "url": threads::PERMALINK});
    post
}

#[tokio::test]
async fn carry_skips_both_destinations_of_a_post_already_carried_everywhere_without_any_request() {
    let h = ready_with(post_carried_everywhere()).await;
    threads::accepts_posts(&h.threads.server).await;
    let before = h.threads.requests().await.len();

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert_eq!(
        carried.tistory,
        Some(Outcome::Skipped {
            url: TISTORY_URL.into()
        })
    );
    assert_eq!(
        carried.threads,
        Some(Outcome::Skipped {
            url: threads::PERMALINK.into()
        })
    );
    assert_eq!(h.threads.requests().await.len(), before);
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_skips_threads_without_checking_the_intro_or_the_token_once_it_has_been_carried() {
    let mut post = post_carried_everywhere();
    post["properties"]["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
    // Threads를 연결하지 않은 컴퓨터여도 된다.
    let h = Harness::prepared().await;
    notion::page(&h.notion, notion::POST_ID, post).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(carried.problems.is_empty(), "{:?}", carried.problems);
    assert!(matches!(carried.threads, Some(Outcome::Skipped { .. })));
    assert!(h.threads.requests().await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_of_a_post_already_carried_to_threads_still_renews_the_token_and_is_not_stopped_when_renewal_fails()
 {
    for (status, body, renewed) in threads::renewal_cases() {
        let h = ready_with(post_carried_everywhere()).await;
        threads::refresh_token(&h.threads.server, status, body).await;
        h.clock.advance(TimeDelta::hours(25));

        let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

        // Threads 검사는 하지 않지만 도구가 돌 때 갱신 규칙은 돈다. 갱신에 실패해도 나르기를 막지 않는다.
        assert!(carried.problems.is_empty(), "{:?}", carried.problems);
        assert!(matches!(carried.threads, Some(Outcome::Skipped { .. })));
        assert_eq!(threads::refreshes(&h).await.len(), 1);
        let expected = if renewed {
            threads::REFRESHED_TOKEN
        } else {
            threads::LONG_LIVED_TOKEN
        };
        assert_eq!(threads::kept_access_token(&h), expected);
        assert!(threads_posts(&h).await.is_empty());
    }
}

/// 가짜 Threads가 받은 올리기 요청(컨테이너 만들기, `threads_publish`).
async fn threads_posts(h: &Harness) -> Vec<wiremock::Request> {
    let mut posts = threads_requests_to(h, "POST", &container_path()).await;
    posts.extend(threads_requests_to(h, "POST", &publish_path()).await);
    posts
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

#[tokio::test]
async fn carry_posts_nothing_when_the_intro_is_empty_or_over_500_and_says_so() {
    for (text, problem) in [
        ("  ".to_owned(), Problem::IntroEmpty),
        (
            "가".repeat(501),
            Problem::IntroTooLong {
                length: 501,
                limit: 500,
            },
        ),
    ] {
        let mut post = post_carried_to_tistory();
        post["properties"]["소개 문구"] = intro(&text);
        let h = ready_with(post).await;
        threads::accepts_posts(&h.threads.server).await;

        let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

        assert_eq!(carried.problems, [problem]);
        assert_eq!(carried.tistory, None);
        assert_eq!(carried.threads, None);
        assert!(threads_posts(&h).await.is_empty());
        assert!(h.notion_writes().await.is_empty());
    }
}

#[tokio::test]
async fn carry_of_a_page_outside_the_posts_db_posts_nothing_and_says_it_is_not_in_the_posts_db() {
    let mut page = fixture("notion/page_ferry.json");
    page["id"] = json!(notion::POST_ID);
    page["parent"] = json!({"type": "page_id", "page_id": notion::FERRY_PAGE_ID});
    let h = ready_with(page).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 나르기 기록을 읽을 수 없으니 두 도착지 모두 나르지 않은 것으로 보고 검사를 모두 한다.
    // 그래서 티스토리를 연결하지 않은 것도 함께 알린다.
    assert_eq!(carried.problems.len(), 2, "{:?}", carried.problems);
    assert_eq!(carried.problems[0], Problem::NotInPostsDb);
    assert!(
        matches!(&carried.problems[1], Problem::TistoryNotConnected { message } if message.contains("`ferry setup`")),
        "{:?}",
        carried.problems
    );
    assert_eq!(carried.threads, None);
    assert!(threads_posts(&h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_lists_every_problem_at_once_when_the_posts_db_differs_and_the_intro_is_empty() {
    let mut post = post_carried_to_tistory();
    let properties = post["properties"].as_object_mut().unwrap();
    properties.remove("나른 날짜");
    properties["Threads"] = json!({"id": "Th%7Dr", "type": "rich_text", "rich_text": []});
    properties["소개 문구"] = json!({"id": "In%3Ft", "type": "rich_text", "rich_text": []});
    let h = ready_with(post).await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert_eq!(
        carried.problems,
        [
            Problem::PostsDbMismatch {
                mismatch: SpecMismatch::WrongType {
                    property: "Threads".into(),
                    name: "Threads".into(),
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
            Problem::IntroEmpty,
        ]
    );
    assert_eq!(carried.threads, None);
    assert!(threads_posts(&h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_renews_the_threads_token_after_24_hours_and_posts_with_the_renewed_token() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::accepts_posts(&h.threads.server).await;
    threads::refresh_token(
        &h.threads.server,
        200,
        fixture("threads/refreshed_token.json"),
    )
    .await;
    h.clock.advance(TimeDelta::hours(25));

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(matches!(carried.threads, Some(Outcome::Carried { .. })));
    let refreshes = threads_requests_to(&h, "GET", "/refresh_access_token").await;
    assert_eq!(refreshes.len(), 1, "{refreshes:?}");
    let posts = threads_posts(&h).await;
    assert_eq!(posts.len(), 2, "{posts:?}");
    for post in posts {
        assert_eq!(params(&post)["access_token"], threads::REFRESHED_TOKEN);
    }
}

fn failure_reason(outcome: Option<Outcome>) -> String {
    match outcome {
        Some(Outcome::Failed { reason }) => reason,
        other => panic!("실패가 아니다: {other:?}"),
    }
}

#[tokio::test]
async fn carry_says_why_threads_failed_records_nothing_and_tries_again_when_asked_again() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::create_container(
        &h.threads.server,
        400,
        fixture("threads/error_invalid_parameter.json"),
    )
    .await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(matches!(carried.tistory, Some(Outcome::Skipped { .. })));
    let reason = failure_reason(carried.threads);
    assert!(reason.contains("Invalid parameter"), "{reason}");
    assert!(
        threads_requests_to(&h, "POST", &publish_path())
            .await
            .is_empty()
    );
    assert!(h.notion_writes().await.is_empty());

    // Threads가 다시 받아 주면, 다시 부탁할 때 다시 올린다.
    h.threads.server.reset().await;
    threads::accepts_posts(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert_eq!(
        carried.threads,
        Some(Outcome::Carried {
            url: Some(threads::PERMALINK.into()),
            not_recorded: None,
        })
    );
    assert_eq!(
        threads_requests_to(&h, "POST", &container_path())
            .await
            .len(),
        1
    );
    assert_eq!(h.notion_writes().await.len(), 1);
}

#[tokio::test]
async fn carry_asks_to_connect_threads_again_when_threads_rejects_the_token_while_posting() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::create_container(
        &h.threads.server,
        400,
        fixture("threads/error_token_invalid.json"),
    )
    .await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 이유에는 토큰을 받지 않았을 때의 할 일 안내가 그대로 들어간다.
    let reason = failure_reason(carried.threads);
    assert!(
        reason.contains(&Error::ThreadsTokenRejected.to_string()),
        "{reason}"
    );
    assert!(!reason.contains(threads::LONG_LIVED_TOKEN), "{reason}");
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_says_the_post_may_be_up_when_threads_answers_the_publish_request_strangely() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::create_container(&h.threads.server, 200, fixture("threads/container.json")).await;
    threads::publish(&h.threads.server, 200, json!("<html>busy</html>")).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    let reason = failure_reason(carried.threads);
    assert!(reason.contains("올라갔을 수 있다"), "{reason}");
    assert_eq!(
        threads_requests_to(&h, "POST", &publish_path()).await.len(),
        1
    );
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_that_posted_but_could_not_get_the_threads_address_says_it_was_carried_and_what_to_do()
 {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::create_container(&h.threads.server, 200, fixture("threads/container.json")).await;
    threads::publish(&h.threads.server, 200, fixture("threads/published.json")).await;
    threads::media(
        &h.threads.server,
        threads::MEDIA_ID,
        500,
        fixture("threads/error_unavailable.json"),
    )
    .await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    match carried.threads {
        Some(Outcome::Carried {
            url: None,
            not_recorded: Some(reason),
        }) => {
            assert!(reason.contains(threads::MEDIA_ID), "{reason}");
            assert!(reason.contains("Threads 칸"), "{reason}");
        }
        other => panic!("주소 없이 나른 것이 아니다: {other:?}"),
    }
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_returns_the_threads_address_when_it_cannot_be_recorded_in_notion() {
    let h = ready(post_carried_to_tistory()).await;
    threads::accepts_posts(&h.threads.server).await;
    notion::update_page(
        &h.notion,
        notion::POST_ID,
        502,
        json!({"object": "error", "status": 502, "code": "bad_gateway", "message": "Bad gateway."}),
    )
    .await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    match carried.threads {
        Some(Outcome::Carried {
            url: Some(url),
            not_recorded: Some(reason),
        }) => {
            assert_eq!(url, threads::PERMALINK);
            assert!(reason.contains("Threads 칸"), "{reason}");
        }
        other => panic!("기록하지 못한 나르기가 아니다: {other:?}"),
    }
    assert_eq!(h.notion_writes().await.len(), 1);
}

/// 걸린 것이 Threads 연결 하나뿐이면 그 문구.
fn threads_connection_problem(problems: &[Problem]) -> &str {
    match problems {
        [Problem::ThreadsNotConnected { message }] => message,
        other => panic!("Threads 연결에서만 걸린 것이 아니다: {other:?}"),
    }
}

#[tokio::test]
async fn carry_with_an_expired_threads_token_posts_nothing_and_asks_to_connect_threads_again() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::accepts_posts(&h.threads.server).await;
    h.clock.advance(TimeDelta::days(61));

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 다른 검사 결과와 함께 돌려주도록 실패가 아니라 검사에서 걸린 것이다. 문구가 할 일을 안내한다.
    let message = threads_connection_problem(&carried.problems);
    assert!(message.contains("만료"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    assert_eq!(carried.tistory, None);
    assert_eq!(carried.threads, None);
    assert!(threads_posts(&h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_asks_to_connect_threads_again_when_threads_rejects_the_token_at_the_check() {
    let h = ready_with(post_carried_to_tistory()).await;
    threads::accepts_posts(&h.threads.server).await;
    threads::rejects_the_token(&h.threads.server).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    // 만료 시각 전이어도 Threads가 받지 않으면 다시 연결해야 한다. 올리기 요청은 보내지 않는다.
    assert_eq!(
        threads_connection_problem(&carried.problems),
        Error::ThreadsTokenRejected.to_string()
    );
    assert!(threads_posts(&h).await.is_empty());
    assert!(h.notion_writes().await.is_empty());
    // 확인은 해 없는 읽기 요청 하나다.
    let checks = threads::token_checks(&h).await;
    assert_eq!(checks.len(), 1, "{checks:?}");
    let check = params(&checks[0]);
    assert_eq!(check["fields"], "id");
    assert_eq!(check["access_token"], threads::LONG_LIVED_TOKEN);
}

#[tokio::test]
async fn carry_before_connecting_threads_posts_nothing_and_asks_to_connect_threads() {
    let h = Harness::prepared().await;
    notion::page(&h.notion, notion::POST_ID, post_carried_to_tistory()).await;

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    let message = threads_connection_problem(&carried.problems);
    assert!(message.contains("Threads를 연결"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(h.threads.requests().await.is_empty());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn carry_before_connecting_notion_or_preparing_says_what_to_do() {
    let h = Harness::new().await;
    let err = h.ferry().carry(notion::POST_LINK).await.unwrap_err();
    assert!(matches!(err, Error::NotionNotConnected), "{err:?}");

    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    let err = h.ferry().carry(notion::POST_LINK).await.unwrap_err();
    assert!(matches!(err, Error::NotPrepared), "{err:?}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn carry_records_todays_date_with_the_threads_address_when_the_carried_date_is_empty() {
    let h = ready_with(post_with(|p| {
        p["티스토리"] = json!({"id": "Ts%7Bt", "type": "url", "url": TISTORY_URL});
    }))
    .await;
    threads::accepts_posts(&h.threads.server).await;
    // broco가 있는 곳(UTC+9)은 이미 29일이지만 UTC로는 아직 28일이다.
    h.clock.set("2026-11-29T00:30:00+09:00");

    let carried = h.ferry().carry(notion::POST_LINK).await.unwrap();

    assert!(matches!(
        carried.threads,
        Some(Outcome::Carried {
            not_recorded: None,
            ..
        })
    ));
    let writes = h.notion_writes().await;
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert_eq!(
        json_body(&writes[0]),
        json!({ "properties": {
            "Th%7Dr": { "url": threads::PERMALINK },
            "Dt%3Ad": { "date": { "start": "2026-11-29" } },
        } })
    );
}
