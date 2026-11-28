//! `ferry connect notion`: 터미널에서 토큰을 받아 본체의 연결 로직에 넘긴다.

use anyhow::Context;

use crate::{Ferry, core::Error};

const ATTEMPTS: usize = 3;

pub async fn run(ferry: &Ferry) -> anyhow::Result<()> {
    println!(
        "Notion 내부 연동의 토큰을 넣는다. 입력은 화면에 보이지 않고, 토큰은 이 Mac의 키체인에만 들어간다."
    );
    for attempt in 1..=ATTEMPTS {
        // /dev/tty에서 읽는다. 터미널이 없으면(예: MCP 서버 안) 실패한다.
        let token = rpassword::prompt_password("Notion 연동 토큰: ")
            .context("토큰은 터미널에서만 받는다. 터미널에서 `ferry connect notion`을 실행하라")?;
        match ferry.connect_notion(&token).await {
            Ok(connection) => {
                println!(
                    "Notion에 연결했다(워크스페이스: {}).",
                    connection.workspace_name
                );
                return Ok(());
            }
            Err(e @ (Error::EmptyNotionToken | Error::InvalidNotionToken))
                if attempt < ATTEMPTS =>
            {
                eprintln!("{e} 다시 넣어라.");
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!("마지막 시도는 위에서 돌아간다")
}
