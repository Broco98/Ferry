//! `prepare()`: Ferry 페이지 안에 글 DB를 규격대로 만들거나 맞춘다.
//! 여러 번 불러도 안전하다. 없는 것만 만들고, 있는 것은 건드리지 않고, 규격과 다른 것은 알리기만 한다.

mod support;

use chrono::TimeDelta;
use ferry::core::{Prepared, SpecMismatch};
use serde_json::{Value, json};
use support::{Harness, fixture, notion, threads};

/// 글 DB와 규격 일곱 속성. 준비 결과에 이 이름으로 나온다.
const EVERYTHING: [&str; 8] = [
    "글 DB",
    "제목",
    "소개 문구",
    "카테고리",
    "태그",
    "티스토리",
    "Threads",
    "나른 날짜",
];

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// `ferry connect notion`까지 마쳤고, Ferry 페이지는 비어 있는 컴퓨터.
async fn connected_with_an_empty_ferry_page() -> Harness {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_empty.json"),
    )
    .await;
    h
}

/// Ferry 페이지 안에 글 DB가 이미 있지만 이 컴퓨터의 설정에는 아직 없다(만들기 응답을 받지 못했을 때 등).
async fn connected_with_a_posts_db_not_in_the_config(schema: Value) -> Harness {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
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
    notion::data_source(&h.notion, notion::DATA_SOURCE_ID, schema).await;
    h
}

/// fixture 스키마의 속성 맵을 고친다.
fn schema_with(change: impl FnOnce(&mut serde_json::Map<String, Value>)) -> Value {
    let mut schema = fixture("notion/data_source.json");
    change(schema["properties"].as_object_mut().unwrap());
    schema
}

#[tokio::test]
async fn prepare_without_notion_connection_says_to_run_ferry_connect_notion() {
    let h = Harness::new().await;

    let err = h.ferry().prepare().await.unwrap_err();

    assert!(err.to_string().contains("`ferry setup`"), "{err}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn prepare_without_a_ferry_page_says_to_run_ferry_connect_notion_to_find_it() {
    let h = Harness::with_notion_connected().await;

    let err = h.ferry().prepare().await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("Ferry 페이지"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn prepare_when_ferry_cannot_see_the_ferry_page_says_to_connect_it_again() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::ferry_page_config());
    notion::fail_everything(&h.notion, 404, fixture("notion/error_404.json")).await;

    let err = h.ferry().prepare().await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("Ferry 페이지를 찾지 못했다"), "{message}");
    assert!(message.contains("`ferry setup`"), "{message}");
    assert!(h.notion_writes().await.is_empty());
}

#[tokio::test]
async fn prepare_creates_the_posts_db_with_the_seven_spec_properties_in_the_ferry_page() {
    let h = connected_with_an_empty_ferry_page().await;
    notion::create_database(&h.notion, 200, fixture("notion/database.json")).await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(
        prepared,
        Prepared {
            created: names(&EVERYTHING),
            kept: vec![],
            mismatched: vec![],
        }
    );
    let creates = h.notion_requests_to("POST", "/v1/databases").await;
    assert_eq!(creates.len(), 1);
    assert_eq!(
        creates[0].body_json::<Value>().unwrap(),
        json!({
            "parent": { "type": "page_id", "page_id": notion::FERRY_PAGE_ID },
            "title": [ { "type": "text", "text": { "content": "글" } } ],
            "is_inline": true,
            "initial_data_source": {
                "properties": {
                    "제목": { "title": {} },
                    "소개 문구": { "rich_text": {} },
                    "카테고리": { "select": {} },
                    "태그": { "multi_select": {} },
                    "티스토리": { "url": {} },
                    "Threads": { "url": {} },
                    "나른 날짜": { "date": {} }
                }
            }
        })
    );
    // 글 DB ID, data source ID, 속성 ID 대응표가 설정 파일에 들어간다.
    assert_eq!(h.config.value(), support::prepared_config());
}

