//! 글 DB 만들기·읽기와 속성 더하기.
//!
//! Notion의 DB는 database(컨테이너)와 data source(속성 스키마) 둘로 나뉜다.
//! - `POST /v1/databases`: database와 첫 data source를 한 번에 만든다.
//! - `GET /v1/databases/{id}`: data source ID들을 얻는다. 속성 스키마는 없다.
//! - `GET /v1/data_sources/{id}`: 속성 스키마
//! - `PATCH /v1/data_sources/{id}`: 속성 더하기. 이미 있는 이름을 키로 보내면 그 속성의 종류가 바뀐다.

use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{Notion, NotionError, PropertyKind, PropertySchema};

/// database(컨테이너) 하나.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawDatabase")]
pub struct NotionDatabase {
    pub id: String,
    /// 이 database의 data source ID들. 만들기 응답이 '부분 응답'이면 비어 있다
    pub data_source_ids: Vec<String>,
}

/// data source 하나와 그 속성 스키마.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawDataSource")]
pub struct DataSource {
    pub id: String,
    /// 휴지통에 들었다
    pub in_trash: bool,
    pub properties: Vec<PropertySchema>,
}

/// 새로 만들 속성 하나: 이름과 Notion 종류.
#[derive(Debug, Clone)]
pub struct NewProperty<'a> {
    pub name: &'a str,
    pub kind: PropertyKind,
}

#[derive(Deserialize)]
struct RawDatabase {
    id: String,
    #[serde(default)]
    data_sources: Vec<IdOnly>,
}

#[derive(Deserialize)]
struct IdOnly {
    id: String,
}

impl From<RawDatabase> for NotionDatabase {
    fn from(raw: RawDatabase) -> Self {
        Self {
            id: raw.id,
            data_source_ids: raw.data_sources.into_iter().map(|d| d.id).collect(),
        }
    }
}

#[derive(Deserialize)]
struct RawDataSource {
    id: String,
    #[serde(default)]
    in_trash: bool,
    #[serde(default)]
    properties: Map<String, Value>,
}

#[derive(Deserialize)]
struct RawSchema {
    id: String,
    #[serde(rename = "type")]
    kind: String,
}

impl From<RawDataSource> for DataSource {
    fn from(raw: RawDataSource) -> Self {
        let properties = raw
            .properties
            .into_iter()
            .filter_map(|(name, value)| {
                let schema: RawSchema = serde_json::from_value(value).ok()?;
                Some(PropertySchema {
                    id: schema.id,
                    name,
                    kind: PropertyKind::from(schema.kind.as_str()),
                })
            })
            .collect();
        Self {
            id: raw.id,
            in_trash: raw.in_trash,
            properties,
        }
    }
}

/// `{"이름": {"종류": {}}, …}`. 종류별 설정은 모두 비워 둔다.
fn property_configs(properties: &[NewProperty]) -> Value {
    Value::Object(
        properties
            .iter()
            .map(|p| (p.name.to_owned(), json!({ p.kind.as_str(): {} })))
            .collect(),
    )
}

impl Notion {
    /// 페이지 안에 표 모양(inline) DB를 만든다. 속성은 이름을 키로 넣는다.
    ///
    /// **한 번만 보낸다.** 응답이 없거나 5xx여도 다시 보내지 않는다. 다시 보내면 DB가 둘 생긴다.
    pub async fn create_database(
        &self,
        parent_page_id: &str,
        title: &str,
        properties: &[NewProperty<'_>],
    ) -> Result<NotionDatabase, NotionError> {
        let body = json!({
            "parent": { "type": "page_id", "page_id": parent_page_id },
            "title": [ { "type": "text", "text": { "content": title } } ],
            "is_inline": true,
            "initial_data_source": { "properties": property_configs(properties) },
        });
        self.send(self.request(Method::POST, "v1/databases").json(&body))
            .await
    }

    pub async fn database(&self, database_id: &str) -> Result<NotionDatabase, NotionError> {
        self.send(self.request(Method::GET, &format!("v1/databases/{database_id}")))
            .await
    }

    pub async fn data_source(&self, data_source_id: &str) -> Result<DataSource, NotionError> {
        self.send(self.request(Method::GET, &format!("v1/data_sources/{data_source_id}")))
            .await
    }

    /// data source에 속성을 더하고, 고친 뒤의 스키마를 돌려준다. 보내지 않은 속성은 그대로다.
    ///
    /// 이름이 이미 있는 속성을 넘기면 Notion은 그 속성의 종류를 바꾼다. 부르는 쪽이 겹치지 않는 것만 넘긴다.
    /// 다시 보내지 않는다.
    pub async fn add_properties(
        &self,
        data_source_id: &str,
        properties: &[NewProperty<'_>],
    ) -> Result<DataSource, NotionError> {
        let body = json!({ "properties": property_configs(properties) });
        self.send(
            self.request(Method::PATCH, &format!("v1/data_sources/{data_source_id}"))
                .json(&body),
        )
        .await
    }
}
