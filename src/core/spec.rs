//! 규격: Ferry가 기대하는 글 DB의 모양. `docs/notion-spec.md`가 이것의 설명이다.
//!
//! 글 DB의 속성은 이름이 아니라 ID로 찾는다. ID는 설정 파일의 대응표([`PostPropertyIds`])에 있다.
//! 대응표가 아직 없을 때(처음 만들 때, 다른 컴퓨터에서 처음 맞출 때)만 규격의 이름과 종류로 맞춘다.
//! 규격 표에 없는 속성은 보지 않는다.

use std::fmt;

use rmcp::schemars;
use serde::Serialize;

use crate::{
    config::PostPropertyIds,
    notion::{NewProperty, PropertySchema},
};

/// 글 DB의 제목. 새로 만들 때만 쓴다.
pub(crate) const POSTS_DB_TITLE: &str = "글";

/// 준비 결과에서 글 DB 자체를 가리키는 이름.
pub(crate) const POSTS_DB: &str = "글 DB";

/// 규격의 일곱 속성.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpecProperty {
    Title,
    Intro,
    Category,
    Tags,
    Tistory,
    Threads,
    CarriedOn,
}

impl SpecProperty {
    pub const ALL: [Self; 7] = [
        Self::Title,
        Self::Intro,
        Self::Category,
        Self::Tags,
        Self::Tistory,
        Self::Threads,
        Self::CarriedOn,
    ];

    /// 규격 이름. 새로 만들 때와 처음 맞출 때 쓴다.
    pub fn name(self) -> &'static str {
        match self {
            Self::Title => "제목",
            Self::Intro => "소개 문구",
            Self::Category => "카테고리",
            Self::Tags => "태그",
            Self::Tistory => "티스토리",
            Self::Threads => "Threads",
            Self::CarriedOn => "나른 날짜",
        }
    }

    /// Notion 종류
    pub fn kind(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Intro => "rich_text",
            Self::Category => "select",
            Self::Tags => "multi_select",
            Self::Tistory | Self::Threads => "url",
            Self::CarriedOn => "date",
        }
    }

    /// 글 DB를 만들거나 속성을 더할 때 보낼 모양: 규격 이름과 종류.
    pub fn new_property(self) -> NewProperty<'static> {
        NewProperty {
            name: self.name(),
            kind: self.kind(),
        }
    }

    /// 대응표에서 이 속성의 ID.
    pub fn id_in(self, ids: &PostPropertyIds) -> Option<&str> {
        self.slot(ids).as_deref()
    }

    pub fn set_in(self, ids: &mut PostPropertyIds, id: String) {
        *self.slot_mut(ids) = Some(id);
    }

    fn slot(self, ids: &PostPropertyIds) -> &Option<String> {
        match self {
            Self::Title => &ids.title,
            Self::Intro => &ids.intro,
            Self::Category => &ids.category,
            Self::Tags => &ids.tags,
            Self::Tistory => &ids.tistory,
            Self::Threads => &ids.threads,
            Self::CarriedOn => &ids.carried_on,
        }
    }

    fn slot_mut(self, ids: &mut PostPropertyIds) -> &mut Option<String> {
        match self {
            Self::Title => &mut ids.title,
            Self::Intro => &mut ids.intro,
            Self::Category => &mut ids.category,
            Self::Tags => &mut ids.tags,
            Self::Tistory => &mut ids.tistory,
            Self::Threads => &mut ids.threads,
            Self::CarriedOn => &mut ids.carried_on,
        }
    }
}

/// 글 DB의 규격 속성 하나가 규격과 다른 것.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SpecMismatch {
    /// 규격 속성이 글 DB에 없다. 지워졌거나, 처음 맞출 때 같은 이름의 속성을 찾지 못했다
    Missing {
        /// 규격 속성 이름(예: `나른 날짜`)
        property: String,
        /// 규격의 Notion 종류(예: `date`)
        expected_type: String,
    },
    /// 규격 속성의 종류가 다르다
    WrongType {
        /// 규격 속성 이름
        property: String,
        /// 글 DB에 있는 그 속성의 지금 이름
        name: String,
        /// 규격의 Notion 종류
        expected_type: String,
        /// 글 DB에 있는 그 속성의 지금 종류
        found_type: String,
    },
}

impl fmt::Display for SpecMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing {
                property,
                expected_type,
            } => write!(f, "'{property}'({}) 속성이 없다", kind_label(expected_type)),
            Self::WrongType {
                property,
                name,
                expected_type,
                found_type,
            } => write!(
                f,
                "'{name}' 속성이 {}이다(규격 '{property}'은 {}여야 한다)",
                kind_label(found_type),
                kind_label(expected_type)
            ),
        }
    }
}

