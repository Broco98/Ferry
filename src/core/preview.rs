//! `preview(글 링크)`: 아무 데도 올리지 않고, 티스토리에 올라갈 HTML과 검사 결과를 보여 준다.

use rmcp::schemars;
use serde::Serialize;

use super::{Error, Ferry, Problem};
use crate::{
    notion::{self, NotionError, link},
    render::{Renderer, TistoryRenderer},
};

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Preview {
    /// Threads에 올라갈 본문(소개 문구)과 링크. 글이 글 DB 밖에 있어 소개 문구를 읽을 수 없으면 없다.
    pub threads: Option<super::ThreadsPreview>,
    /// 티스토리 에디터 HTML(`data-ke-*` 마크업)
    pub tistory_html: String,
    /// 나르기 전 검사에서 걸린 것. 비어 있으면 걸린 것이 없다.
    pub problems: Vec<Problem>,
}

impl Ferry {
    pub async fn preview(&self, post_link: &str) -> Result<Preview, Error> {
        let page_id = link::page_id(post_link)?;
        let post = self.read_post(&self.notion()?, &page_id).await?;
        let blocks = self
            .notion()?
            .block_children(&page_id)
            .await
            .map_err(|e| match e {
                NotionError::NotFound => Error::PostNotFound,
                e => e.into(),
            })?;
        let converted = notion::to_ir(&blocks);
        Ok(Preview {
            threads: post.threads_preview(),
            tistory_html: TistoryRenderer.render(&converted.blocks),
            problems: converted
                .unsupported
                .into_iter()
                .map(|u| Problem::UnsupportedBlock { block_type: u.kind })
                .collect(),
        }
        .with_post_problems(post.problems))
    }
}
