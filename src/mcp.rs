//! MCP 껍데기: 본체의 도구를 stdio MCP 서버의 도구로 연다. 규칙은 본체에 두고 여기서는 부르기만 한다.
//!
//! 도구 하나를 더하려면 아래 `#[tool_router]` 블록에 메서드 하나를 더한다.
//! 메서드의 doc comment가 도구 설명이 된다.
//! 실패는 `Err(String)`으로 돌려준다. 그러면 `isError: true`인 글로 broco에게 그대로 보인다.
//! stdout은 프로토콜 전용이라 여기서는 아무것도 찍지 않는다.

use std::sync::Arc;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::{Json, Parameters},
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;

use crate::{
    Ferry,
    core::{Prepared, Preview},
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PostArgs {
    /// Notion 글 링크(또는 페이지 ID)
    pub post_link: String,
}

#[derive(Clone)]
pub struct FerryMcp {
    ferry: Arc<Ferry>,
}

impl FerryMcp {
    pub fn new(ferry: Arc<Ferry>) -> Self {
        Self { ferry }
    }
}

#[tool_router]
impl FerryMcp {
    /// Ferry 준비: Notion의 Ferry 페이지 안에 글 DB를 규격대로 만들거나 맞춘다. 여러 번 불러도 안전하다.
    /// 없는 것만 만들고, 있는 것은 건드리지 않는다. 지워졌거나 종류가 바뀐 속성은 고치지 않고 알려 준다.
    /// 만든 것(created), 그대로 둔 것(kept), 규격과 다른 것(mismatched)을 돌려준다.
    #[tool]
    async fn prepare(&self) -> Result<Json<Prepared>, String> {
        self.ferry
            .prepare()
            .await
            .map(Json)
            .map_err(|e| e.to_string())
    }

    /// Notion 글 하나를 티스토리·Threads로 나른다. broco가 나르기를 부탁했을 때만 부른다. 부탁이 곧 확인이다.
    /// 나르기 전 검사(글이 글 DB에 있고 규격에 맞는지, 소개 문구, Threads 연결과 토큰, 본문 블록, 티스토리 연결과 로그인, 카테고리)에서
    /// 하나라도 걸리면 아무 데도 올리지 않고 걸린 것을 모두 problems로 돌려준다. 연결이 안 된 것은 message에 `ferry setup` 안내가 있으니 그대로 전하라. 검사를 지나면 도착지마다(tistory, threads)
    /// 결과를 돌려준다: carried(나름, 주소), skipped(이미 나름, 주소), failed(실패, 이유), not_attempted(앞 도착지 실패로 하지 않음).
    /// carried에 not_recorded가 있으면 Notion에 주소를 적지 못한 것이니, 그 내용을 broco에게 꼭 전하라.
    /// login_window_opened가 참이면 티스토리 로그인이 끊겨 Ferry 전용 Chrome 창을 띄운 것이니, broco에게 그 창에서 로그인한 뒤 다시 부탁하라고 전하라.
    /// 실패 이유에 "글이 생겼을 수 있다"가 있으면 다시 부르지 말고 broco에게 티스토리에서 확인하라고 전하라.
    /// 그림은 나르기 안에서 Notion에서 내려받아 티스토리에 올린다. 내려받은 그림이 티스토리가 받지 않는 형식이면
    /// 아무 데도 올리지 않고 problems로 돌려준다. 그림 올리기가 하나라도 실패하면 글을 만들지 않는다.
    #[tool]
    async fn carry(
        &self,
        Parameters(PostArgs { post_link }): Parameters<PostArgs>,
    ) -> Result<Json<crate::core::Carried>, String> {
        self.ferry
            .carry(&post_link)
            .await
            .map(Json)
            .map_err(|e| e.to_string())
    }

    /// 아무 데도 올리지 않고, Notion 글이 티스토리에 어떤 HTML로 올라갈지, Threads에 어떤 본문(소개 문구)과 링크로 올라갈지,
    /// 나르기 전 검사에서 걸린 것을 보여 준다. 검사는 carry와 같고(연결, 토큰, 세션, 카테고리 확인 포함) 로그인 창만 띄우지 않는다.
    /// 티스토리에 아직 나르지 않은 글이면 링크는 자리표시다.
    #[tool]
    async fn preview(
        &self,
        Parameters(PostArgs { post_link }): Parameters<PostArgs>,
    ) -> Result<Json<Preview>, String> {
        self.ferry
            .preview(&post_link)
            .await
            .map(Json)
            .map_err(|e| e.to_string())
    }

    /// 연결 상태: 이 컴퓨터가 Notion·티스토리·Threads에 연결되어 있는지, Threads 토큰 만료일(UTC), 준비(글 DB) 상태를 보여 준다.
    /// 끊겼거나 안 된 것이 있으면 남은 할 일(todo)과 그 방법을 순서대로 돌려준다. 끊긴 연결은 터미널의 `ferry setup`에서 다시 한다.
    /// 확인하지 못한 서비스는 unknown과 그 이유로 나온다. Threads 토큰은 갱신할 때가 됐으면 이때 갱신한다.
    #[tool]
    async fn status(&self) -> Result<Json<crate::core::Status>, String> {
        self.ferry
            .status()
            .await
            .map(Json)
            .map_err(|e| e.to_string())
    }

    /// 시작하는 법: 지금 상태에서 다음에 할 일 하나(next)와 그 방법을 알려 준다. "시작하는 법 알려 줘"라고 하면 이것을 부른다.
    /// 비밀값이나 로그인이 필요한 단계(in_terminal)는 터미널에서 `ferry setup`을 실행하라고 안내한다. 비밀값을 채팅으로 받지 마라.
    /// next가 없고 unchecked도 비어 있으면 연결과 준비가 다 된 것이다.
    #[tool]
    async fn guide(&self) -> Result<Json<crate::core::Guide>, String> {
        self.ferry
            .guide()
            .await
            .map(Json)
            .map_err(|e| e.to_string())
    }
}

#[tool_handler(
    name = "ferry",
    instructions = "broco가 Notion에 쓴 글을 티스토리·Threads로 나르는 Ferry다. 글은 Ferry가 Notion에서 직접 읽으므로 글 링크만 넘기면 된다. 비밀값은 채팅으로 받지 않는다. 준비와 연결은 터미널의 `ferry setup`으로 한다. 시작하는 법은 `guide`, 연결 상태는 `status`로 본다."
)]
impl ServerHandler for FerryMcp {}

/// stdin/stdout으로 MCP 서버를 돌린다. 클라이언트가 끊을 때까지 돌아오지 않는다.
pub async fn serve(ferry: Arc<Ferry>) -> anyhow::Result<()> {
    let service = FerryMcp::new(ferry).serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}
