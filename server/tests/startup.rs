//! 서버 실행(`ferry` 실행 파일): `.env`를 읽고 뜨는지.
//!
//! 다른 테스트는 서버 입구 `ferry::app`을 부르지만, 여기서는 실행 파일을 그대로 띄운다.
//! 테스트의 환경 변수는 물려주지 않는다. 서버는 그 폴더의 `.env`와 테스트가 준 값만 읽는다.

use std::{
    fs,
    net::TcpListener,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use sqlx::PgPool;
use url::Url;

const FERRY: &str = env!("CARGO_BIN_EXE_ferry");
const ENV_EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../.env.example");

/// 이 폴더에서 서버를 띄우는 명령(환경 변수 없이).
fn ferry_in(dir: &Path) -> Command {
    let mut command = Command::new(FERRY);
    command.current_dir(dir).env_clear();
    command
}

/// 끝나면(테스트가 실패해도) 서버를 끈다.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn 읽지_못하는_줄이_있는_env면_그_줄을_알리고_뜨지_않는다() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join(".env"),
        "# 주인 비밀번호\n\nFERRY_PASSWORD=새 비밀번호\nFERRY_BLOG_NAME=\"내 블로그\"\n",
    )
    .unwrap();

    let output = ferry_in(dir.path()).output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(".env 3번째 줄"), "{stderr}");
    assert!(stderr.contains("FERRY_PASSWORD"), "{stderr}");
    assert!(
        !stderr.contains("새 비밀번호"),
        "값은 보이지 않는다: {stderr}"
    );
    assert!(!stderr.contains("DATABASE_URL"), "{stderr}");
}

#[test]
#[cfg_attr(feature = "e2e", ignore = "E2E 빌드는 이 값을 읽는다")]
fn 테스트_전용인_링크_미리보기_사설_주소_허락이_있으면_뜨지_않는다() {
    // `cargo test`의 실행 파일은 E2E 빌드(`--features e2e`)가 아니다. 배포하는 빌드와 같다.
    let dir = tempfile::tempdir().unwrap();

    let output = ferry_in(dir.path())
        .env("FERRY_LINK_PREVIEW_ALLOW_PRIVATE", "127.0.0.1:9")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("FERRY_LINK_PREVIEW_ALLOW_PRIVATE는 E2E 전용이다"),
        "{stderr}"
    );
}

#[sqlx::test]
async fn 예시_설정을_그대로_복사하면_서버가_뜬다(pool: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(ENV_EXAMPLE, dir.path().join(".env")).unwrap();
    // DB 주소와 서버 주소만 이 테스트의 것으로 바꾼다(환경 변수가 `.env`보다 먼저다).
    let mut database_url = Url::parse(&std::env::var("DATABASE_URL").unwrap()).unwrap();
    database_url.set_path(pool.connect_options().get_database().unwrap());
    let port = free_port();
    let log = fs::File::create(dir.path().join("ferry.log")).unwrap();
    let mut server = Running(
        ferry_in(dir.path())
            .env("DATABASE_URL", database_url.as_str())
            .env("FERRY_LISTEN", format!("127.0.0.1:{port}"))
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .unwrap(),
    );

    let home = wait_for_home(&mut server, port, &dir.path().join("ferry.log")).await;

    assert!(home.contains("내 블로그"), "{home}");
    assert!(home.contains("생각을 모으고 글을 씁니다"), "{home}");
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// 서버가 홈을 낼 때까지 기다려 그 HTML을 준다. 서버가 멈추거나 30초 안에 뜨지 않으면
/// 서버의 오류 출력과 함께 실패한다.
async fn wait_for_home(server: &mut Running, port: u16, log: &Path) -> String {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Ok(reply) = reqwest::get(format!("http://127.0.0.1:{port}/")).await
            && reply.status().is_success()
        {
            return reply.text().await.unwrap();
        }
        let exited = server.0.try_wait().unwrap();
        if exited.is_some() || Instant::now() > deadline {
            panic!(
                "서버가 뜨지 않았다({exited:?}):\n{}",
                fs::read_to_string(log).unwrap_or_default()
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
