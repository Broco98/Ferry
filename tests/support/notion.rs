//! 가짜 Notion 서버에 응답을 거는 도우미. 응답 본문은 `tests/fixtures/notion/`의 예시를 쓴다.

use serde_json::Value;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param, query_param_is_missing},
};

/// fixture의 가짜 글(페이지) ID.
pub const POST_ID: &str = "a0000000-0000-4000-8000-000000000001";

/// 위 글을 가리키는, Notion이 2026년부터 내주는 꼴의 링크.
pub const POST_LINK: &str = "https://app.notion.com/p/Rust-a0000000000040008000000000000001";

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
