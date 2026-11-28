//! 올리기: 텍스트 컨테이너 만들기 → 게시(`threads_publish`) → 올린 글의 permalink 읽기.
//!
//! - 컨테이너와 게시는 `docs/research/external-api-constraints.md` 2.1·2.4절을 따른다.
//!   `media_type=TEXT`이고, 링크는 `link_attachment`로 붙인다(TEXT 글에서만 된다).
//! - permalink는 `threads_publish` 응답의 미디어 ID로 `GET /v1.0/{threads-media-id}?fields=permalink`를 불러 읽는다.
//!   출처(2026-11-28 확인): Meta 공식 문서
//!   <https://developers.facebook.com/documentation/threads/retrieve-and-discover-posts/retrieve-posts>
//!   ("Retrieve a single Threads media object", 응답 예시
//!   `"permalink": "https://www.threads.com/@…/post/…"`)와
//!   <https://developers.facebook.com/documentation/threads/reference/media-retrieval>
//!   (`GET /{threads-media-id}`, `fields`에 `permalink`). 권한은 `threads_basic`이면 된다.
//!
//! 토큰은 POST에서는 본문으로, GET에서는 query로 붙인다. 어느 요청도 다시 보내지 않는다.

use reqwest::Method;
use serde::Deserialize;

use super::{Threads, ThreadsError};

/// 문서 예시가 쓰는 Graph API 버전.
const VERSION: &str = "v1.0";

#[derive(Deserialize)]
struct Created {
    id: String,
}

#[derive(Deserialize)]
struct Permalink {
    permalink: String,
}

impl Threads {
    /// `POST /v1.0/{user-id}/threads`: 텍스트 글 컨테이너를 만들고 그 ID를 돌려준다.
    /// 아직 게시되지 않는다. 24시간 안에 게시하지 않으면 만료된다.
    pub async fn create_text_container(
        &self,
        access_token: &str,
        user_id: &str,
        text: &str,
        link_attachment: &str,
    ) -> Result<String, ThreadsError> {
        let request = self
            .request(Method::POST, &format!("{VERSION}/{user_id}/threads"))
            .form(&[
                ("media_type", "TEXT"),
                ("text", text),
                ("link_attachment", link_attachment),
                ("access_token", access_token),
            ]);
        Ok(self.send::<Created>(request).await?.id)
    }

    /// `POST /v1.0/{user-id}/threads_publish`: 컨테이너를 게시하고, 올린 글의 미디어 ID를 돌려준다.
    pub async fn publish(
        &self,
        access_token: &str,
        user_id: &str,
        creation_id: &str,
    ) -> Result<String, ThreadsError> {
        let request = self
            .request(
                Method::POST,
                &format!("{VERSION}/{user_id}/threads_publish"),
            )
            .form(&[("creation_id", creation_id), ("access_token", access_token)]);
        Ok(self.send::<Created>(request).await?.id)
    }

    /// `GET /v1.0/{media-id}?fields=permalink`: 올린 글의 주소.
    pub async fn permalink(
        &self,
        access_token: &str,
        media_id: &str,
    ) -> Result<String, ThreadsError> {
        let request = self
            .request(Method::GET, &format!("{VERSION}/{media_id}"))
            .query(&[("fields", "permalink"), ("access_token", access_token)]);
        Ok(self.send::<Permalink>(request).await?.permalink)
    }
}
