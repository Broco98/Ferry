//! `ferry connect tistory`: 본체의 연결 로직으로 로그인 창을 띄워 기다리고, 터미널에서 나를 블로그를 고르게 한다.

use std::io::{self, BufRead, Write};

use anyhow::{Context, bail};

use crate::{Ferry, tistory::Blog};

const ATTEMPTS: usize = 3;

pub async fn run(ferry: &Ferry) -> anyhow::Result<()> {
    println!("Ferry 전용 Chrome 창을 띄운다. 그 창에서 카카오로 티스토리에 로그인하라.");
    println!(
        "'로그인 상태 유지'를 켜 두면 다음 로그인이 쉬워진다. 비밀번호는 창에 직접 넣으며 Ferry를 거치지 않는다."
    );
    let blogs = ferry.connect_tistory().await?;
    println!("로그인을 확인했다. 티스토리 세션은 이 Mac의 키체인에만 넣었다.");

    let blog = match blogs.as_slice() {
        [only] => only,
        _ => choose(&blogs)?,
    };
    ferry.choose_tistory_blog(blog)?;
    println!(
        "나를 블로그를 {} ({}.tistory.com)로 정했다.",
        blog.title, blog.name
    );
    Ok(())
}

/// 번호로 고르게 한다. 그냥 Enter를 누르면 대표 블로그(없으면 첫 블로그)다.
fn choose(blogs: &[Blog]) -> anyhow::Result<&Blog> {
    let default = blogs.iter().position(|b| b.is_default).unwrap_or(0);
    println!("나를 블로그를 고르라.");
    for (i, blog) in blogs.iter().enumerate() {
        let mark = if i == default { " (기본)" } else { "" };
        println!(
            "  {}. {} ({}.tistory.com){mark}",
            i + 1,
            blog.title,
            blog.name
        );
    }
    let stdin = io::stdin();
    for _ in 0..ATTEMPTS {
        print!("번호 [{}]: ", default + 1);
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin
            .lock()
            .read_line(&mut line)
            .context("터미널에서 번호를 읽지 못했다")?
            == 0
        {
            bail!("입력이 끝났다. 터미널에서 `ferry connect tistory`를 다시 실행하라.");
        }
        let line = line.trim();
        if line.is_empty() {
            return Ok(&blogs[default]);
        }
        match line.parse::<usize>() {
            Ok(n) if (1..=blogs.len()).contains(&n) => return Ok(&blogs[n - 1]),
            _ => eprintln!("1부터 {}까지의 번호를 넣어라.", blogs.len()),
        }
    }
    bail!("블로그를 고르지 않았다. 터미널에서 `ferry connect tistory`를 다시 실행하라.")
}