#[tokio::test]
async fn prepare_twice_changes_nothing_the_second_time() {
    let h = connected_with_an_empty_ferry_page().await;
    notion::create_database(&h.notion, 200, fixture("notion/database.json")).await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;

    h.ferry().prepare().await.unwrap();
    let config_after_first = h.config.value();
    let second = h.ferry().prepare().await.unwrap();

    assert_eq!(
        second,
        Prepared {
            created: vec![],
            kept: names(&EVERYTHING),
            mismatched: vec![],
        }
    );
    assert_eq!(h.config.value(), config_after_first);
    assert_eq!(h.notion_writes().await.len(), 1, "글 DB 만들기 한 번뿐");
}

#[tokio::test]
async fn prepare_adds_only_the_missing_properties_to_a_posts_db_that_is_already_there() {
    let h = connected_with_a_posts_db_not_in_the_config(schema_with(|p| {
        p.remove("Threads");
        p.remove("나른 날짜");
    }))
    .await;
    notion::update_data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(
        prepared,
        Prepared {
            created: names(&["Threads", "나른 날짜"]),
            kept: names(&["글 DB", "제목", "소개 문구", "카테고리", "태그", "티스토리"]),
            mismatched: vec![],
        }
    );
    let writes = h.notion_writes().await;
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert_eq!(writes[0].method.as_str(), "PATCH");
    assert_eq!(
        writes[0].body_json::<Value>().unwrap(),
        json!({ "properties": { "Threads": { "url": {} }, "나른 날짜": { "date": {} } } })
    );
    assert_eq!(h.config.value(), support::prepared_config());
}

#[tokio::test]
async fn prepare_does_not_add_a_property_whose_name_is_already_taken_and_says_so() {
    let h = connected_with_a_posts_db_not_in_the_config(schema_with(|p| {
        p.remove("나른 날짜");
        p["티스토리"] = json!({
            "id": "Ts%7Bt", "name": "티스토리", "description": null, "type": "rich_text", "rich_text": {}
        });
    }))
    .await;
    // 더한 뒤의 스키마: 나른 날짜만 새로 생겼다.
    notion::update_data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        schema_with(|p| {
            p["티스토리"] = json!({
                "id": "Ts%7Bt", "name": "티스토리", "description": null, "type": "rich_text", "rich_text": {}
            });
        }),
    )
    .await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(prepared.created, names(&["나른 날짜"]));
    assert_eq!(
        prepared.mismatched,
        [SpecMismatch::WrongType {
            property: "티스토리".into(),
            name: "티스토리".into(),
            expected_type: "url".into(),
            found_type: "rich_text".into(),
        }]
    );
    // 같은 이름을 보내면 Notion이 그 속성의 종류를 바꾸므로, 티스토리는 보내지 않는다.
    let writes = h.notion_writes().await;
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0].body_json::<Value>().unwrap(),
        json!({ "properties": { "나른 날짜": { "date": {} } } })
    );
}

#[tokio::test]
async fn prepare_only_reports_properties_that_were_deleted_or_changed_type_and_fixes_nothing() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::prepared_config());
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        schema_with(|p| {
            p.remove("나른 날짜");
            p["티스토리"] = json!({
                "id": "Ts%7Bt", "name": "티스토리", "description": null, "type": "rich_text", "rich_text": {}
            });
            // 이름만 바꾼 속성은 ID로 찾으므로 규격대로다.
            let mut threads = p.remove("Threads").unwrap();
            threads["name"] = json!("스레드");
            p.insert("스레드".into(), threads);
        }),
    )
    .await;

    let first = h.ferry().prepare().await.unwrap();
    let second = h.ferry().prepare().await.unwrap();

    let expected = Prepared {
        created: vec![],
        kept: names(&["글 DB", "제목", "소개 문구", "카테고리", "태그", "Threads"]),
        mismatched: vec![
            SpecMismatch::WrongType {
                property: "티스토리".into(),
                name: "티스토리".into(),
                expected_type: "url".into(),
                found_type: "rich_text".into(),
            },
            SpecMismatch::Missing {
                property: "나른 날짜".into(),
                expected_type: "date".into(),
            },
        ],
    };
    assert_eq!(first, expected);
    assert_eq!(second, expected);
    // 지워진 '나른 날짜'를 다시 만들지도, 이름을 바꾼 'Threads' 옆에 'Threads'를 새로 만들지도 않는다.
    assert!(h.notion_writes().await.is_empty());
    assert_eq!(h.config.value(), support::prepared_config());
}

