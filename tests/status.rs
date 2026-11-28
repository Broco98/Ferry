//! `status()`: Notion·티스토리·Threads 연결 상태, Threads 토큰 만료일, 준비 상태와,
//! 끊긴 것이 있으면 터미널에서 할 일을 돌려준다. 키체인은 메모리, 바깥은 가짜 HTTP 서버, 시계는 고정이다.

mod support;

use chrono::TimeDelta;
use ferry::{
    clock::Clock,
    core::{NotionStatus, PreparedStatus, SpecMismatch, Step, ThreadsStatus, TistoryStatus},
};
use support::{Harness, fixture, notion, threads, tistory, tistory::FakeTistory};

/// Notion을 연결하고 준비를 마친 컴퓨터: Ferry 페이지와 규격대로인 글 DB가 Notion에 있다.
async fn prepared() -> Harness {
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
    h
}

/// 준비와 연결을 모두 마친 컴퓨터.
async fn all_set() -> Harness {
    let h = prepared().await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::category_list())
        .await;
    h
}

#[tokio::test]
async fn nothing_is_connected_on_a_new_computer_and_only_the_connections_are_left() {
    let h = Harness::new().await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(status.notion, NotionStatus::NotConnected);
    // 준비 상태는 Notion을 연결해야 볼 수 있다.
    assert_eq!(status.prepared, PreparedStatus::NotionFirst);
    assert_eq!(status.threads, ThreadsStatus::NotConnected);
    assert_eq!(status.tistory, TistoryStatus::NotConnected);
    let steps: Vec<_> = status.todo.iter().map(|t| t.step).collect();
    assert_eq!(
        steps,
        [
            Step::ConnectNotion,
            Step::ConnectThreads,
            Step::ConnectTistory
        ]
    );
    assert!(
        status
            .todo
            .iter()
            .all(|t| t.in_terminal && t.how.contains("`ferry setup`")),
        "{:?}",
        status.todo
    );
    // 키체인에 아무것도 없으니 어디에도 묻지 않는다.
    assert!(h.notion_requests().await.is_empty());
    assert!(h.threads.requests().await.is_empty());
    assert!(h.tistory.requests().await.is_empty());
}

#[tokio::test]
async fn everything_is_connected_and_prepared_with_the_threads_token_expiry() {
    let h = all_set().await;
    let connected_at = h.clock.now();

    let status = h.ferry().status().await.unwrap();

    assert_eq!(
        status.notion,
        NotionStatus::Connected {
            ferry_page: "Ferry".into()
        }
    );
    assert_eq!(status.prepared, PreparedStatus::Ready);
    assert_eq!(
        status.threads,
        ThreadsStatus::Connected {
            expires_at: connected_at + TimeDelta::seconds(threads::EXPIRES_IN)
        }
    );
    assert_eq!(
        status.tistory,
        TistoryStatus::Connected {
            blog_name: tistory::BLOG.into()
        }
    );
    assert!(status.todo.is_empty(), "{:?}", status.todo);
    // 상태를 보기만 한다. Notion에 아무것도 쓰지 않는다.
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn an_expired_threads_token_and_a_broken_tistory_login_are_left_for_the_terminal() {
    let h = prepared().await;
    threads::connect(&h).await;
    let expired_at = h.clock.now() + TimeDelta::seconds(threads::EXPIRES_IN);
    h.clock.advance(TimeDelta::days(61));
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::redirect_to_login(tistory::BLOG))
        .await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(status.threads, ThreadsStatus::Expired { expired_at });
    assert_eq!(
        status.tistory,
        TistoryStatus::Disconnected {
            blog_name: tistory::BLOG.into()
        }
    );
    let steps: Vec<_> = status.todo.iter().map(|t| t.step).collect();
    assert_eq!(steps, [Step::ConnectThreads, Step::ConnectTistory]);
    let threads_todo = &status.todo[0];
    assert!(threads_todo.why.contains("만료"), "{threads_todo:?}");
    assert!(threads_todo.why.contains("2027-01-27"), "{threads_todo:?}");
    let tistory_todo = &status.todo[1];
    assert!(tistory_todo.why.contains("끊겼다"), "{tistory_todo:?}");
    assert!(
        status
            .todo
            .iter()
            .all(|t| t.in_terminal && t.how.contains("`ferry setup`")),
        "{:?}",
        status.todo
    );
    // 만료된 토큰은 갱신하지 않는다. 티스토리 로그인 창도 띄우지 않는다.
    assert!(
        h.threads
            .requests()
            .await
            .iter()
            .all(|r| r.url.path() != "/refresh_access_token")
    );
    assert_eq!(h.tistory.window.opened(), 0);
}

