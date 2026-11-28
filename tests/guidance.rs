//! 준비가 안 됐거나 연결이 끊긴 상태에서 도구를 부르면, 실패 문구가 할 일과 `ferry setup` 실행을 안내한다.
//! 안내는 도구마다 붙이지 않고 실패(`Error`)가 문구로 바뀌는 곳에서 붙는다. 그래서 Threads 토큰을 쓰는 도구
//! (`carry`)도 [`Ferry::threads_token`]의 실패로 같은 안내를 받는다.

mod support;

use chrono::TimeDelta;
use support::{Harness, fixture, notion, threads};

/// 할 일(단계 이름이 든 안내)과 `ferry setup`이 들어 있고, 옛 `ferry connect …` 안내는 없다.
fn assert_guides_to_setup(message: &str, todo: &str) {
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(message.contains(todo), "{message}");
    assert!(!message.contains("ferry connect"), "{message}");
}

#[tokio::test]
async fn tools_on_a_computer_without_notion_guide_to_connecting_notion_with_ferry_setup() {
    let h = Harness::new().await;
    let ferry = h.ferry();

    let preview = ferry.preview(notion::POST_LINK).await.unwrap_err();
    let prepare = ferry.prepare().await.unwrap_err();

    assert_guides_to_setup(&preview.to_string(), "Notion을 연결");
    assert_guides_to_setup(&prepare.to_string(), "Notion을 연결");
}

#[tokio::test]
async fn tools_with_a_notion_token_notion_no_longer_takes_guide_to_ferry_setup() {
    let h = Harness::prepared().await;
    notion::fail_everything(&h.notion, 401, fixture("notion/error_401.json")).await;
    let ferry = h.ferry();

    let preview = ferry.preview(notion::POST_LINK).await.unwrap_err();
    let prepare = ferry.prepare().await.unwrap_err();

    assert_guides_to_setup(&preview.to_string(), "Notion을 연결");
    assert_guides_to_setup(&prepare.to_string(), "Notion을 연결");
}

#[tokio::test]
async fn tools_without_a_ferry_page_guide_to_ferry_setup() {
    let h = Harness::with_notion_connected().await;
    let ferry = h.ferry();

    let preview = ferry.preview(notion::POST_LINK).await.unwrap_err();
    let prepare = ferry.prepare().await.unwrap_err();

    assert_guides_to_setup(&preview.to_string(), "Notion을 연결");
    assert_guides_to_setup(&prepare.to_string(), "Notion을 연결");
}

#[tokio::test]
async fn preview_before_preparing_guides_to_preparing_in_chat_or_with_ferry_setup() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    assert_guides_to_setup(&err.to_string(), "Ferry 준비해 줘");
}

#[tokio::test]
async fn threads_without_a_connection_or_with_an_expired_token_guides_to_ferry_setup() {
    let h = Harness::new().await;
    let not_connected = h.ferry().threads_token().await.unwrap_err();
    assert_guides_to_setup(&not_connected.to_string(), "Threads를 연결");

    threads::connect(&h).await;
    h.clock.advance(TimeDelta::days(61));
    let expired = h.ferry().threads_token().await.unwrap_err();
    assert_guides_to_setup(&expired.to_string(), "Threads를 연결");
}
