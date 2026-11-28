//! 가짜 그림 파일 서버. Notion 글의 그림 주소(Notion에 올린 그림의 서명된 주소, 바깥 주소 그림)가 이 서버를 가리키게 한다.
//! 그림 바이트는 `tests/fixtures/images/`의 아주 작은 가짜 그림이다.

use std::path::PathBuf;

use serde_json::Value;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

/// Notion 글 fixture의 그림 주소에서 이 자리를 가짜 파일 서버 주소로 바꾼다.
const FILES_HOST: &str = "{files}";

pub struct FakeFiles {
    pub server: MockServer,
}

impl FakeFiles {
    pub async fn start() -> Self {
        Self {
            server: MockServer::start().await,
        }
    }

    /// `tests/fixtures/notion/` 아래 블록 목록 fixture. 그림 주소의 `{files}`를 이 서버 주소로 바꾼다.
    pub fn notion_children(&self, relative: &str) -> Value {
        let path: PathBuf = [
            env!("CARGO_MANIFEST_DIR"),
            "tests",
            "fixtures",
            "notion",
            relative,
        ]
        .iter()
        .collect();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()));
        serde_json::from_str(&text.replace(FILES_HOST, &self.server.uri()))
            .unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
    }

    /// `GET {file_path}`가 `tests/fixtures/images/{image}`를 이 Content-Type으로 돌려준다.
    pub async fn serve(&self, file_path: &str, image: &str, content_type: &str) {
        self.respond(
            file_path,
            ResponseTemplate::new(200).set_body_raw(image_bytes(image), content_type),
        )
        .await;
    }

    /// `GET {file_path}`가 이 응답을 돌려준다.
    pub async fn respond(&self, file_path: &str, response: ResponseTemplate) {
        Mock::given(method("GET"))
            .and(path(file_path))
            .respond_with(response)
            .mount(&self.server)
            .await;
    }

    /// 가짜 파일 서버가 받은 요청 전부.
    pub async fn requests(&self) -> Vec<wiremock::Request> {
        self.server.received_requests().await.unwrap_or_default()
    }
}

/// `tests/fixtures/images/` 아래 그림 파일의 바이트.
pub fn image_bytes(image: &str) -> Vec<u8> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "images",
        image,
    ]
    .iter()
    .collect();
    std::fs::read(&path).unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
}
