//! 페이지 읽기: `GET /v1/pages/{page_id}`.
//!
//! 페이지의 `properties`는 '속성 이름 → 값' 맵이다. 값마다 속성 ID와 종류가 함께 온다.
//! Ferry는 속성을 이름이 아니라 ID로 찾으므로, 여기서 이름·ID·종류·값을 한 줄씩 펼쳐 둔다.

use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Notion, NotionError};

/// 페이지 하나. 필요한 것만 읽는다.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawPage")]
pub struct NotionPage {
    pub id: String,
    pub parent: Parent,
    pub in_trash: bool,
    pub properties: Vec<PageProperty>,
}

/// 페이지(또는 DB)의 부모.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Parent {
    /// 워크스페이스 최상위
    Workspace,
    /// 다른 페이지 아래
    PageId { page_id: String },
    /// DB(의 data source) 안. `database_id`는 편의로 함께 온다
    DataSourceId {
        data_source_id: String,
        #[serde(default)]
        database_id: Option<String>,
    },
    /// Ferry가 따로 다루지 않는 부모(블록, 옛 database parent 등)
    #[default]
    #[serde(other)]
    Other,
}

/// 속성 하나의 이름·ID·종류. data source 스키마에서도, 그 DB의 페이지에서도 읽을 수 있다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertySchema {
    /// 이름을 바꿔도 그대로인 ID. 돌려받은 그대로 쓴다(다시 인코딩하지 않는다)
    pub id: String,
    pub name: String,
    /// Notion 종류(예: `rich_text`, `url`)
    pub kind: String,
}

/// 페이지 속성 하나와 그 값.
#[derive(Debug, Clone)]
pub struct PageProperty {
    pub schema: PropertySchema,
    /// 종류와 같은 이름의 키에 든 값
    value: Value,
}

impl PageProperty {
    /// 제목·텍스트 속성의 글자(`plain_text`를 이어 붙인 것). 다른 종류면 `None`이다.
    pub fn plain_text(&self) -> Option<String> {
        if !matches!(self.schema.kind.as_str(), "title" | "rich_text") {
            return None;
        }
        let parts = self.value.as_array()?;
        Some(
            parts
                .iter()
                .filter_map(|part| part.get("plain_text").and_then(Value::as_str))
                .collect(),
        )
    }

    /// URL 속성의 값. 비어 있거나 다른 종류면 `None`이다.
    pub fn url(&self) -> Option<&str> {
        (self.schema.kind == "url")
            .then(|| self.value.as_str())
            .flatten()
    }
}

impl NotionPage {
    /// 제목 속성의 글자. 제목 속성은 페이지마다 하나다.
    pub fn title(&self) -> String {
        self.properties
            .iter()
            .find(|p| p.schema.kind == "title")
            .and_then(PageProperty::plain_text)
            .unwrap_or_default()
    }

    /// 이 ID의 속성.
    pub fn property(&self, id: &str) -> Option<&PageProperty> {
        self.properties.iter().find(|p| p.schema.id == id)
    }

    /// 속성들의 이름·ID·종류. DB 안의 페이지면 그 DB의 스키마와 같다.
    pub fn schema(&self) -> Vec<PropertySchema> {
        self.properties.iter().map(|p| p.schema.clone()).collect()
    }
}

#[derive(Deserialize)]
struct RawPage {
    id: String,
    #[serde(default)]
    parent: Parent,
    #[serde(default)]
    in_trash: bool,
    #[serde(default)]
    properties: Map<String, Value>,
}

#[derive(Deserialize)]
struct RawProperty {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

impl From<RawPage> for NotionPage {
    fn from(raw: RawPage) -> Self {
        let properties = raw
            .properties
            .into_iter()
            .filter_map(|(name, value)| {
                let mut p: RawProperty = serde_json::from_value(value).ok()?;
                let value = p.rest.remove(&p.kind).unwrap_or(Value::Null);
                Some(PageProperty {
                    schema: PropertySchema {
                        id: p.id,
                        name,
                        kind: p.kind,
                    },
                    value,
                })
            })
            .collect();
        Self {
            id: raw.id,
            parent: raw.parent,
            in_trash: raw.in_trash,
            properties,
        }
    }
}

impl Notion {
    /// 페이지 하나를 속성과 함께 읽는다.
    pub async fn page(&self, page_id: &str) -> Result<NotionPage, NotionError> {
        self.send(self.request(Method::GET, &format!("v1/pages/{page_id}")))
            .await
    }
}
