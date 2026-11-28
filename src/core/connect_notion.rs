//! Notion 연결: 터미널에서 받은 연동 토큰을 Notion에 확인하고, 이 컴퓨터의 키체인에 넣는다.
//! 토큰은 채팅을 거치지 않는다(MCP 도구로는 받지 않는다).
//!
//! 그다음 연동에 공유된 최상위 페이지를 Ferry 페이지로 삼는다. 그런 페이지가 없거나 여럿이면
//! 링크를 물어 [`Ferry::connect_ferry_page`]로 넘긴다. Ferry 페이지 안에 글 DB가 이미 있으면
//! (다른 컴퓨터를 연결할 때) 규격의 이름과 종류로 속성 ID를 한 번 맞춰 설정 파일에 둔다.

use super::{
    Error, Ferry,
    posts_db::{self, forget_posts_db},
    spec::mismatch,
};
use crate::{
    config::PostPropertyIds,
    notion::{Notion, NotionError, NotionPage, link},
    secrets::SecretKey,
};

#[derive(Debug)]
pub struct NotionConnection {
    /// 연동이 속한 워크스페이스 이름
    pub workspace_name: String,
    pub ferry_page: FerryPageLookup,
}

/// 연동에 공유된 최상위 페이지로 Ferry 페이지를 찾은 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FerryPageLookup {
    Found(ChosenFerryPage),
    /// 연동에 공유된 최상위 페이지가 없다. 방금 공유했다면 Notion 검색에 늦게 잡힐 수 있다.
    NoneShared,
    /// 연동에 공유된 최상위 페이지가 여럿이다. 그 페이지들의 제목
    Several(Vec<String>),
}

/// Ferry 페이지로 정한 페이지와 그 안의 글 DB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenFerryPage {
    /// Ferry 페이지 제목
    pub title: String,
    pub posts_db: PostsDbLookup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostsDbLookup {
    /// Ferry 페이지 안에 글 DB가 아직 없다. `prepare`가 만든다.
    NotYet,
    /// 이미 있는 글 DB를 찾아 속성 ID를 맞췄다(이 컴퓨터에서 이미 맞춰 둔 것은 그대로 쓴다).
    Found,
}

impl Ferry {
    pub async fn connect_notion(&self, token: &str) -> Result<NotionConnection, Error> {
        let token = token.trim();
        if token.is_empty() {
            return Err(Error::EmptyNotionToken);
        }
        let notion = self.notion_with(token);
        let me = notion.me().await.map_err(|e| match e {
            NotionError::Unauthorized => Error::InvalidNotionToken,
            e => e.into(),
        })?;
        self.out.secrets.set(SecretKey::NotionToken, token)?;

        let pages = notion.shared_top_level_pages().await?;
        let ferry_page = match pages.as_slice() {
            [page] => FerryPageLookup::Found(self.use_ferry_page(&notion, page).await?),
            [] => FerryPageLookup::NoneShared,
            several => FerryPageLookup::Several(several.iter().map(NotionPage::title).collect()),
        };
        Ok(NotionConnection {
            workspace_name: me.bot.workspace_name.unwrap_or_default(),
            ferry_page,
        })
    }

    /// broco가 준 링크의 페이지를 Ferry 페이지로 삼는다. 연동에 공유된 최상위 페이지가 없거나 여럿일 때 쓴다.
    pub async fn connect_ferry_page(
        &self,
        ferry_page_link: &str,
    ) -> Result<ChosenFerryPage, Error> {
        let page_id = link::page_id(ferry_page_link)
            .map_err(|_| Error::NotAFerryPageLink(ferry_page_link.trim().to_owned()))?;
        let notion = self.notion()?;
        let page = notion.page(&page_id).await.map_err(|e| match e {
            NotionError::NotFound => Error::FerryPageNotFound,
            e => e.into(),
        })?;
        self.use_ferry_page(&notion, &page).await
    }

    /// Ferry 페이지를 설정에 두고, 그 안의 글 DB를 찾아 속성 ID를 맞춘다.
    /// 맞추지 못한 속성이 있으면 글 DB는 설정에 두지 않고 알려 준다.
    async fn use_ferry_page(
        &self,
        notion: &Notion,
        page: &NotionPage,
    ) -> Result<ChosenFerryPage, Error> {
        let mut config = self.out.config.load()?;
        if config.ferry_page_id.as_deref() != Some(page.id.as_str()) {
            config.ferry_page_id = Some(page.id.clone());
            forget_posts_db(&mut config);
        }
        self.out.config.save(&config)?;

        let posts_db = match posts_db::in_ferry_page(notion, &page.id).await? {
            None => {
                forget_posts_db(&mut config);
                PostsDbLookup::NotYet
            }
            // 이 컴퓨터에서 이미 맞춰 둔 글 DB다. 이름이 바뀌었어도 ID로 찾으므로 다시 맞추지 않는다.
            Some(db) if db.stored_ids(&config) != PostPropertyIds::default() => {
                let ids = db.stored_ids(&config);
                db.write_to(&mut config, ids);
                PostsDbLookup::Found
            }
            // 처음 보는 글 DB다(다른 컴퓨터). 규격의 이름과 종류로 한 번 맞춘다.
            Some(db) => {
                let matched = posts_db::match_spec(&db, &PostPropertyIds::default());
                let misses: Vec<_> = matched
                    .found
                    .iter()
                    .filter_map(|(spec, found)| mismatch(*spec, found))
                    .collect();
                if !misses.is_empty() {
                    forget_posts_db(&mut config);
                    self.out.config.save(&config)?;
                    return Err(Error::PostsDbUnmatched(misses));
                }
                db.write_to(&mut config, matched.ids);
                PostsDbLookup::Found
            }
        };
        self.out.config.save(&config)?;
        Ok(ChosenFerryPage {
            title: page.title(),
            posts_db,
        })
    }
}
