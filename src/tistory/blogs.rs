//! 내 블로그 목록: `GET https://www.tistory.com/legacy/member/blog/api/myBlogs`.
//!
//! 공식 문서가 없다. 응답에서 오픈소스 두 곳(viruagent-cli `initBlog`, mcp-tistory `parseBlogs`)이
//! 읽는 것만 읽는다: `{ "data": [ { "name", "title", "defaultBlog" } ] }`.
//! 주소로 쓸 수 없는 이름의 블로그는 버린다.

use reqwest::Method;
use serde::Deserialize;

use super::{Tistory, TistoryError, client::is_blog_name};

/// 로그인한 계정의 블로그 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blog {
    /// 블로그 이름(`{이름}.tistory.com`)
    pub name: String,
    /// 블로그 제목. 응답에 없으면 이름과 같다
    pub title: String,
    /// 계정의 대표 블로그인가
    pub is_default: bool,
}

#[derive(Deserialize)]
struct MyBlogs {
    #[serde(default)]
    data: Vec<RawBlog>,
}

#[derive(Deserialize)]
struct RawBlog {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default, rename = "defaultBlog")]
    default_blog: Option<bool>,
}

impl Tistory {
    pub async fn my_blogs(&self) -> Result<Vec<Blog>, TistoryError> {
        let body: MyBlogs = self
            .send(self.www(Method::GET, "legacy/member/blog/api/myBlogs"))
            .await?;
        Ok(body
            .data
            .into_iter()
            .filter_map(|raw| {
                let name = raw.name.filter(|n| is_blog_name(n))?;
                Some(Blog {
                    title: raw
                        .title
                        .filter(|t| !t.trim().is_empty())
                        .unwrap_or_else(|| name.clone()),
                    name,
                    is_default: raw.default_blog.unwrap_or(false),
                })
            })
            .collect())
    }
}
