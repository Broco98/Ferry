//! `ferry connect notion`의 연결 로직: 터미널에서 받은 연동 토큰을 Notion에 확인하고 키체인에 넣는다.
//! 그다음 연동에 공유된 최상위 페이지를 Ferry 페이지로 삼고, 그 안에 글 DB가 이미 있으면 속성 ID를 맞춘다.

mod support;

use ferry::{
    core::{ChosenFerryPage, FerryPageLookup, PostsDbLookup},
    secrets::SecretKey,
};
use serde_json::{Value, json};
use support::{Harness, fixture, notion};

/// Ferry 페이지 하나가 연동에 공유되어 있고, 그 안은 아직 비어 있는 Notion.
async fn shared_empty_ferry_page(h: &Harness) {
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    // Ferry 페이지(최상위)와 그 아래 페이지 하나. 최상위는 Ferry 페이지뿐이다.
    notion::search(&h.notion, fixture("notion/search_pages.json")).await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_empty.json"),
    )
    .await;
}

#[tokio::test]
async fn connect_notion_checks_the_token_with_notion_then_keeps_it_in_the_keychain() {
    let h = Harness::new().await;
    shared_empty_ferry_page(&h).await;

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
    assert_eq!(requests[0].url.path(), "/v1/users/me");
    for request in &requests {
        assert_eq!(
            request.headers.get("authorization").unwrap(),
            "Bearer pasted-test-token"
        );
    }
}

#[tokio::test]
async fn connect_notion_makes_the_only_top_level_page_shared_with_the_connection_the_ferry_page() {
    let h = Harness::new().await;
    shared_empty_ferry_page(&h).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert_eq!(
        connection.ferry_page,
        FerryPageLookup::Found(ChosenFerryPage {
            title: "Ferry".into(),
            posts_db: PostsDbLookup::NotYet,
        })
    );
    assert_eq!(
        h.config.value().ferry_page_id.as_deref(),
        Some(notion::FERRY_PAGE_ID)
    );
    let searches = h.notion_requests_to("POST", "/v1/search").await;
    assert_eq!(searches.len(), 1);
    assert_eq!(
        searches[0].body_json::<Value>().unwrap(),
        json!({"filter": {"property": "object", "value": "page"}, "page_size": 100})
    );
}

#[tokio::test]
async fn connect_notion_reads_every_page_of_search_results_to_find_the_ferry_page() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    let all = fixture("notion/search_pages.json");
    // 첫 쪽에는 Ferry 페이지 아래 페이지만, 다음 쪽에 Ferry 페이지가 온다.
    let mut first = all.clone();
    first["results"] = json!([all["results"][1]]);
    first["has_more"] = json!(true);
    first["next_cursor"] = json!("cursor-2");
    let mut second = all.clone();
    second["results"] = json!([all["results"][0]]);
    notion::search(&h.notion, first).await;
    notion::search_after(&h.notion, "cursor-2", second).await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_empty.json"),
    )
    .await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert!(
        matches!(connection.ferry_page, FerryPageLookup::Found(_)),
        "{connection:?}"
    );
    assert_eq!(
        h.config.value().ferry_page_id.as_deref(),
        Some(notion::FERRY_PAGE_ID)
    );
    assert_eq!(h.notion_requests_to("POST", "/v1/search").await.len(), 2);
}

#[tokio::test]
async fn connect_notion_asks_for_the_ferry_page_link_when_no_top_level_page_is_shared() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    // 연동에 공유된 것이 다른 페이지 아래의 페이지뿐이다.
    let mut search = fixture("notion/search_pages.json");
    search["results"] = json!([search["results"][1]]);
    notion::search(&h.notion, search).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert_eq!(connection.ferry_page, FerryPageLookup::NoneShared);
    assert_eq!(h.config.value().ferry_page_id, None);
    assert_eq!(
        h.secrets.value(SecretKey::NotionToken).as_deref(),
        Some("pasted-test-token")
    );
}

#[tokio::test]
async fn connect_notion_asks_for_the_ferry_page_link_when_several_top_level_pages_are_shared() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    let mut search = fixture("notion/search_pages.json");
    search["results"][1]["parent"] = json!({"type": "workspace", "workspace": true});
    notion::search(&h.notion, search).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert_eq!(
        connection.ferry_page,
        FerryPageLookup::Several(vec!["Ferry".into(), "메모".into()])
    );
    assert_eq!(h.config.value().ferry_page_id, None);
}

#[tokio::test]
async fn connect_notion_does_not_take_a_page_in_the_trash_for_the_ferry_page() {
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    let mut search = fixture("notion/search_pages.json");
    search["results"][0]["in_trash"] = json!(true);
    notion::search(&h.notion, search).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert_eq!(connection.ferry_page, FerryPageLookup::NoneShared);
}

#[tokio::test]
async fn connect_ferry_page_makes_the_linked_page_the_ferry_page() {
    let h = Harness::with_notion_connected().await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_empty.json"),
    )
    .await;

    let setup = h
        .ferry()
        .connect_ferry_page("https://app.notion.com/p/Ferry-f0000000000040008000000000000001")
        .await
        .unwrap();

    assert_eq!(
        setup,
        ChosenFerryPage {
            title: "Ferry".into(),
            posts_db: PostsDbLookup::NotYet,
        }
    );
    assert_eq!(
        h.config.value().ferry_page_id.as_deref(),
        Some(notion::FERRY_PAGE_ID)
    );
}

