//! `carry(글 링크)`의 Threads 나르기: 티스토리 칸이 이미 채워진 글의 소개 문구를 본문으로,
//! 그 티스토리 주소를 링크로 Threads에 올리고, Threads 주소와 나른 날짜를 Notion에 적는다.
//! 티스토리 나르기는 아직 없다(#8).

mod support;

use std::collections::HashMap;

use ferry::core::Outcome;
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
        p["나른 날짜"] =
            json!({"id": "Dt%3Ad", "type": "date", "date": {"start": "2026-11-20", "end": null, "time_zone": null}});
    })
}

/// 준비와 Threads 연결을 마친 컴퓨터. 가짜 Notion은 이 글을 돌려주고, 속성 쓰기를 받는다.
async fn ready_with(post: Value) -> Harness {
    let h = Harness::prepared().await;
    threads::connect(&h).await;
    notion::page(&h.notion, notion::POST_ID, post.clone()).await;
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
