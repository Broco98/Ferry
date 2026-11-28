//! `ferry setup`: 처음 쓰는 컴퓨터에서 할 일(연결과 준비)을 하는 마법사. 본체의 판단(`guide`)이 정한 다음 할 일을 하고, 판단을 다시 봐서 그 단계가 끝났는지
//! 확인한 뒤 넘어간다. 끝난 단계는 건너뛰므로 몇 번을 다시 실행해도 된다. 비밀값은 터미널에서만 받는다.
//!
//! 단계(1~6)는 `core::step`의 설명을 따른다. 1·4단계는 손으로 할 일이라 페이지를 열어 주고 Enter를 기다린다.
//! 끝났는지는 이어지는 연결(2·5단계)이 되었는지로 본다.

use std::io::{self, BufRead, IsTerminal, Write};

use anyhow::bail;

use super::{connect_notion, connect_threads, connect_tistory};
use crate::{
    Ferry,
    core::{Prepared, Step, Todo},
};

pub async fn run(ferry: &Ferry) -> anyhow::Result<()> {
    if !io::stdin().is_terminal() {
        bail!("`ferry setup`은 터미널에서 실행한다. 비밀값은 터미널에서만 받는다.");
    }
    println!(
        "이 컴퓨터에서 Ferry를 쓸 수 있게 연결과 준비를 한다. 단계마다 끝났는지 확인하고 넘어가며, 이미 끝난 단계는 건너뛴다."
    );

    let mut tried: Option<Step> = None;
    loop {
        let guide = ferry.guide().await?;
        let Some(next) = guide.next else {
            for line in &guide.unchecked {
                eprintln!("{line}");
            }
            println!();
            println!("{}", guide.summary);
            if !guide.unchecked.is_empty() {
                println!("확인하지 못한 것을 살핀 뒤 `ferry setup`을 다시 실행하라.");
            }
            return Ok(());
        };
        if tried == Some(next.step) {
            bail!(
                "{} 단계가 끝나지 않았다. {}\n고친 뒤 `ferry setup`을 다시 실행하라. 끝난 단계는 건너뛴다.",
                next.title,
                next.why
            );
        }
        run_step(ferry, &next).await?;
        tried = Some(next.step);
    }
}

/// 단계 번호: 손으로 할 일(1·4단계)이 있으면 그 번호와, 이 단계 자체의 번호.
fn stage_numbers(step: Step) -> (Option<u8>, u8) {
    match step {
        Step::ConnectNotion => (Some(1), 2),
        Step::Prepare => (None, 3),
        Step::ConnectThreads => (Some(4), 5),
        Step::ConnectTistory => (None, 6),
    }
}

async fn run_step(ferry: &Ferry, todo: &Todo) -> anyhow::Result<()> {
    let (hand_stage, stage) = stage_numbers(todo.step);
    println!();
    println!("{}", todo.why);
    if let (Some(hand_stage), Some(work)) = (hand_stage, todo.step.hand_work()) {
        println!("[{hand_stage}단계] {}", work.title);
        for line in work.instructions {
            println!("  - {line}");
        }
        for page in ferry.open_step_pages(todo.step) {
            if page.opened {
                println!("  브라우저에 열었다: {}", page.url);
            } else {
                println!("  브라우저를 열지 못했다. 직접 열어라: {}", page.url);
            }
        }
        wait_for_enter("마쳤으면(이미 했다면 바로) Enter를 눌러라.")?;
    }
    println!("[{stage}단계] {}", todo.title);
    match todo.step {
        Step::ConnectNotion => connect_notion::run(ferry).await,
        Step::Prepare => prepare(ferry).await,
        Step::ConnectThreads => connect_threads::run(ferry).await,
        Step::ConnectTistory => connect_tistory::run(ferry).await,
    }
}

async fn prepare(ferry: &Ferry) -> anyhow::Result<()> {
    println!("Ferry 페이지 안에 글 DB를 규격대로 만든다. 있는 것은 건드리지 않는다.");
    let Prepared {
        created,
        kept,
        mismatched,
    } = ferry.prepare().await?;
    if !created.is_empty() {
        println!("만들었다: {}", created.join(", "));
    }
    if !kept.is_empty() {
        println!("그대로 뒀다: {}", kept.join(", "));
    }
    for mismatch in &mismatched {
        eprintln!("규격과 다르다: {mismatch}");
    }
    Ok(())
}

fn wait_for_enter(label: &str) -> anyhow::Result<()> {
    print!("{label} ");
    io::stdout().flush()?;
    let mut line = String::new();
    if io::stdin().lock().read_line(&mut line)? == 0 {
        bail!("입력이 끝났다. 터미널에서 `ferry setup`을 다시 실행하라.");
    }
    Ok(())
}
