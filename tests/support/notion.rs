//! 가짜 Notion 서버에 응답을 거는 도우미. 응답 본문은 `tests/fixtures/notion/`의 예시를 쓴다.

use serde_json::{Map, Value};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_partial_json, method, path, query_param, query_param_is_missing},
};

/// fixture의 가짜 글(페이지) ID.
pub const POST_ID: &str = "a0000000-0000-4000-8000-000000000001";

/// 위 글을 가리키는, Notion이 2026년부터 내주는 꼴의 링크.
pub const POST_LINK: &str = "https://app.notion.com/p/Rust-a0000000000040008000000000000001";

/// fixture 글(`notion/page_post.json`)의 속성 맵을 고친 페이지 응답.
pub fn post_with(change: impl FnOnce(&mut Map<String, Value>)) -> Value {
    let mut page = super::fixture("notion/page_post.json");
    change(page["properties"].as_object_mut().unwrap());
    page
}

/// `GET /v1/blocks/{block_id}/children`의 첫 쪽.
pub async fn children(server: &MockServer, block_id: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/blocks/{block_id}/children")))
        .and(query_param_is_missing("start_cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1/blocks/{block_id}/children?start_cursor={cursor}`: 다음 쪽.
pub async fn children_after(server: &MockServer, block_id: &str, cursor: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/blocks/{block_id}/children")))
        .and(query_param("start_cursor", cursor))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// 어느 경로에든 같은 에러를 돌려준다.
pub async fn fail_everything(server: &MockServer, status: u16, body: Value) {
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1/users/me`
pub async fn users_me(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("GET"))
        .and(path("/v1/users/me"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// fixture의 가짜 Ferry 페이지 ID.
pub const FERRY_PAGE_ID: &str = "f0000000-0000-4000-8000-000000000001";

/// fixture의 가짜 글 DB(database, 컨테이너) ID.
pub const DATABASE_ID: &str = "db000000-0000-4000-8000-000000000001";

/// fixture의 가짜 글 DB data source ID.
pub const DATA_SOURCE_ID: &str = "d5000000-0000-4000-8000-000000000001";

/// `POST /v1/search`: 연동에 공유된 페이지 검색.
pub async fn search(server: &MockServer, body: Value) {
    Mock::given(method("POST"))
        .and(path("/v1/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// `POST /v1/search`에 `start_cursor: {cursor}`를 넣어 온 다음 쪽. [`search`]보다 먼저 답한다.
pub async fn search_after(server: &MockServer, cursor: &str, body: Value) {
    Mock::given(method("POST"))
        .and(path("/v1/search"))
        .and(body_partial_json(
            serde_json::json!({ "start_cursor": cursor }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .with_priority(1)
        .mount(server)
        .await;
}

/// `GET /v1/pages/{page_id}`
pub async fn page(server: &MockServer, page_id: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/pages/{page_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// [`page`]와 같지만, 나중에 건 [`page`]가 먼저 답한다(우선순위가 낮다).
pub async fn default_page(server: &MockServer, page_id: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/pages/{page_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .with_priority(10)
        .mount(server)
        .await;
}

/// `PATCH /v1/pages/{page_id}`: 페이지 속성 쓰기. 응답은 고친 뒤의 페이지다.
pub async fn update_page(server: &MockServer, page_id: &str, status: u16, body: Value) {
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/pages/{page_id}")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1/databases/{database_id}`
pub async fn database(server: &MockServer, database_id: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/databases/{database_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// `GET /v1/data_sources/{data_source_id}`: 글 DB의 속성 스키마.
pub async fn data_source(server: &MockServer, data_source_id: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/v1/data_sources/{data_source_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// `POST /v1/databases`: 글 DB 만들기.
pub async fn create_database(server: &MockServer, status: u16, body: Value) {
    Mock::given(method("POST"))
        .and(path("/v1/databases"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

/// `PATCH /v1/data_sources/{data_source_id}`: 속성 더하기. 응답은 고친 뒤의 스키마다.
pub async fn update_data_source(server: &MockServer, data_source_id: &str, body: Value) {
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/data_sources/{data_source_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}
