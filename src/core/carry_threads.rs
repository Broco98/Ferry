//! Threads에 나르기: 소개 문구를 본문으로, 티스토리 나른 글 주소를 링크로 올리고(컨테이너 만들기 → `threads_publish`),
//! 올린 글의 permalink를 Notion의 Threads 칸에 적는다.
//!
//! 어느 요청도 다시 보내지 않는다. 실패하면 Notion에 아무것도 적지 않으므로, 다시 부탁하면 다시 올린다.
//! 다만 올린 뒤에 멈추면(주소를 못 얻었거나 Notion에 못 적었으면) 나른 것으로 돌려주고,
//! broco가 주소를 손으로 적게 한다. 다시 부탁하면 한 번 더 올라가기 때문이다.

use super::{Error, Ferry, Outcome, Problem, ThreadsToken, post::Post, spec::SpecProperty};
use crate::{notion::Notion, threads::ThreadsError};

impl Ferry {
    /// Threads 칸이 빈 글을 Threads에 나르기 전에 연결과 토큰을 검사한다. 토큰은 필요하면 이때 갱신하고,
    /// 만료 시각만 믿지 않고 Threads에 해 없는 확인 요청을 보내 살아 있는지 본다.
    /// 연결하지 않았거나 끊겼으면(토큰 만료, 토큰 거절, 키체인 값을 읽지 못함) 걸린 것이고, 문구가 `ferry setup`으로 이끈다.
    /// Threads에 닿지 못해 갱신하거나 확인하지 못했으면 에러다.
    pub(super) async fn check_threads(&self) -> Result<Result<ThreadsToken, Problem>, Error> {
        match self.threads_token().await {
            Ok(token) => match self.threads().check_token(&token.access_token).await {
                Ok(()) => Ok(Ok(token)),
                Err(e) if e.is_invalid_token() => Ok(Err(Problem::ThreadsNotConnected {
                    message: Error::ThreadsTokenRejected.to_string(),
                })),
                Err(e) => Err(e.into()),
            },
            Err(
                e @ (Error::ThreadsNotConnected
                | Error::ThreadsTokenExpired { .. }
                | Error::ThreadsTokenRejected
                | Error::ThreadsKeysUnreadable),
            ) => Ok(Err(Problem::ThreadsNotConnected {
                message: e.to_string(),
            })),
            Err(e) => Err(e),
        }
    }

    pub(super) async fn carry_to_threads(
        &self,
        notion: &Notion,
        post: &mut Post,
        token: &ThreadsToken,
        text: &str,
        link: &str,
    ) -> Outcome {
        let threads = self.threads();
        let container = match threads
            .create_text_container(&token.access_token, &token.user_id, text, link)
            .await
        {
            Ok(id) => id,
            Err(e) => {
                return Outcome::Failed {
                    reason: format!("Threads에 올리지 못했다. {}", why(e)),
                };
            }
        };
        let media_id = match threads
            .publish(&token.access_token, &token.user_id, &container)
            .await
        {
            Ok(id) => id,
            Err(e) => {
                return Outcome::Failed {
                    reason: publish_failed(e),
                };
            }
        };
        let url = match threads.permalink(&token.access_token, &media_id).await {
            Ok(url) => url,
            Err(e) => {
                return Outcome::Carried {
                    url: None,
                    not_recorded: Some(format!(
                        "Threads에 올렸지만 글 주소를 얻지 못해 Notion에 적지 못했다({e}, 미디어 ID {media_id}). 다시 부탁하면 한 번 더 올라간다. Threads에서 글 주소를 복사해 Notion 글의 Threads 칸에 넣어라."
                    )),
                };
            }
        };
        let not_recorded = self
            .record_carried(notion, post, SpecProperty::Threads, &url)
            .await
            .err()
            .map(|e| {
                format!(
                    "Threads에 올렸지만 Notion에 주소를 적지 못했다({e}). 다시 부탁하면 한 번 더 올라간다. 이 주소를 Notion 글의 Threads 칸에 손으로 넣어라."
                )
            });
        Outcome::Carried {
            url: Some(url),
            not_recorded,
        }
    }
}

/// 올리기 요청(`threads_publish`)이 실패한 이유. 답을 받지 못했으면 글이 올라갔을 수 있다.
fn publish_failed(e: ThreadsError) -> String {
    match e {
        ThreadsError::Api { .. } => format!("Threads에 올리지 못했다. {}", why(e)),
        e => format!(
            "Threads에 올리는 요청에 제대로 된 답이 없었다({e}). 글이 올라갔을 수 있다. Threads에서 확인하고, 올라갔으면 그 주소를 Notion 글의 Threads 칸에 넣어라. 올라가지 않았으면 다시 부탁하라."
        ),
    }
}

/// 실패 이유와 할 일. 토큰을 받지 않았으면 다시 연결하라는 안내를 쓴다.
fn why(e: ThreadsError) -> String {
    if e.is_invalid_token() {
        Error::ThreadsTokenRejected.to_string()
    } else {
        format!("{e}. 다시 부탁하면 다시 올린다.")
    }
}
