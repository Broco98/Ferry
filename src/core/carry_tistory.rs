//! 티스토리에 나르기: 나르기 전 검사(본문, 카테고리, 세션)와 나르기(같은 제목의 글 찾기 → 그림 내려받아 올리기
//! (`carry_images`) → 공개 글 만들기 → 티스토리 주소를 Notion에 적기).
//!
//! 글 만들기는 다시 보내면 글이 하나 더 생긴다. 그래서 어느 요청도 다시 보내지 않고, 글 만들기에 제대로 된 답이 없으면
//! "글이 생겼을 수 있다"고 알린다. 다시 부탁해도 같은 제목의 글이 있으면 멈추므로 글이 둘 생기지 않는다.

use super::{
    Error, Ferry, Outcome, Problem, TistoryConnection, body_check::body_problems_before_download,
    carry_images::ImagesNotCarried, post::Post, spec::SpecProperty,
};
use crate::{
    ir::Block,
    notion::{self, Notion, NotionError},
    render::{Renderer, TistoryRenderer},
    secrets::SecretKey,
    tistory::{CategoryId, ExistingPost, NewPost, Tistory, TistoryError, Visibility},
};

/// 티스토리를 어떻게 할지. 검사에서 걸리지 않았을 때만 생긴다.
pub(super) enum TistoryPlan {
    /// 이미 나른 글: Notion에 적힌 티스토리 주소
    AlreadyCarried(String),
    /// 검사를 통과해 나를 글
    Carry(Box<ReadyForTistory>),
}

/// 검사를 통과해 티스토리에 나를 글. 본문은 그림을 올린 뒤에 HTML로 바꾼다.
pub(super) struct ReadyForTistory {
    tistory: Tistory,
    blog: String,
    title: String,
    body: Vec<Block>,
    category: CategoryId,
    tags: Vec<String>,
}

/// 티스토리 검사에서 걸렸다.
pub(super) struct TistoryStopped {
    /// 티스토리 검사에서 걸린 것. 글과 글 DB에서 걸려 티스토리 검사를 다 하지 못했으면 비어 있을 수 있다
    pub problems: Vec<Problem>,
    /// 세션이 끊겨 Ferry 전용 Chrome 창을 띄웠다
    pub login_window_opened: bool,
}

impl Ferry {
    /// 티스토리 칸이 빈 글을 티스토리에 나르기 전에 검사한다. 걸린 것은 모두 모은다.
    ///
    /// - 본문: 지원하지 않는 블록, 주소의 확장자로 본 그림 형식. 글 DB 밖의 페이지는 보지 않는다.
    ///   주소로 형식을 알 수 없는 그림은 나를 때 내려받아 실제 형식으로 본다([`Ferry::carry_images`]).
    /// - 카테고리와 세션은 티스토리에 물어야 하므로 글과 글 DB에서 걸린 것이 없을 때만 본다.
    ///   세션이 끊겼으면 Ferry 전용 Chrome 창을 띄우고(로그인은 기다리지 않는다) 카테고리는 보지 않는다.
    ///
    /// `ferry connect tistory`를 마치지 않았거나 티스토리가 끊겼는지 알 수 없으면(403, 시간 초과 등) 에러다.
    pub(super) async fn check_tistory(
        &self,
        notion: &Notion,
        post: &Post,
    ) -> Result<Result<TistoryPlan, TistoryStopped>, Error> {
        if let Some(url) = &post.tistory_url {
            return Ok(Ok(TistoryPlan::AlreadyCarried(url.clone())));
        }
        let mut stopped = TistoryStopped {
            problems: Vec::new(),
            login_window_opened: false,
        };
        let mut body = Vec::new();
        if post.in_posts_db() {
            let blocks = notion
                .block_tree(&post.page_id)
                .await
                .map_err(|e| match e {
                    NotionError::NotFound => Error::PostNotFound,
                    e => e.into(),
                })?;
            let converted = notion::to_ir(&blocks);
            stopped
                .problems
                .extend(body_problems_before_download(&converted));
            body = converted.blocks;
        }
        if !post.problems.is_empty() {
            return Ok(Err(stopped));
        }

        let blog = match self.tistory_connection().await? {
            TistoryConnection::NotConnected => return Err(Error::TistoryNotConnected),
            TistoryConnection::Disconnected { .. } => {
                self.open_tistory_login().await?;
                stopped.problems.push(Problem::TistoryLoggedOut);
                stopped.login_window_opened = true;
                return Ok(Err(stopped));
            }
            TistoryConnection::Connected { blog_name } => blog_name,
        };
        // 세션이 살아 있으면 키체인에 있다. 그사이 사라졌으면 빈 쿠키로 보내 끊김으로 실패한다.
        let session = self
            .out
            .secrets
            .get(SecretKey::TistorySession)?
            .unwrap_or_default();
        let tistory = self.tistory_with(&session);
        let category = tistory.category_id(&blog, post.category.as_deref()).await?;
        let Some(category) = category else {
            stopped.problems.push(Problem::TistoryCategoryMissing {
                category: post.category.clone().unwrap_or_default(),
            });
            return Ok(Err(stopped));
        };
        if !stopped.problems.is_empty() {
            return Ok(Err(stopped));
        }
        Ok(Ok(TistoryPlan::Carry(Box::new(ReadyForTistory {
            tistory,
            blog,
            title: post.title.clone(),
            body,
            category,
            tags: post.tags.clone(),
        }))))
    }