#[tokio::test]
async fn a_computer_without_the_posts_db_is_left_to_prepare_which_can_be_done_in_chat() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(
        status.notion,
        NotionStatus::Connected {
            ferry_page: "Ferry".into()
        }
    );
    assert_eq!(status.prepared, PreparedStatus::NotPrepared);
    let prepare = &status.todo[0];
    assert_eq!(prepare.step, Step::Prepare);
    assert!(!prepare.in_terminal);
    assert!(prepare.how.contains("Ferry 준비해 줘"), "{prepare:?}");
    assert!(prepare.how.contains("`ferry setup`"), "{prepare:?}");
}

#[tokio::test]
async fn a_posts_db_off_the_spec_is_left_to_fix_in_notion() {
    let h = Harness::prepared().await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    // '나른 날짜'를 지웠다.
    let mut schema = fixture("notion/data_source.json");
    schema["properties"]
        .as_object_mut()
        .unwrap()
        .remove("나른 날짜");
    notion::data_source(&h.notion, notion::DATA_SOURCE_ID, schema).await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(
        status.prepared,
        PreparedStatus::Mismatched {
            mismatches: vec![SpecMismatch::Missing {
                property: "나른 날짜".into(),
                expected_type: "date".into(),
            }]
        }
    );
    let fix = &status.todo[0];
    assert_eq!(fix.step, Step::Prepare);
    assert!(fix.why.contains("'나른 날짜'(날짜) 속성이 없다"), "{fix:?}");
    assert!(fix.how.contains("Notion에서"), "{fix:?}");
    // 상태를 보기만 한다. 글 DB를 고치지 않는다.
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn a_notion_token_that_notion_no_longer_takes_is_left_to_connect_again() {
    let h = Harness::prepared().await;
    notion::fail_everything(&h.notion, 401, fixture("notion/error_401.json")).await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(status.notion, NotionStatus::TokenRejected);
    assert_eq!(status.prepared, PreparedStatus::NotionFirst);
    assert_eq!(status.todo[0].step, Step::ConnectNotion);
    assert!(status.todo[0].why.contains("토큰"), "{:?}", status.todo[0]);
}

#[tokio::test]
async fn a_notion_connection_without_a_ferry_page_is_left_to_connect_again() {
    // 토큰은 맞지만 Ferry 페이지를 정하지 못했다(`ferry connect notion` 중간에 멈췄다).
    let h = Harness::with_notion_connected().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(status.notion, NotionStatus::FerryPageNotSet);
    assert_eq!(status.todo[0].step, Step::ConnectNotion);
}

#[tokio::test]
async fn a_ferry_page_gone_from_notion_is_left_to_connect_again() {
    let h = Harness::prepared().await;
    let mut trashed = fixture("notion/page_ferry.json");
    trashed["in_trash"] = true.into();
    notion::page(&h.notion, notion::FERRY_PAGE_ID, trashed).await;

    let status = h.ferry().status().await.unwrap();

    assert_eq!(status.notion, NotionStatus::FerryPageNotFound);
    assert_eq!(status.prepared, PreparedStatus::NotionFirst);
    assert_eq!(status.todo[0].step, Step::ConnectNotion);
    assert!(
        status.todo[0].how.contains("Ferry 페이지"),
        "{:?}",
        status.todo[0]
    );
}

#[tokio::test]
async fn what_cannot_be_checked_is_reported_but_not_left_as_a_step() {
    // Notion은 서버 오류, 티스토리는 403(한도·세션·추가 인증 가운데 무엇인지 모른다).
    let h = Harness::prepared().await;
    notion::fail_everything(
        &h.notion,
        503,
        serde_json::json!({"object": "error", "status": 503, "code": "service_unavailable", "message": "unavailable"}),
    )
    .await;
    threads::connect(&h).await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, wiremock::ResponseTemplate::new(403))
        .await;

    let status = h.ferry().status().await.unwrap();

    assert!(
        matches!(&status.notion, NotionStatus::Unknown { reason } if reason.contains("503")),
        "{:?}",
        status.notion
    );
    assert_eq!(status.prepared, PreparedStatus::NotionFirst);
    assert!(
        matches!(&status.tistory, TistoryStatus::Unknown { blog_name, reason } if blog_name == tistory::BLOG && reason.contains("403")),
        "{:?}",
        status.tistory
    );
    assert!(status.todo.is_empty(), "{:?}", status.todo);
}

#[tokio::test]
async fn status_renews_a_threads_token_older_than_24_hours_and_shows_the_new_expiry() {
    let h = all_set().await;
    threads::refresh_token(
        &h.threads.server,
        200,
        fixture("threads/refreshed_token.json"),
    )
    .await;
    h.clock.advance(TimeDelta::days(2));
    let renewed_at = h.clock.now();

    let status = h.ferry().status().await.unwrap();

    assert_eq!(
        status.threads,
        ThreadsStatus::Connected {
            expires_at: renewed_at + TimeDelta::seconds(threads::EXPIRES_IN)
        }
    );
    let refreshes = h
        .threads
        .requests()
        .await
        .into_iter()
        .filter(|r| r.url.path() == "/refresh_access_token")
        .count();
    assert_eq!(refreshes, 1);
}
