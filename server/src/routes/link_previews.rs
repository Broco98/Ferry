//! 링크 미리보기 API(`/api/link-previews`). 로그인한 주인만 부른다.

use axum::{Router, extract::State, routing::post};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    error::ApiError,
    routes::{AppState, json::Json},
    services,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/link-previews", post(fetch))
}

/// `POST /api/link-previews`의 본문. 메모에 주소를 붙여 넣으면 관리 화면이 보낸다.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct LinkPreviewRequest {
    /// http나 https 주소
    pub url: String,
}

/// 링크 미리보기. 메모의 링크 미리보기 노드(`linkPreview`)의 속성과 같은 이름이다.
/// 가져오지 못한 것은 키가 없다. 가져오지 못하면 `url`만 있다.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct LinkPreview {
    /// 받은 주소 그대로
    pub url: String,
    /// `og:title`, 없으면 `<title>`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// `og:image`(원래 사이트의 주소 그대로. 내려받지 않는다)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    /// `og:site_name`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub site_name: Option<String>,
}

impl From<services::link_previews::LinkPreview> for LinkPreview {
    fn from(preview: services::link_previews::LinkPreview) -> Self {
        Self {
            url: preview.url,
            title: preview.title,
            image_url: preview.image_url,
            site_name: preview.site_name,
        }
    }
}

/// `POST /api/link-previews {url}`: 페이지를 한 번 가져와 링크 미리보기를 준다.
/// http·https 주소가 아니면 `validation`. 가져오지 못하면 오류 없이 `{url}`만 준다.
async fn fetch(
    State(state): State<AppState>,
    Json(req): Json<LinkPreviewRequest>,
) -> Result<Json<LinkPreview>, ApiError> {
    let preview = state.link_previews.fetch(&req.url).await?;
    Ok(Json(preview.into()))
}
