//! 연동에 공유된 페이지 찾기: `POST /v1/search`.

use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

use super::{Notion, NotionError, NotionPage, Parent};

#[derive(Deserialize)]
struct SearchList {
    results: Vec<NotionPage>,
    next_cursor: Option<String>,
    has_more: bool,
}

impl Notion {
    /// 연동에 공유된 워크스페이스 최상위 페이지를 모두 찾는다. 휴지통에 든 것은 뺀다.
    ///
    /// 검색에는 부모로 거르는 필터가 없어서 받은 쪽에서 거른다.
    /// 검색 색인은 늦게 반영되므로, 막 공유한 페이지는 아직 안 나올 수 있다.
    pub async fn shared_top_level_pages(&self) -> Result<Vec<NotionPage>, NotionError> {
        let mut pages = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut body = json!({
                "filter": { "property": "object", "value": "page" },
                "page_size": 100,
            });
            if let Some(c) = &cursor {
                body["start_cursor"] = json!(c);
            }
            let request = self
                .request(Method::POST, "v1/search")
                // 속성은 제목만 받아 응답을 가볍게 한다.
                .query(&[("filter_properties", "title")])
                .json(&body);
            let list: SearchList = self.send(request).await?;
            pages.extend(
                list.results
                    .into_iter()
                    .filter(|p| p.parent == Parent::Workspace && !p.in_trash),
            );
            match (list.has_more, list.next_cursor) {
                (true, Some(next)) => cursor = Some(next),
                _ => return Ok(pages),
            }
        }
    }
}