#[tokio::test]
async fn prepare_does_not_send_the_create_request_again_when_notion_fails_and_says_the_db_may_exist()
 {
    let h = connected_with_an_empty_ferry_page().await;
    notion::create_database(
        &h.notion,
        500,
        json!({"object": "error", "status": 500, "code": "internal_server_error", "message": "Unexpected error."}),
    )
    .await;

    let err = h.ferry().prepare().await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("생겼을 수 있다"), "{message}");
    assert!(message.contains("`prepare`를 다시"), "{message}");
    assert_eq!(h.notion_requests_to("POST", "/v1/databases").await.len(), 1);
    assert_eq!(h.config.value(), support::ferry_page_config());
}

#[tokio::test]
async fn prepare_makes_a_new_posts_db_when_the_one_in_the_config_is_gone_from_notion() {
    let h = connected_with_an_empty_ferry_page().await;
    // 설정에는 글 DB가 있지만 Notion에는 없다(이 data source에는 404가 간다).
    let mut config = support::prepared_config();
    config.posts_db.data_source_id = Some("d5000000-0000-4000-8000-0000000000dd".into());
    h.config.put(config);
    notion::create_database(&h.notion, 200, fixture("notion/database.json")).await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(prepared.created, names(&EVERYTHING));
    assert_eq!(h.config.value(), support::prepared_config());
}

#[tokio::test]
async fn prepare_makes_a_new_posts_db_when_the_one_in_the_config_is_in_the_trash() {
    const NEW_DATA_SOURCE_ID: &str = "d5000000-0000-4000-8000-000000000002";
    let h = connected_with_an_empty_ferry_page().await;
    h.config.put(support::prepared_config());
    let mut trashed = fixture("notion/data_source.json");
    trashed["in_trash"] = json!(true);
    notion::data_source(&h.notion, notion::DATA_SOURCE_ID, trashed).await;
    let mut created = fixture("notion/database.json");
    created["data_sources"][0]["id"] = json!(NEW_DATA_SOURCE_ID);
    notion::create_database(&h.notion, 200, created).await;
    let mut schema = fixture("notion/data_source.json");
    schema["id"] = json!(NEW_DATA_SOURCE_ID);
    notion::data_source(&h.notion, NEW_DATA_SOURCE_ID, schema).await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(prepared.created, names(&EVERYTHING));
    assert_eq!(
        h.config.value().posts_db.data_source_id.as_deref(),
        Some(NEW_DATA_SOURCE_ID)
    );
}

#[tokio::test]
async fn prepare_takes_up_a_deleted_property_that_broco_made_again_with_the_spec_name_and_type() {
    let h = Harness::with_notion_connected().await;
    h.config.put(support::prepared_config());
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        schema_with(|p| {
            p["나른 날짜"] = json!({
                "id": "Nd%3Aw", "name": "나른 날짜", "description": null, "type": "date", "date": {}
            });
        }),
    )
    .await;

    let prepared = h.ferry().prepare().await.unwrap();

    assert_eq!(
        prepared,
        Prepared {
            created: vec![],
            kept: names(&EVERYTHING),
            mismatched: vec![],
        }
    );
    assert!(h.notion_writes().await.is_empty());
    let ids = h.config.value().posts_db.property_ids.unwrap();
    assert_eq!(ids.carried_on.as_deref(), Some("Nd%3Aw"));
}

#[tokio::test]
async fn prepare_renews_the_threads_token_after_24_hours_and_is_not_stopped_when_renewal_fails() {
    for (status, body, renewed) in threads::renewal_cases() {
        let h =
            connected_with_a_posts_db_not_in_the_config(fixture("notion/data_source.json")).await;
        threads::connect(&h).await;
        threads::refresh_token(&h.threads.server, status, body).await;
        h.clock.advance(TimeDelta::hours(25));

        let prepared = h.ferry().prepare().await.unwrap();

        // 도구가 돌 때 갱신 규칙은 돈다. 준비는 Threads가 필요 없으니 갱신에 실패해도 막지 않는다.
        assert_eq!(prepared.kept, names(&EVERYTHING));
        assert_eq!(threads::refreshes(&h).await.len(), 1);
        let expected = if renewed {
            threads::REFRESHED_TOKEN
        } else {
            threads::LONG_LIVED_TOKEN
        };
        assert_eq!(threads::kept_access_token(&h), expected);
    }
}
