//! `ferry connect notion`의 연결 로직: 터미널에서 받은 연동 토큰을 Notion에 확인하고 키체인에 넣는다.

mod support;

use ferry::secrets::SecretKey;
use support::{Harness, fixture, notion};

#[tokio::test]
async fn connect_notion_checks_the_token_with_notion_then_keeps_it_in_the_keychain() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;

    // 붙여 넣을 때 딸려 온 공백과 줄바꿈은 뗀다.
    let connection = h
        .ferry()
        .connect_notion("  pasted-test-token\n")
        .await
        .unwrap();

    assert_eq!(connection.workspace_name, "Example Workspace");
    assert_eq!(
        h.secrets.value(SecretKey::NotionToken).as_deref(),
        Some("pasted-test-token")
    );
    let requests = h.notion_requests().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].url.path(), "/v1/users/me");
    assert_eq!(
        requests[0].headers.get("authorization").unwrap(),
        "Bearer pasted-test-token"
    );
}

#[tokio::test]
async fn connect_notion_keeps_nothing_when_notion_rejects_the_token() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 401, fixture("notion/error_401.json")).await;

    let err = h
        .ferry()
        .connect_notion("wrong-test-token")
        .await
        .unwrap_err();

    assert!(err.to_string().contains("토큰이 맞지 않다"), "{err}");
    assert!(!err.to_string().contains("wrong-test-token"), "{err}");
    assert_eq!(h.secrets.value(SecretKey::NotionToken), None);
}

#[tokio::test]
async fn connect_notion_with_an_empty_token_asks_notion_nothing() {
    let h = Harness::new().await;

    let err = h.ferry().connect_notion(" \n").await.unwrap_err();

    assert!(err.to_string().contains("토큰이 비어 있다"), "{err}");
    assert!(h.notion_requests().await.is_empty());
    assert_eq!(h.secrets.value(SecretKey::NotionToken), None);
}

#[tokio::test]
async fn preview_uses_the_token_put_in_by_connect_notion() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    h.ferry().connect_notion("pasted-test-token").await.unwrap();
    h.ferry().preview(notion::POST_LINK).await.unwrap();

    let requests = h.notion_requests().await;
    let read = requests
        .iter()
        .find(|r| r.url.path().ends_with("/children"))
        .expect("블록 읽기 요청");
    assert_eq!(
        read.headers.get("authorization").unwrap(),
        "Bearer pasted-test-token"
    );
}
