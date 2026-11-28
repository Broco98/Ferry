//! CLI 껍데기. 본체를 부르기만 한다.
//!
//! 하위 명령 하나를 더하려면 파일 하나(`connect_notion.rs`처럼)를 만들고,
//! 아래 enum에 변형 하나, [`run`]의 match에 한 줄을 더한다.

mod connect_notion;
mod connect_threads;
mod connect_tistory;
mod setup;

use std::sync::Arc;

use clap::{Parser, Subcommand};

use crate::{Ferry, Outside, mcp};

#[derive(Debug, Parser)]
#[command(
    name = "ferry",
    version,
    about = "Notion 글을 티스토리·Threads로 나른다"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// MCP 서버(stdio)로 돈다. 하위 명령 없이 실행해도 같다
    Serve,
    /// 처음 쓰는 컴퓨터에서 할 일(연결과 준비)을 한다. 단계마다 필요한 페이지를 브라우저로 열고, 끝났는지 확인하고, 끝난 단계는 건너뛴다
    Setup,
    /// 이 컴퓨터를 Notion이나 도착지에 연결한다. 비밀값은 터미널에서만 넣는다
    Connect {
        #[command(subcommand)]
        target: ConnectTarget,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConnectTarget {
    /// Notion 연동 토큰을 확인하고 이 Mac의 키체인에 넣는다
    Notion,
    /// 브라우저에서 동의를 받아 Threads 장기 토큰을 이 Mac의 키체인에 넣는다
    Threads,
    /// Ferry 전용 Chrome 창에서 티스토리에 로그인하고, 나를 블로그를 고른다
    Tistory,
}

pub async fn run(cli: Cli) -> anyhow::Result<()> {
    let ferry = Ferry::new(Outside::on_this_mac()?);
    match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => mcp::serve(Arc::new(ferry)).await,
        Command::Setup => setup::run(&ferry).await,
        Command::Connect { target } => match target {
            ConnectTarget::Notion => connect_notion::run(&ferry).await,
            ConnectTarget::Threads => connect_threads::run(&ferry).await,
            ConnectTarget::Tistory => connect_tistory::run(&ferry).await,
        },
    }
}
