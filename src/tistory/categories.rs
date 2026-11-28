//! 카테고리 목록: `GET https://{blog}.tistory.com/manage/category.json`.
//!
//! 공식 문서가 없다. 응답의 카테고리 트리는 `categories` 배열이고, 노드마다 정수 `id`, 이름 `name`,
//! 하위 카테고리 `children`가 있다(그 밖에 `label`, `priority`, `entries`, `visibility` 등). 출처는
//! kim-se-hee/tistory-mcp의 실측 문서 `docs/api.md` §3.3·§3.6.1과 `src/tistory/api.ts` `CategoryGetResponse`,
//! jangsejong/tistory-mcp `server.py` `_flatten_categories`(이름은 `name`으로 읽는다)다.
//! 카테고리 ID `0`은 '분류 없음'이다(카테고리를 고르지 않은 글이다. 숨김이 아니다).

use reqwest::Method;
use serde::Deserialize;
use serde_json::Value;

use super::{Tistory, TistoryError};

/// 티스토리 카테고리 ID. 글을 만들 때 넣는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryId(pub(super) u64);

impl CategoryId {
    /// '분류 없음'
    pub const UNCATEGORIZED: Self = Self(0);
}

#[derive(Deserialize)]
struct CategoryList {
    /// 키가 없으면 응답 모양이 바뀐 것이다. 빈 목록으로 읽지 않는다.
    categories: Vec<RawCategory>,
}

#[derive(Deserialize)]
struct RawCategory {
    /// 정수다. 글 목록 응답처럼 문자열로 와도 읽는다.
    id: Value,
    #[serde(default)]
    name: String,
    #[serde(default)]
    children: Vec<RawCategory>,
}

impl Tistory {
    /// 카테고리 이름의 ID. 이름이 없으면 '분류 없음'이고 티스토리에 묻지 않는다.
    /// 블로그에 그 이름의 카테고리가 없으면 `None`이다. 하위 카테고리까지 찾고, 이름이 같은 것이 여럿이면
    /// 트리 순서로 첫 번째다.
    pub async fn category_id(
        &self,
        blog: &str,
        name: Option<&str>,
    ) -> Result<Option<CategoryId>, TistoryError> {
        let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) else {
            return Ok(Some(CategoryId::UNCATEGORIZED));
        };
        let list: CategoryList = self
            .send(self.blog(Method::GET, blog, "manage/category.json")?)
            .await?;
        find(&list.categories, name)
    }
}

fn find(tree: &[RawCategory], name: &str) -> Result<Option<CategoryId>, TistoryError> {
    for node in tree {
        if node.name.trim() == name {
            return id(&node.id).map(Some);
        }
        if let Some(found) = find(&node.children, name)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn id(value: &Value) -> Result<CategoryId, TistoryError> {
    let id = match value {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    };
    id.map(CategoryId)
        .ok_or_else(|| TistoryError::Decode(format!("카테고리 ID가 정수가 아니다: {value}")))
}
