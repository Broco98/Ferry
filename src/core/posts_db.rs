//! 글 DB 찾기. 연결(`connect_notion`)과 준비(`prepare`)가 같이 쓴다.
//!
//! 설정 파일에 둔 글 DB를 먼저 보고, 없으면 Ferry 페이지 안에서 찾는다.
//! Ferry 페이지 안의 글 DB는 `child_database` 블록으로 보이고, 그 블록 ID가 database ID다.

use super::{
    Error,
    spec::{Found, Lookup, SpecProperty, find_spec_properties},
};
use crate::{
    config::{Config, PostPropertyIds},
    notion::{DataSource, Notion, NotionError},
};

/// Notion에서 찾은 글 DB.
pub(super) struct PostsDb {
    pub database_id: String,
    pub data_source: DataSource,
}

impl PostsDb {
    /// 이 글 DB를 설정에 적는다. 속성 ID 대응표는 `ids`로 바꾼다.
    pub fn write_to(&self, config: &mut Config, ids: PostPropertyIds) {
        config.posts_database_id = Some(self.database_id.clone());
        config.posts_data_source_id = Some(self.data_source.id.clone());
        config.post_property_ids = Some(ids);
    }

    /// 설정에 둔 속성 ID 대응표. 설정의 글 DB가 이 글 DB가 아니면 빈 대응표다.
    pub fn stored_ids(&self, config: &Config) -> PostPropertyIds {
        if config.posts_data_source_id.as_deref() == Some(self.data_source.id.as_str()) {
            config.post_property_ids.clone().unwrap_or_default()
        } else {
            PostPropertyIds::default()
        }
    }
}

/// 설정에서 글 DB를 지운다(Ferry 페이지가 바뀌었거나, 글 DB를 찾지 못했을 때).
pub(super) fn forget_posts_db(config: &mut Config) {
    config.posts_database_id = None;
    config.posts_data_source_id = None;
    config.post_property_ids = None;
}

/// 설정에 둔 글 DB를 Notion에서 읽는다. 설정에 없거나, Notion에서 찾지 못하거나, 휴지통에 들었으면 `None`이다.
pub(super) async fn stored(notion: &Notion, config: &Config) -> Result<Option<PostsDb>, Error> {
    let (Some(database_id), Some(data_source_id)) =
        (&config.posts_database_id, &config.posts_data_source_id)
    else {
        return Ok(None);
    };
    match notion.data_source(data_source_id).await {
        Ok(data_source) if data_source.in_trash => Ok(None),
        Ok(data_source) => Ok(Some(PostsDb {
            database_id: database_id.clone(),
            data_source,
        })),
        Err(NotionError::NotFound) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Ferry 페이지 안의 글 DB. Ferry 페이지에는 글 DB만 둔다.
pub(super) async fn in_ferry_page(
    notion: &Notion,
    ferry_page_id: &str,
) -> Result<Option<PostsDb>, Error> {
    let blocks = notion
        .block_children(ferry_page_id)
        .await
        .map_err(|e| match e {
            NotionError::NotFound => Error::FerryPageNotFound,
            e => e.into(),
        })?;
    let databases: Vec<_> = blocks
        .iter()
        .filter(|b| b.kind == "child_database")
        .collect();
    let block = match databases.as_slice() {
        [] => return Ok(None),
        [one] => one,
        _ => return Err(Error::SeveralDatabasesInFerryPage),
    };
    let database = notion.database(&block.id).await?;
    // data source가 여럿이면 database와 함께 만들어진 첫 번째를 글 DB로 본다.
    let Some(data_source_id) = database.data_source_ids.first() else {
        return Err(NotionError::Decode("글 DB에 data source가 없다".into()).into());
    };
    let data_source = notion.data_source(data_source_id).await?;
    Ok(Some(PostsDb {
        database_id: database.id,
        data_source,
    }))
}

/// 규격 속성을 찾은 결과와, 찾은 ID로 고친 대응표.
pub(super) struct Matched {
    pub ids: PostPropertyIds,
    pub found: Vec<(SpecProperty, Found)>,
}

/// 대응표의 ID로 찾고, 대응표에 없거나 ID가 사라진 속성은 규격의 이름과 종류로 맞춘다.
pub(super) fn match_spec(posts_db: &PostsDb, stored: &PostPropertyIds) -> Matched {
    let found = find_spec_properties(
        &posts_db.data_source.properties,
        stored,
        Lookup::ByIdThenName,
    );
    let mut ids = stored.clone();
    for (spec, f) in &found {
        if let Found::Present(id) = f {
            spec.set_in(&mut ids, id.clone());
        }
    }
    Matched { ids, found }
}
