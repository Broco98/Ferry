//! `ferry connect notion`: 터미널에서 토큰을 받아 본체의 연결 로직에 넘긴다.
//! 본체가 Ferry 페이지를 찾지 못하면 Ferry 페이지 링크를 물어 다시 넘긴다.

use std::io::{BufRead, Write};

use anyhow::Context;

use crate::{
    Ferry,
    core::{ChosenFerryPage, Error, FerryPageLookup, PostsDbLookup},
};

const ATTEMPTS: usize = 3;

pub async fn run(ferry: &Ferry) -> anyhow::Result<()> {
    println!(
        "Notion 내부 연동의 토큰을 넣는다. 입력은 화면에 보이지 않고, 토큰은 이 Mac의 키체인에만 들어간다."
    );
    for attempt in 1..=ATTEMPTS {
        // /dev/tty에서 읽는다. 터미널이 없으면(예: MCP 서버 안) 실패한다.
        let token = rpassword::prompt_password("Notion 연동 토큰: ")
            .context("토큰은 터미널에서만 받는다. 터미널에서 `ferry setup`을 실행하라")?;
        match ferry.connect_notion(&token).await {
            Ok(connection) => {
                println!(
                    "Notion에 연결했다(워크스페이스: {}).",
                    connection.workspace_name
                );
                let ferry_page = match connection.ferry_page {
                    FerryPageLookup::Found(ferry_page) => ferry_page,
                    FerryPageLookup::NoneShared => {
                        println!(
                            "연동에 연결된 최상위 페이지를 찾지 못했다. 방금 연결했다면 Notion 검색에 늦게 잡힐 수 있다."
                        );
                        ask_ferry_page(ferry).await?
                    }
                    FerryPageLookup::Several(titles) => {
                        println!(
                            "연동에 연결된 최상위 페이지가 여럿이다: {}",
                            titles.join(", ")
                        );
                        ask_ferry_page(ferry).await?
                    }
                };
                print_ferry_page(&ferry_page);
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

async fn ask_ferry_page(ferry: &Ferry) -> anyhow::Result<ChosenFerryPage> {
    println!("Notion에서 Ferry 페이지를 열고, 링크를 복사해 넣어라.");
    let stdin = std::io::stdin();
    for attempt in 1..=ATTEMPTS {
        print!("Ferry 페이지 링크: ");
        std::io::stdout().flush()?;
        let mut link = String::new();
        if stdin.lock().read_line(&mut link)? == 0 {
            anyhow::bail!("Ferry 페이지 링크를 받지 못했다");
        }
        match ferry.connect_ferry_page(&link).await {
            Ok(ferry_page) => return Ok(ferry_page),
            Err(e @ (Error::NotAFerryPageLink(_) | Error::FerryPageNotFound))
                if attempt < ATTEMPTS =>
            {
                eprintln!("{e}");
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!("마지막 시도는 위에서 돌아간다")
}

fn print_ferry_page(ferry_page: &ChosenFerryPage) {
    println!("Ferry 페이지: {}", ferry_page.title);
    match ferry_page.posts_db {
        PostsDbLookup::NotYet => println!(
            "Ferry 페이지 안에 글 DB가 아직 없다. 채팅에서 \"Ferry 준비해 줘\"라고 하면 글 DB를 만든다."
        ),
        PostsDbLookup::Found => println!("Ferry 페이지 안의 글 DB를 찾아 속성을 맞췄다."),
    }
}
