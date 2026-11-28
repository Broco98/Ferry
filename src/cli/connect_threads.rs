//! `ferry connect threads`: 터미널에서 앱 ID·secret·redirect 주소를 받아 인증 주소를 열고,
//! broco가 붙여 넣은 돌아온 주소를 본체의 연결 로직에 넘긴다.

use std::io::{self, BufRead, IsTerminal, Write};

use anyhow::{Context, bail};

use crate::{
    Ferry,
    core::{Error, ThreadsApp},
};

const ATTEMPTS: usize = 3;

const TERMINAL_ONLY: &str =
    "Threads 앱 정보는 터미널에서만 받는다. 터미널에서 `ferry connect threads`를 실행하라";

pub async fn run(ferry: &Ferry) -> anyhow::Result<()> {
    println!(
        "Threads를 연결한다. Meta 개발자 앱('Access the Threads API')을 만들고 본인을 Threads Tester로 등록해 두어라."
    );
    println!(
        "일반 앱 ID가 아니라 Threads 앱 ID와 secret을 넣는다. secret은 화면에 보이지 않고, 이 Mac의 키체인에만 들어간다."
    );
    let app_id = prompt_line("Threads 앱 ID: ")?;
    let app_secret = rpassword::prompt_password("Threads 앱 secret: ").context(TERMINAL_ONLY)?;
    let redirect_uri = match ferry.saved_threads_redirect_uri()? {
        Some(saved) => {
            let typed = prompt_line(&format!("redirect 주소(Enter면 {saved}): "))?;
            if typed.is_empty() { saved } else { typed }
        }
        None => prompt_line("Meta 앱에 등록한 redirect 주소(HTTPS): ")?,
    };

    let consent = ferry.ask_threads_consent(ThreadsApp {
        app_id,
        app_secret,
        redirect_uri,
    })?;
    if consent.opened_in_browser() {
        println!("브라우저에 아래 인증 주소를 열었다.");
    } else {
        println!("브라우저를 열지 못했다. 아래 인증 주소를 직접 열어라.");
    }
    println!("{}", consent.authorize_url());
    println!("동의한 뒤 브라우저 주소창에 뜬 주소 전체를 복사해 붙여 넣어라.");

    for attempt in 1..=ATTEMPTS {
        let returned = prompt_line("돌아온 주소: ")?;
        match ferry.connect_threads(&consent, &returned).await {
            Ok(connection) => {
                println!(
                    "Threads에 연결했다(사용자 ID: {}). 토큰은 {}까지 유효하고, 발급 뒤 24시간이 지나 Ferry가 돌면 알아서 갱신한다.",
                    connection.user_id,
                    connection
                        .expires_at
                        .with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M")
                );
                return Ok(());
            }
            Err(e @ Error::ThreadsReturnedUrl(_)) if attempt < ATTEMPTS => {
                eprintln!("{e}");
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!("마지막 시도는 위에서 돌아간다")
}

/// 화면에 보이게 한 줄을 받는다. 터미널이 아니면(예: MCP 서버 안) 받지 않는다.
fn prompt_line(label: &str) -> anyhow::Result<String> {
    if !io::stdin().is_terminal() {
        bail!(TERMINAL_ONLY);
    }
    print!("{label}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_owned())
}
