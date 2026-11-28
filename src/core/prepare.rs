//! `prepare()`: Ferry 페이지 안에 글 DB를 규격대로 만들거나 맞춘다.
//!
//! 여러 번 불러도 안전하다.
//! - 글 DB가 없으면 규격 일곱 속성으로 만든다. 만들기 요청은 응답이 이상해도 다시 보내지 않는다.
//! - 글 DB가 있으면 없는 속성만 더한다. 규격 이름을 이미 다른 속성이 쓰고 있으면 더하지 않는다
//!   (같은 이름을 보내면 Notion이 그 속성의 종류를 바꾼다).
//! - 지워졌거나 종류가 바뀐 속성은 고치지 않고 알리기만 한다.
//!
//! 글 DB ID와 속성 ID 대응표는 설정 파일에 둔다.
//!
//! 도구가 돌 때이므로 Threads 토큰 갱신 규칙도 돈다. 준비는 Threads가 필요 없으니 갱신하지 못해도 막지 않는다.

use rmcp::schemars;
use serde::Serialize;

use super::{
    Error, Ferry,
    posts_db::{self, PostsDb},
    spec::{Found, POSTS_DB, POSTS_DB_TITLE, SpecMismatch, SpecProperty, mismatch},
};
use crate::{
    config::Config,
    notion::{NewProperty, Notion, NotionError},
};

#[derive(Debug, Clone, Default, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Prepared {
    /// 이번에 만든 것. 글 DB를 새로 만들었으면 맨 앞에 `글 DB`가 오고, 뒤는 규격 속성 이름이다.
    pub created: Vec<String>,
    /// 이미 있어서 그대로 둔 것. 이름을 바꾼 속성도 규격 이름으로 나온다.
    pub kept: Vec<String>,
    /// 규격과 달라서 고치지 않고 알리기만 한 것. broco가 Notion에서 고친다.
    pub mismatched: Vec<SpecMismatch>,
}

impl Ferry {
    pub async fn prepare(&self) -> Result<Prepared, Error> {
        self.renew_threads_token_if_due().await;
        let notion = self.notion()?;
        let mut config = self.out.config.load()?;
        let ferry_page_id = config.ferry_page_id.clone().ok_or(Error::FerryPageNotSet)?;

        let existing = match posts_db::stored(&notion, &config).await? {
            Some(db) => Some(db),
            None => posts_db::in_ferry_page(&notion, &ferry_page_id).await?,
        };
        let mut prepared = Prepared::default();
        let (db, fresh) = match existing {
            Some(db) => {
                prepared.kept.push(POSTS_DB.into());
                (db, false)
            }
            None => {
                let db = self
                    .create_posts_db(&notion, &ferry_page_id, &mut config)
                    .await?;
                prepared.created.push(POSTS_DB.into());
                (db, true)
            }
        };

        let matched = posts_db::match_spec(&db, &db.stored_ids(&config));
        let mut ids = matched.ids;
        let mut absent = Vec::new();
        for (spec, found) in &matched.found {
            match found {
                Found::Present(_) if fresh => prepared.created.push(spec.name().into()),
                Found::Present(_) => prepared.kept.push(spec.name().into()),
                Found::Absent => absent.push(*spec),
                other => prepared.mismatched.extend(mismatch(*spec, other)),
            }
        }

        if !absent.is_empty() {
            let new: Vec<_> = absent
                .iter()
                .map(|spec| NewProperty {
                    name: spec.name(),
                    kind: spec.kind(),
                })
                .collect();
            // 실패해도 다시 보내지 않는다. 다시 부르면 스키마를 다시 읽고 없는 것만 더한다.
            let schema = notion.add_properties(&db.data_source.id, &new).await?;
            for spec in absent {
                let added = schema
                    .properties
                    .iter()
                    .find(|p| p.name == spec.name() && p.kind == spec.kind());
                match added {
                    Some(p) => {
                        spec.set_in(&mut ids, p.id.clone());
                        prepared.created.push(spec.name().into());
                    }
                    None => prepared.mismatched.extend(mismatch(spec, &Found::Absent)),
                }
            }
        }

        db.write_to(&mut config, ids);
        self.out.config.save(&config)?;
        Ok(prepared)
    }

    /// Ferry 페이지 안에 글 DB를 만든다. 만들자마자 글 DB ID를 설정에 적어 둔다.
    /// 그러면 뒤의 읽기가 실패해도 다음 `prepare`가 이 글 DB를 이어서 맞춘다.
    async fn create_posts_db(
        &self,
        notion: &Notion,
        ferry_page_id: &str,
        config: &mut Config,
    ) -> Result<PostsDb, Error> {
        let properties: Vec<_> = SpecProperty::ALL
            .into_iter()
            .map(|spec| NewProperty {
                name: spec.name(),
                kind: spec.kind(),
            })
            .collect();
        let database = notion
            .create_database(ferry_page_id, POSTS_DB_TITLE, &properties)
            .await
            .map_err(|e| match e {
                NotionError::NotFound => Error::FerryPageNotFound,
                e @ (NotionError::Timeout | NotionError::Network(_) | NotionError::Decode(_)) => {
                    Error::PostsDbMayHaveBeenCreated(e)
                }
                e @ NotionError::Api { status, .. } if status >= 500 => {
                    Error::PostsDbMayHaveBeenCreated(e)
                }
                e => e.into(),
            })?;
        // 만들기 응답은 `{object, id}`만 있는 부분 응답일 수 있다. 그러면 다시 읽는다.
        let database = if database.data_source_ids.is_empty() {
            notion.database(&database.id).await?
        } else {
            database
        };
        let Some(data_source_id) = database.data_source_ids.first().cloned() else {
            return Err(NotionError::Decode("새 글 DB에 data source가 없다".into()).into());
        };
        posts_db::forget_posts_db(config);
        config.posts_database_id = Some(database.id.clone());
        config.posts_data_source_id = Some(data_source_id.clone());
        self.out.config.save(config)?;

        let data_source = notion.data_source(&data_source_id).await?;
        Ok(PostsDb {
            database_id: database.id,
            data_source,
        })
    }
}
