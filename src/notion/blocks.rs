//! 블록 읽기: `GET /v1/blocks/{block_id}/children`.

use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Notion, NotionError};

/// Notion 블록 하나. 종류별 내용(`body`)은 종류를 보고 IR로 바꿀 때 해석한다.
/// 그래서 Ferry가 모르는 새 종류가 와도 읽기는 실패하지 않는다.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawBlock")]
pub struct NotionBlock {
    pub id: String,
    /// 응답의 `type`(예: `paragraph`, `heading_1`)
    pub kind: String,
    pub has_children: bool,
    /// `type`과 같은 이름의 키에 든 종류별 객체
    pub body: Value,
}

#[derive(Deserialize)]
struct RawBlock {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    has_children: bool,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

impl From<RawBlock> for NotionBlock {
    fn from(mut raw: RawBlock) -> Self {
        let body = raw.rest.remove(&raw.kind).unwrap_or(Value::Null);
        Self {
            id: raw.id,
            kind: raw.kind,
            has_children: raw.has_children,
            body,
        }
    }
}

#[derive(Deserialize)]
struct BlockList {
    results: Vec<NotionBlock>,
    next_cursor: Option<String>,
    has_more: bool,
}

impl Notion {
    /// 블록(또는 페이지)의 바로 아래 자식 블록을 모두 읽는다.
    /// 끝은 `has_more`로만 판단하고, 커서는 해석하지 않고 그대로 넘긴다.
    pub async fn block_children(&self, block_id: &str) -> Result<Vec<NotionBlock>, NotionError> {
        let path = format!("v1/blocks/{block_id}/children");
        let mut blocks = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut request = self
                .request(Method::GET, &path)
                .query(&[("page_size", "100")]);
            if let Some(c) = &cursor {
                request = request.query(&[("start_cursor", c)]);
            }
            let page: BlockList = self.send(request).await?;
            blocks.extend(page.results);
            match (page.has_more, page.next_cursor) {
                (true, Some(next)) => cursor = Some(next),
                _ => return Ok(blocks),
            }
        }
    }
}