    /// 검사를 통과한 글을 티스토리에 나르고, 나른 글 주소를 곧바로 Notion의 티스토리 칸에 적는다.
    ///
    /// 내려받은 그림이 티스토리가 받지 않는 형식이면 아무것도 올리지 않고 걸린 것을 `Err`로 돌려준다.
    /// 그때까지 티스토리에 보낸 요청은 같은 제목의 글 찾기(읽기)뿐이다.
    pub(super) async fn carry_to_tistory(
        &self,
        notion: &Notion,
        post: &mut Post,
        ready: Box<ReadyForTistory>,
    ) -> Result<Outcome, Vec<Problem>> {
        let ReadyForTistory {
            tistory,
            blog,
            title,
            body,
            category,
            tags,
        } = *ready;
        match tistory.find_post_titled(&blog, &title).await {
            Ok(None) => {}
            Ok(Some(existing)) => {
                return Ok(Outcome::Failed {
                    reason: same_title(&existing),
                });
            }
            Err(e) => {
                return Ok(Outcome::Failed {
                    reason: format!(
                        "티스토리에 같은 제목의 글이 있는지 확인하지 못해 올리지 않았다({}). {}",
                        e,
                        ask_again(&e)
                    ),
                });
            }
        }
        let images = match self.carry_images(&tistory, &blog, &body).await {
            Ok(images) => images,
            Err(ImagesNotCarried::Problems(problems)) => return Err(problems),
            Err(ImagesNotCarried::Failed(reason)) => return Ok(Outcome::Failed { reason }),
        };
        let new_post = NewPost {
            title,
            content: TistoryRenderer::with_uploaded(&images).render(&body),
            category,
            tags,
            // 나르기는 언제나 공개로 올린다.
            visibility: Visibility::Public,
            attachments: images.into_iter().map(|i| i.reference).collect(),
        };
        let url = match tistory.create_post(&blog, &new_post).await {
            Ok(url) => url,
            Err(e) => {
                return Ok(Outcome::Failed {
                    reason: create_failed(e),
                });
            }
        };
        let not_recorded = self
            .record_carried(notion, post, SpecProperty::Tistory, &url)
            .await
            .err()
            .map(|e| {
                format!(
                    "티스토리에 올렸지만 Notion에 주소를 적지 못했다({e}). 이 주소를 Notion 글의 티스토리 칸에 손으로 넣어라. 넣지 않고 다시 부탁하면 같은 제목의 글이 있어 멈춘다."
                )
            });
        Ok(Outcome::Carried {
            url: Some(url),
            not_recorded,
        })
    }
}

fn same_title(existing: &ExistingPost) -> String {
    let at = existing
        .url
        .as_deref()
        .map(|url| format!("({url})"))
        .unwrap_or_default();
    format!(
        "티스토리에 같은 제목의 글이 이미 있다{at}. 같은 글이 두 번 올라가지 않도록 올리지 않았다. 그 글이 이 글을 나른 것이면 그 주소를 Notion 글의 티스토리 칸에 넣고 다시 부탁하라(Threads로 이어 나른다). 다른 글이면 제목을 바꾼 뒤 다시 부탁하라."
    )
}

/// 나르는 도중 로그인이 끊겼을 때의 할 일. 다음 나르기의 검사가 창을 띄운다.
pub(super) const LOG_IN_AGAIN: &str =
    "다시 부탁하면 Ferry 전용 Chrome 창을 띄운다. 그 창에서 로그인한 뒤 다시 부탁하라.";

/// 아무것도 만들지 않은 요청이 실패했을 때의 할 일.
fn ask_again(e: &TistoryError) -> &'static str {
    match e {
        TistoryError::SessionExpired => LOG_IN_AGAIN,
        _ => "다시 부탁하면 다시 확인한다.",
    }
}

/// 글 만들기 요청이 실패한 이유. 로그인 화면으로 돌려보낸 것이 아니면 글이 생겼을 수 있다.
fn create_failed(e: TistoryError) -> String {
    match e {
        TistoryError::SessionExpired => {
            format!("티스토리에 글을 만들지 못했다({e}). {LOG_IN_AGAIN}")
        }
        e => format!(
            "티스토리에 글을 만드는 요청에 제대로 된 답이 없었다({e}). 글이 생겼을 수 있다. 글이 둘 생기지 않도록 다시 보내지 않았다. 티스토리 관리 화면의 글 목록에서 확인하고, 생겼으면 그 주소를 Notion 글의 티스토리 칸에 넣은 뒤 다시 부탁하라(Threads로 이어 나른다). 생기지 않았으면 그대로 다시 부탁하라."
        ),
    }
}
