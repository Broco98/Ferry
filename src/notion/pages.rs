//! 페이지 읽기 `GET /v1/pages/{page_id}`와 속성 쓰기 `PATCH /v1/pages/{page_id}`.
//!
//! 페이지의 `properties`는 '속성 이름 → 값' 맵이다. 값마다 속성 ID와 종류가 함께 온다.
//! Ferry는 속성을 이름이 아니라 ID로 찾으므로, 여기서 이름·ID·종류·값을 한 줄씩 펼쳐 둔다.
//! 쓸 때도 속성 ID를 키로 쓴다.

use chrono::NaiveDate;
use reqwest::Method;
use serde::{Deserialize, de::IgnoredAny};
use serde_json::{Map, Value, json};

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
    pub kind: PropertyKind,
}

/// Notion 속성 종류. Ferry가 다루는 것만 이름을 붙이고, 나머지는 Notion이 준 이름 그대로 둔다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyKind {
    Title,
    RichText,
    Select,
    MultiSelect,
    Url,
    Date,
    /// 그 밖의 종류(예: `number`, `checkbox`)
    Other(String),
}

impl PropertyKind {
    /// Notion API가 쓰는 이름(예: `rich_text`)
    pub fn as_str(&self) -> &str {
        match self {
            Self::Title => "title",
            Self::RichText => "rich_text",
            Self::Select => "select",
            Self::MultiSelect => "multi_select",
            Self::Url => "url",
            Self::Date => "date",
            Self::Other(name) => name,
        }
    }

    /// Notion 앱에서 보이는 이름(예: `텍스트`). 이름을 붙이지 않은 종류는 API 이름 그대로다.
    pub fn label(&self) -> &str {
        match self {
            Self::Title => "제목",
            Self::RichText => "텍스트",
            Self::Select => "선택",
            Self::MultiSelect => "다중 선택",
            Self::Url => "URL",
            Self::Date => "날짜",
            Self::Other(name) => name,
        }
    }
}

impl From<&str> for PropertyKind {
    fn from(name: &str) -> Self {
        match name {
            "title" => Self::Title,
            "rich_text" => Self::RichText,
            "select" => Self::Select,
            "multi_select" => Self::MultiSelect,
            "url" => Self::Url,
            "date" => Self::Date,
            other => Self::Other(other.to_owned()),
        }
    }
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
        if !matches!(
            self.schema.kind,
            PropertyKind::Title | PropertyKind::RichText
        ) {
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
        (self.schema.kind == PropertyKind::Url)
            .then(|| self.value.as_str())
            .flatten()
    }

    /// 선택 속성에서 고른 것의 이름. 비어 있거나 다른 종류면 `None`이다.
    pub fn select_name(&self) -> Option<&str> {
        (self.schema.kind == PropertyKind::Select)
            .then(|| self.value.get("name")?.as_str())
            .flatten()
    }

    /// 다중 선택 속성에서 고른 것들의 이름(고른 순서). 비어 있거나 다른 종류면 빈 목록이다.
    pub fn multi_select_names(&self) -> Vec<&str> {
        if self.schema.kind != PropertyKind::MultiSelect {
            return Vec::new();
        }
        self.value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|option| option.get("name")?.as_str())
            .collect()
    }

    /// 날짜 속성의 시작 날짜(`2026-11-28` 또는 시각이 붙은 꼴). 비어 있거나 다른 종류면 `None`이다.
    pub fn date_start(&self) -> Option<&str> {
        (self.schema.kind == PropertyKind::Date)
            .then(|| self.value.get("start")?.as_str())
            .flatten()
    }
}

/// 페이지 속성에 쓸 값.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyValue {
    Url(String),
    /// 날짜만 쓴다. 시각과 시간대는 넣지 않는다
    Date(NaiveDate),
}

impl PropertyValue {
    fn to_json(&self) -> Value {
        match self {
            Self::Url(url) => json!({ "url": url }),
            Self::Date(date) => json!({ "date": { "start": date.format("%Y-%m-%d").to_string() } }),
        }
    }
}

impl NotionPage {
    /// 제목 속성의 글자. 제목 속성은 페이지마다 하나다.
    pub fn title(&self) -> String {
        self.properties
            .iter()
            .find(|p| p.schema.kind == PropertyKind::Title)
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
                        kind: PropertyKind::from(p.kind.as_str()),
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

    /// `PATCH /v1/pages/{page_id}`: 속성 여럿을 한 요청에 쓴다. 키는 속성 이름이 아니라 ID다
    /// (받은 그대로 쓰고 다시 인코딩하지 않는다). 보내지 않은 속성은 그대로 남는다.
    pub async fn set_properties(
        &self,
        page_id: &str,
        values: &[(&str, PropertyValue)],
    ) -> Result<(), NotionError> {
        let properties: Map<String, Value> = values
            .iter()
            .map(|(id, value)| ((*id).to_owned(), value.to_json()))
            .collect();
        let request = self
            .request(Method::PATCH, &format!("v1/pages/{page_id}"))
            .json(&json!({ "properties": properties }));
        self.send::<IgnoredAny>(request).await.map(|_| ())
    }
}
