//! 준비가 안 됐거나 연결이 끊긴 상태에서 `prepare`, `carry`, `preview`를 부르면, 실패 문구가 할 일과
//! `ferry setup` 실행을 안내한다. 안내는 도구마다 붙이지 않고 실패(`Error`)가 문구로 바뀌는 곳에서 붙는다.

mod support;

use chrono::TimeDelta;
use ferry::core::Problem;
use support::{Harness, fixture, notion, threads};

/// 할 일(단계 이름이 든 안내)과 `ferry setup`이 들어 있고, 옛 `ferry connect …` 안내는 없다.
fn assert_guides_to_setup(message: &str, todo: &str) {
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(message.contains(todo), "{message}");
    assert!(!message.contains("ferry connect"), "{message}");
}

/// 세 도구를 모두 불러 실패 문구를 모은다.
async fn every_tool_fails(h: &Harness) -> [String; 3] {
    let ferry = h.ferry();
    [
        ferry.prepare().await.unwrap_err().to_string(),
        ferry
            .carry(notion::POST_LINK)
            .await
            .unwrap_err()
            .to_string(),
        ferry
            .preview(notion::POST_LINK)
            .await
            .unwrap_err()
            .to_string(),
    ]
}

#[tokio::test]
async fn tools_on_a_computer_without_notion_guide_to_connecting_notion_with_ferry_setup() {
    let h = Harness::new().await;

    for message in every_tool_fails(&h).await {
        assert_guides_to_setup(&message, "Notion을 연결");
    }
}

#[tokio::test]
async fn tools_with_a_notion_token_notion_no_longer_takes_guide_to_ferry_setup() {
    let h = Harness::prepared().await;
    notion::fail_everything(&h.notion, 401, fixture("notion/error_401.json")).await;

    for message in every_tool_fails(&h).await {
        assert_guides_to_setup(&message, "Notion을 연결");
    }
}

#[tokio::test]
async fn tools_without_a_ferry_page_guide_to_ferry_setup() {
    let h = Harness::with_notion_connected().await;

    for message in every_tool_fails(&h).await {
        assert_guides_to_setup(&message, "Notion을 연결");
    }
}

#[tokio::test]
async fn carry_and_preview_before_preparing_guide_to_preparing_in_chat_or_with_ferry_setup() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    let ferry = h.ferry();

    let carry = ferry.carry(notion::POST_LINK).await.unwrap_err();
    let preview = ferry.preview(notion::POST_LINK).await.unwrap_err();

    assert_guides_to_setup(&carry.to_string(), "Ferry 준비해 줘");
    assert_guides_to_setup(&preview.to_string(), "Ferry 준비해 줘");
}

/// 나르기 전 검사에서 걸린 것 가운데 이 연결의 문구.
fn connection_message(problems: &[Problem], threads: bool) -> &str {
    problems
        .iter()
        .find_map(|p| match p {
            Problem::ThreadsNotConnected { message } if threads => Some(message.as_str()),
            Problem::TistoryNotConnected { message } if !threads => Some(message.as_str()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("연결에서 걸린 것이 없다: {problems:?}"))
}

#[tokio::test]
async fn carry_without_threads_or_tistory_or_with_an_expired_token_guides_to_ferry_setup() {
    let h = Harness::prepared().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;
    // 연결이 안 된 것은 다른 검사 결과와 함께 돌려주도록 검사에서 걸린 것으로 온다.
    let not_connected = h.ferry().carry(notion::POST_LINK).await.unwrap();
    assert_guides_to_setup(
        connection_message(&not_connected.problems, true),
        "Threads를 연결",
    );
    assert_guides_to_setup(
        connection_message(&not_connected.problems, false),
        "티스토리",
    );

    threads::connect(&h).await;
    h.clock.advance(TimeDelta::days(61));
    let expired = h.ferry().carry(notion::POST_LINK).await.unwrap();
    assert_guides_to_setup(
        connection_message(&expired.problems, true),
        "Threads를 연결",
    );

    // 어디에도 올리지 않았다.
    assert!(h.notion_writes().await.is_empty());
}