/// Notion 앱에서 보이는 종류 이름.
fn kind_label(kind: &str) -> &str {
    match kind {
        "title" => "제목",
        "rich_text" => "텍스트",
        "select" => "선택",
        "multi_select" => "다중 선택",
        "url" => "URL",
        "date" => "날짜",
        other => other,
    }
}

/// 규격 속성 하나를 글 DB에서 찾은 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Found {
    /// 규격대로 있다. 그 속성의 ID
    Present(String),
    /// 대응표에 없고 같은 이름의 속성도 없다. 겹치지 않으니 더할 수 있다
    Absent,
    /// 대응표의 ID가 글 DB에 없다. 지워졌다
    Deleted,
    /// 종류가 다르다
    WrongType { name: String, found_type: String },
}

/// 글 DB를 어떻게 볼지.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lookup {
    /// 대응표의 ID로만 찾는다(미리보기, 나르기).
    ById,
    /// 대응표의 ID로 찾고, 대응표에 없거나 ID가 사라진 속성은 규격의 이름과 종류로 한 번 맞춘다(준비, 연결).
    ByIdThenName,
}

/// 규격 일곱 속성을 글 DB의 속성들(`schema`)에서 찾는다.
pub(crate) fn find_spec_properties(
    schema: &[PropertySchema],
    ids: &PostPropertyIds,
    lookup: Lookup,
) -> Vec<(SpecProperty, Found)> {
    SpecProperty::ALL
        .into_iter()
        .map(|spec| (spec, find_one(spec, schema, ids, lookup)))
        .collect()
}

fn find_one(
    spec: SpecProperty,
    schema: &[PropertySchema],
    ids: &PostPropertyIds,
    lookup: Lookup,
) -> Found {
    let stored = spec.id_in(ids);
    if let Some(id) = stored
        && let Some(p) = schema.iter().find(|p| p.id == id)
    {
        return check_kind(spec, p);
    }
    if lookup == Lookup::ById {
        return if stored.is_some() {
            Found::Deleted
        } else {
            Found::Absent
        };
    }
    // 제목 속성은 DB마다 하나이고 이름과 상관없이 맞출 수 있다.
    let by_name = if spec == SpecProperty::Title {
        schema.iter().find(|p| p.kind == spec.kind())
    } else {
        // Notion이 이름을 대소문자 구분 없이 겹친다고 볼 수 있어서, 겹침은 넉넉하게 본다.
        schema
            .iter()
            .find(|p| p.name.to_lowercase() == spec.name().to_lowercase())
    };
    match (by_name, stored) {
        (Some(p), _) if p.kind == spec.kind() => Found::Present(p.id.clone()),
        // 지워진 속성은 다시 만들지 않는다. 같은 이름과 종류로 손수 되살린 것만 받아들인다.
        (_, Some(_)) => Found::Deleted,
        (Some(p), None) => check_kind(spec, p),
        (None, None) => Found::Absent,
    }
}

fn check_kind(spec: SpecProperty, p: &PropertySchema) -> Found {
    if p.kind == spec.kind() {
        Found::Present(p.id.clone())
    } else {
        Found::WrongType {
            name: p.name.clone(),
            found_type: p.kind.clone(),
        }
    }
}

/// 찾은 결과([`find_spec_properties`]) 가운데 규격과 다른 것을 모두. 비어 있으면 규격대로다.
pub(crate) fn mismatches(found: &[(SpecProperty, Found)]) -> Vec<SpecMismatch> {
    found
        .iter()
        .filter_map(|(spec, found)| mismatch(*spec, found))
        .collect()
}

/// 규격과 다른 것으로 알릴 것. 규격대로 있으면 `None`이다.
/// `Absent`도 알린다. 더할 수 있는지는 부르는 쪽이 정한다.
pub(crate) fn mismatch(spec: SpecProperty, found: &Found) -> Option<SpecMismatch> {
    match found {
        Found::Present(_) => None,
        Found::Absent | Found::Deleted => Some(SpecMismatch::Missing {
            property: spec.name().into(),
            expected_type: spec.kind().into(),
        }),
        Found::WrongType { name, found_type } => Some(SpecMismatch::WrongType {
            property: spec.name().into(),
            name: name.clone(),
            expected_type: spec.kind().into(),
            found_type: found_type.clone(),
        }),
    }
}
