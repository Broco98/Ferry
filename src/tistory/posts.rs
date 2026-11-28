//! 글: 같은 제목의 글 찾기(`GET /manage/posts.json`)와 글 만들기(`POST /manage/post.json`).
//!
//! 공식 문서가 없다. 요청·응답 모양은 `docs/research/tistory-automation.md` §2.2·§2.4·§3.3과 그 출처
//! (kim-se-hee/tistory-mcp `docs/api.md` §3.2·§4, jangsejong/tistory-mcp `client.py`)를 따른다.
//!
//! - 글 목록은 비공개 글까지 모두 준다(`visibility=all`). 검색은 제목에 검색어가 든 글을 주므로 제목이 같은 것만 고른다.
//! - 글 만들기는 언제나 새 글을 만든다. 다시 보내면 글이 하나 더 생기므로 어떤 경우에도 다시 보내지 않는다.

use std::collections::HashSet;

use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{AttachedImage, CategoryId, Tistory, TistoryError, client::is_login_page};

/// 글 목록을 넘겨 볼 가장 많은 쪽 수. 제목 검색이라 보통 첫 쪽에서 끝난다.
const MAX_PAGES: u32 = 20;

/// 글의 공개 여부.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// 나만 본다
    Private,
    /// 누구나 본다
    Public,
}

impl Visibility {
    fn code(self) -> u8 {
        match self {
            Self::Private => 0,
            Self::Public => 20,
        }
    }
}

/// 새로 만들 글. 글 주소(slug)와 대표 이미지는 티스토리 기본값을 따른다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPost {
    pub title: String,
    /// 본문 HTML(티스토리 에디터 마크업)
    pub content: String,
    pub category: CategoryId,
    pub tags: Vec<String>,
    pub visibility: Visibility,
    /// 본문에 넣은 그림 차례대로. 글 만들기의 `attachments`를 이 그림들의 참조로 채운다. 본문 자리표시자 안의 참조와
    /// 글자 하나까지 같아야 그림이 글에 붙는다. 빠뜨리면 당장은 보여도 나중에 깨진다.
    pub images: Vec<AttachedImage>,
}

/// 블로그에 이미 있는 글.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingPost {
    /// 글 주소. 응답에 없으면 없다
    pub url: Option<String>,
}

#[derive(Deserialize)]
struct PostList {
    #[serde(default)]
    items: Vec<ListedPost>,
}

#[derive(Deserialize)]
struct ListedPost {
    #[serde(default)]
    id: Value,
    #[serde(default)]
    title: String,
    #[serde(default)]
    permalink: Option<String>,
}

#[derive(Deserialize)]
struct Created {
    #[serde(default, rename = "entryUrl")]
    entry_url: Option<String>,
}

impl Tistory {
    /// 제목이 `title`과 같은 글(비공개 글 포함). 앞뒤 공백은 보지 않는다.
    pub async fn find_post_titled(
        &self,
        blog: &str,
        title: &str,
    ) -> Result<Option<ExistingPost>, TistoryError> {
        let wanted = title.trim();
        let mut seen = HashSet::new();
        for page in 1..=MAX_PAGES {
            let request = self.blog(Method::GET, blog, "manage/posts.json")?.query(&[
                ("category", "-3"),
                ("page", &page.to_string()),
                ("searchKeyword", wanted),
                ("searchType", "title"),
                ("visibility", "all"),
            ]);
            let list: PostList = self.send(request).await?;
            if let Some(post) = list.items.iter().find(|p| p.title.trim() == wanted) {
                return Ok(Some(ExistingPost {
                    url: post.permalink.clone().filter(|u| !u.is_empty()),
                }));
            }
            // 빈 쪽이거나, 쪽을 넘겨도 같은 글만 오면 끝이다.
            let new = list
                .items
                .into_iter()
                .filter(|p| seen.insert(p.id.to_string()))
                .count();
            if new == 0 {
                break;
            }
        }
        Ok(None)
    }

    /// 글을 만들고 그 글의 주소를 돌려준다. 응답이 없거나 이상해도 다시 보내지 않는다.
    /// 받은 주소가 이 블로그의 주소가 아니면 [`TistoryError::BadEntryUrl`]이다(글은 생겼을 수 있다).
    pub async fn create_post(&self, blog: &str, post: &NewPost) -> Result<String, TistoryError> {
        let body = json!({
            "id": "0",
            "title": post.title,
            "content": post.content,
            "slogan": "",
            "visibility": post.visibility.code(),
            "category": post.category.0,
            "tag": post.tags.join(","),
            "published": 1,
            "password": "",
            "type": "post",
            "attachments": post.images.iter().map(|i| i.reference.as_str()).collect::<Vec<_>>(),
            "uselessMarginForEntry": 1,
            "cclCommercial": 0,
            "cclDerive": 0,
            "recaptchaValue": "",
            "draftSequence": null,
            "totalWritingTimeMs": 0,
        });
        let request = self
            .blog(Method::POST, blog, "manage/post.json")?
            .json(&body);
        let created: Created = self.send(request).await?;
        let Some(url) = created.entry_url.filter(|u| !u.trim().is_empty()) else {
            return Err(TistoryError::BadEntryUrl("주소 없음".into()));
        };
        let base = self.blog_base(blog)?;
        let in_blog = url
            .strip_prefix(base.as_str())
            .is_some_and(|rest| !rest.is_empty());
        if !in_blog || is_login_page(&url) {
            return Err(TistoryError::BadEntryUrl(url));
        }
        Ok(url)
    }
}
