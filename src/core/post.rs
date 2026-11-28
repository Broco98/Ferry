//! 글 읽기(속성과 본문)와 나르기 전 검사 가운데 글에 대한 것: 글이 글 DB에 있는지, 글 DB가 규격에 맞는지,
//! 소개 문구가 있고 한도 안인지. 나르기 기록(도착지마다 주소 칸, 나른 날짜)도 읽는다.
//! `preview`와 `carry`가 같이 쓴다.
//!
//! 글이 글 DB에 있는지는 페이지 parent의 data source ID로 본다. 속성은 설정의 대응표에 있는 ID로만 찾는다.

use rmcp::schemars;
use serde::Serialize;

use super::{
    Error, Ferry, Problem,
    intro::intro_problem,
    spec::{Found, Lookup, SpecProperty, find_spec_properties, mismatch},
};
use crate::{
    config::PostPropertyIds,
    notion::{self, Converted, Notion, NotionError, Parent},
};

/// 티스토리에 나르기 전이라 아직 없는 링크의 자리표시.
pub const TISTORY_LINK_PLACEHOLDER: &str = "{티스토리 나른 글 주소}";

/// Threads에 올라갈 모양.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct ThreadsPreview {
    /// Threads 본문: 소개 문구 그대로
    pub text: String,
    /// 본문에 붙을 링크. 티스토리에 이미 나른 글이면 그 주소, 아직이면 자리표시 `{티스토리 나른 글 주소}`
    pub link: String,
}

/// 글 DB의 글 하나에서 읽은 것과 걸린 것.
pub(super) struct Post {
    pub page_id: String,
    /// 제목. 티스토리 글 제목이 된다
    pub title: String,
    /// 카테고리 이름. 비어 있으면 없다('분류 없음')
    pub category: Option<String>,
    /// 태그 이름들
    pub tags: Vec<String>,
    /// 소개 문구. 글이 글 DB 밖에 있거나 소개 문구 속성이 규격과 다르면 없다
    pub intro: Option<String>,
    /// 나르기 기록: 티스토리 나른 글 주소. 아직 나르지 않았으면 없다
    pub tistory_url: Option<String>,
    /// 나르기 기록: Threads 나른 글 주소. 아직 나르지 않았으면 없다
    pub threads_url: Option<String>,
    /// 나르기 기록: 나른 날짜가 이미 적혀 있는지
    pub carried_on: bool,
    /// 나르기 기록을 적을 속성 ID(설정의 대응표). `problems`가 비어 있으면 규격 속성이 모두 이 ID로 있다
    pub ids: PostPropertyIds,
    /// 글 DB 밖, 글 DB 규격에서 걸린 것. 걸린 것이 있으면 위 나르기 기록은 믿을 수 없다
    pub problems: Vec<Problem>,
    /// 소개 문구에서 걸린 것. Threads에 나를 때만 나르기를 막는다
    pub intro_problem: Option<Problem>,
}

impl Post {
    pub fn threads_preview(&self) -> Option<ThreadsPreview> {
        Some(ThreadsPreview {
            text: self.intro.clone()?,
            link: self
                .tistory_url
                .clone()
                .unwrap_or_else(|| TISTORY_LINK_PLACEHOLDER.into()),
        })
    }
}

impl Ferry {
    /// 글 본문(블록 트리)을 읽어 IR로 바꾼다. 지원하지 않는 블록은 빠짐없이 모아 둔다.
    pub(super) async fn read_body(
        &self,
        notion: &Notion,
        page_id: &str,
    ) -> Result<Converted, Error> {
        let blocks = notion.block_tree(page_id).await.map_err(|e| match e {
            NotionError::NotFound => Error::PostNotFound,
            e => e.into(),
        })?;
        Ok(notion::to_ir(&blocks))
    }

    /// 글을 읽고 검사한다. Ferry 페이지나 글 DB가 아직 없으면 할 일을 안내하는 에러다.
    pub(super) async fn read_post(&self, notion: &Notion, page_id: &str) -> Result<Post, Error> {
        let config = self.out.config.load()?;
        if config.ferry_page_id.is_none() {
            return Err(Error::FerryPageNotSet);
        }
        let (Some(data_source_id), Some(ids)) =
            (&config.posts_data_source_id, &config.post_property_ids)
        else {
            return Err(Error::NotPrepared);
        };
        let page = notion.page(page_id).await.map_err(|e| match e {
            NotionError::NotFound => Error::PostNotFound,
            e => e.into(),
        })?;
        if !matches!(&page.parent, Parent::DataSourceId { data_source_id: id, .. } if id == data_source_id)
        {
            return Ok(Post {
                page_id: page_id.to_owned(),
                title: page.title(),
                category: None,
                tags: Vec::new(),
                intro: None,
                tistory_url: None,
                threads_url: None,
                carried_on: false,
                ids: ids.clone(),
                problems: vec![Problem::NotInPostsDb],
                intro_problem: None,
            });
        }

        // 글 DB 안의 페이지에는 그 DB의 속성이 모두 온다. 그래서 스키마를 따로 읽지 않고 페이지로 검사한다.
        let found = find_spec_properties(&page.schema(), ids, Lookup::ById);
        let problems: Vec<_> = found
            .iter()
            .filter_map(|(spec, f)| mismatch(*spec, f))
            .map(|mismatch| Problem::PostsDbMismatch { mismatch })
            .collect();
        let value = |wanted: SpecProperty| {
            found.iter().find_map(|(spec, f)| match f {
                Found::Present(id) if *spec == wanted => page.property(id),
                _ => None,
            })
        };
        let url = |wanted: SpecProperty| value(wanted).and_then(|p| p.url()).map(str::to_owned);
        let intro = value(SpecProperty::Intro).and_then(|p| p.plain_text());
        Ok(Post {
            page_id: page_id.to_owned(),
            title: value(SpecProperty::Title)
                .and_then(|p| p.plain_text())
                .unwrap_or_default(),
            category: value(SpecProperty::Category)
                .and_then(|p| p.select_name())
                .map(str::to_owned),
            tags: value(SpecProperty::Tags)
                .map(|p| {
                    p.multi_select_names()
                        .into_iter()
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            intro_problem: intro.as_deref().and_then(intro_problem),
            intro,
            tistory_url: url(SpecProperty::Tistory),
            threads_url: url(SpecProperty::Threads),
            carried_on: value(SpecProperty::CarriedOn).is_some_and(|p| p.date_start().is_some()),
            ids: ids.clone(),
            problems,
        })
    }
}