#[tokio::test]
async fn connect_ferry_page_refuses_what_is_not_a_link_without_asking_notion() {
    let h = Harness::with_notion_connected().await;

    let err = h
        .ferry()
        .connect_ferry_page("Ferry 페이지")
        .await
        .unwrap_err();

    assert!(
        err.to_string().contains("Ferry 페이지 링크가 아니다"),
        "{err}"
    );
    assert!(h.notion_requests().await.is_empty());
    assert_eq!(h.config.value().ferry_page_id, None);
}

#[tokio::test]
async fn connect_ferry_page_of_a_page_ferry_cannot_see_says_to_connect_it() {
    let h = Harness::with_notion_connected().await;
    notion::fail_everything(&h.notion, 404, fixture("notion/error_404.json")).await;

    let err = h
        .ferry()
        .connect_ferry_page("https://app.notion.com/p/Ferry-f0000000000040008000000000000001")
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Ferry 연동에 연결"), "{err}");
    assert_eq!(h.config.value().ferry_page_id, None);
}

/// Ferry 페이지 하나가 공유되어 있고, 그 안에 글 DB(속성 스키마는 `data_source`)가 이미 있는 Notion.
async fn shared_ferry_page_with_posts_db(h: &Harness, data_source: Value) {
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    notion::search(&h.notion, fixture("notion/search_pages.json")).await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_ferry_page.json"),
    )
    .await;
    notion::database(
        &h.notion,
        notion::DATABASE_ID,
        fixture("notion/database.json"),
    )
    .await;
    notion::data_source(&h.notion, notion::DATA_SOURCE_ID, data_source).await;
}

#[tokio::test]
async fn connect_notion_on_another_computer_finds_the_posts_db_and_matches_property_ids_once() {
    let h = Harness::new().await;
    shared_ferry_page_with_posts_db(&h, fixture("notion/data_source.json")).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert_eq!(
        connection.ferry_page,
        FerryPageLookup::Found(ChosenFerryPage {
            title: "Ferry".into(),
            posts_db: PostsDbLookup::Found,
        })
    );
    assert_eq!(h.config.value(), support::prepared_config());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn connect_notion_on_another_computer_stops_and_says_which_properties_did_not_match() {
    let h = Harness::new().await;
    let mut schema = fixture("notion/data_source.json");
    let properties = schema["properties"].as_object_mut().unwrap();
    properties.remove("나른 날짜");
    properties["티스토리"] = json!({
        "id": "Ts%7Bt", "name": "티스토리", "description": null, "type": "rich_text", "rich_text": {}
    });
    // 이름만 바꾼 속성도 처음 맞출 때는 찾지 못한다.
    let threads = properties.remove("Threads").unwrap();
    properties.insert("스레드".into(), threads);
    shared_ferry_page_with_posts_db(&h, schema).await;

    let err = h
        .ferry()
        .connect_notion("pasted-test-token")
        .await
        .unwrap_err();

    let message = err.to_string();
    assert!(
        message.contains("'티스토리' 속성이 텍스트이다"),
        "{message}"
    );
    assert!(
        message.contains("'나른 날짜'(날짜) 속성이 없다"),
        "{message}"
    );
    assert!(message.contains("'Threads'(URL) 속성이 없다"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    let config = h.config.value();
    assert_eq!(config, support::ferry_page_config());
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn connect_notion_again_on_the_same_computer_keeps_property_ids_even_after_renames() {
    let h = Harness::new().await;
    h.config.put(support::prepared_config());
    let mut schema = fixture("notion/data_source.json");
    let properties = schema["properties"].as_object_mut().unwrap();
    let mut tistory = properties.remove("티스토리").unwrap();
    tistory["name"] = json!("Tistory 주소");
    properties.insert("Tistory 주소".into(), tistory);
    shared_ferry_page_with_posts_db(&h, schema).await;

    let connection = h.ferry().connect_notion("pasted-test-token").await.unwrap();

    assert!(
        matches!(
            connection.ferry_page,
            FerryPageLookup::Found(ChosenFerryPage {
                posts_db: PostsDbLookup::Found,
                ..
            })
        ),
        "{connection:?}"
    );
    assert_eq!(h.config.value(), support::prepared_config());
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
async fn preview_uses_the_token_and_the_posts_db_found_by_connect_notion() {
    let h = Harness::new().await;
    shared_ferry_page_with_posts_db(&h, fixture("notion/data_source.json")).await;
    notion::page(&h.notion, notion::POST_ID, fixture("notion/page_post.json")).await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    h.ferry().connect_notion("pasted-test-token").await.unwrap();
    // 나르기 전 검사가 도착지 연결도 보므로 Threads와 티스토리도 연결해 둔다.
    support::threads::connect(&h).await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(
            support::tistory::BLOG,
            support::tistory::FakeTistory::category_list(),
        )
        .await;
    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
    let children_path = format!("/v1/blocks/{}/children", notion::POST_ID);
    let read = h.notion_requests_to("GET", &children_path).await;
    assert_eq!(
        read[0].headers.get("authorization").unwrap(),
        "Bearer pasted-test-token"
    );
}
