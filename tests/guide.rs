//! `guide()`: 지금 상태에서 다음에 할 일 하나와 그 방법을 돌려준다. 비밀값이 필요한 단계면 `ferry setup`으로 이끈다.

mod support;

use ferry::core::Step;
use support::{Harness, fixture, notion, threads, tistory, tistory::FakeTistory};

#[tokio::test]
async fn on_a_new_computer_the_next_step_is_connecting_notion_in_the_terminal() {
    let h = Harness::new().await;

    let guide = h.ferry().guide().await.unwrap();

    let next = guide.next.expect("다음 할 일");
    assert_eq!(next.step, Step::ConnectNotion);
    assert!(next.in_terminal);
    // 처음이면 연동과 Ferry 페이지부터 만든다. 비밀값은 `ferry setup`에서 넣는다.
    assert!(next.how.contains("내부 연동"), "{}", next.how);
    assert!(next.how.contains("Ferry 페이지"), "{}", next.how);
    assert!(next.how.contains("`ferry setup`"), "{}", next.how);
    assert_eq!(guide.later, ["Threads 연결", "티스토리 연결"]);
    assert!(guide.unchecked.is_empty());
}

#[tokio::test]
async fn after_notion_the_next_step_is_preparing_which_can_be_asked_in_chat() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;

    let guide = h.ferry().guide().await.unwrap();

    let next = guide.next.expect("다음 할 일");
    assert_eq!(next.step, Step::Prepare);
    assert!(!next.in_terminal);
    assert!(next.how.contains("Ferry 준비해 줘"), "{}", next.how);
}

#[tokio::test]
async fn when_everything_is_set_there_is_nothing_left_but_to_carry() {
    let h = Harness::prepared().await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::category_list())
        .await;

    let guide = h.ferry().guide().await.unwrap();

    assert!(guide.next.is_none(), "{:?}", guide.next);
    assert!(guide.later.is_empty());
    assert!(guide.summary.contains("날라 줘"), "{}", guide.summary);
}

#[tokio::test]
async fn when_something_cannot_be_checked_the_guide_does_not_say_everything_is_set() {
    let h = Harness::prepared().await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, wiremock::ResponseTemplate::new(403))
        .await;

    let guide = h.ferry().guide().await.unwrap();

    assert!(guide.next.is_none(), "{:?}", guide.next);
    assert_eq!(guide.unchecked.len(), 1, "{:?}", guide.unchecked);
    assert!(
        guide.unchecked[0].contains("티스토리"),
        "{:?}",
        guide.unchecked
    );
    assert!(!guide.summary.contains("날라 줘"), "{}", guide.summary);
}
