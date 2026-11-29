//! `preview(글 링크)`: 아무 데도 올리지 않고, 티스토리에 올라갈 HTML과 나르기 전 검사 결과를 보여 준다.
//! 검사는 `carry`와 같은 것([`Ferry::check_before_carrying`])이다. 다만 로그인 창은 띄우지 않는다.

use rmcp::schemars;
use serde::Serialize;

use super::{
    Error, Ferry, Problem,
    check::{Caller, Destination},
};
use crate::{
    notion::link,
    render::{Renderer, TistoryRenderer},
};

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Preview {
    /// Threads에 올라갈 본문(소개 문구)과 링크. 글이 글 DB 밖에 있어 소개 문구를 읽을 수 없으면 없다.
    pub threads: Option<super::ThreadsPreview>,
    /// 티스토리 에디터 HTML(`data-ke-*` 마크업)
    pub tistory_html: String,
    /// 나르기 전 검사에서 걸린 것(`carry`와 같다). 비어 있으면 걸린 것이 없다. 이미 나른 도착지는 검사하지 않는다.
    pub problems: Vec<Problem>,
}

impl Ferry {
    pub async fn preview(&self, post_link: &str) -> Result<Preview, Error> {
        let page_id = link::page_id(post_link)?;
        let notion = self.notion()?;
        let post = self.read_post(&notion, &page_id).await?;
        let checked = self
            .check_before_carrying(&notion, &post, Caller::Preview)
            .await?;
        let blocks = match checked.tistory {
            Destination::Pending(pending) => pending.body.blocks,
            // 티스토리에 이미 나른 글은 검사하지 않았으니 보여 줄 본문만 읽는다.
            Destination::AlreadyCarried(_) => self.read_body(&notion, &page_id).await?.blocks,
        };
        Ok(Preview {
            threads: post.threads_preview(),
            tistory_html: TistoryRenderer::PREVIEW.render(&blocks),
            problems: checked.problems,
        })
    }
}
