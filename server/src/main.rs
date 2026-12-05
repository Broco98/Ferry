//! Ferry 서버 실행. `.env`(저장소 루트의 `.env.example` 참고)에서 설정을 읽고 서버 입구 `ferry::app`을 띄운다.

use std::{env, net::SocketAddr, path::PathBuf, sync::Arc};

use anyhow::Context;
use ferry::{Config, clock::SystemClock};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    load_dotenv()?;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("ferry=info,tower_http=info")),
        )
        .init();

    let link_preview = link_preview_config()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&required("DATABASE_URL")?)
        .await
        .context("DATABASE_URL의 DB에 붙지 못했다")?;
    let media_dir = PathBuf::from(optional("FERRY_MEDIA_DIR", "media"));
    tokio::fs::create_dir_all(&media_dir)
        .await
        .with_context(|| format!("그림 폴더 {}를 만들지 못했다", media_dir.display()))?;
    let config = Config {
        pool,
        clock: Arc::new(SystemClock),
        owner_password: required("FERRY_PASSWORD")?,
        blog_name: required("FERRY_BLOG_NAME")?,
        blog_description: optional("FERRY_BLOG_DESCRIPTION", ""),
        public_url: optional("FERRY_PUBLIC_URL", "http://localhost:3000")
            .parse()
            .context("FERRY_PUBLIC_URL은 http(s) 주소여야 한다")?,
        media_dir,
        admin_dir: PathBuf::from(optional("FERRY_ADMIN_DIR", "frontend/dist")),
        link_preview,
    };
    let listen: SocketAddr = optional("FERRY_LISTEN", "127.0.0.1:3000")
        .parse()
        .context("FERRY_LISTEN은 127.0.0.1:3000 같은 주소여야 한다")?;

    let app = ferry::app(config).await?;
    let listener = tokio::net::TcpListener::bind(listen)
        .await
        .with_context(|| format!("{listen}에 붙지 못했다"))?;
    tracing::info!("Ferry가 http://{listen} 에서 돈다");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

/// 지금 폴더(없으면 그 위 폴더)의 `.env`를 환경 변수로 읽는다. 이미 있는 환경 변수가 `.env`보다 먼저다.
///
/// `.env`가 없으면 그대로 넘어간다. 있는데 읽지 못하는 줄이 있으면 그 줄을 알리고 멈춘다.
fn load_dotenv() -> anyhow::Result<()> {
    match dotenvy::dotenv() {
        Ok(_) => Ok(()),
        Err(e) if e.not_found() => Ok(()),
        Err(dotenvy::Error::LineParse(..)) => {
            let line = unreadable_line().context(".env에 읽지 못하는 줄이 있다")?;
            anyhow::bail!(
                "{line}을 읽지 못했다. 값에 공백이나 따옴표가 있으면 값 전체를 큰따옴표로 감싼다"
            )
        }
        Err(e) => Err(e).context(".env를 읽지 못했다"),
    }
}

/// `.env`에서 처음으로 읽지 못한 줄: "<파일> <몇>번째 줄(<키>)".
/// 값은 알리지 않는다(비밀번호일 수 있다). dotenvy의 오류는 줄 번호 없이 값을 담고 있어 그대로 내지 않는다.
fn unreadable_line() -> anyhow::Result<String> {
    // dotenvy와 같이 지금 폴더부터 위로 찾는다.
    let path = env::current_dir()?
        .ancestors()
        .map(|dir| dir.join(".env"))
        .find(|path| path.is_file())
        .context("파일이 없다")?;
    // 읽은 설정 줄 다음 줄이 읽지 못한 줄이다(빈 줄과 # 주석 줄은 세지 않는다).
    // 따옴표 안에서 줄을 바꾼 값이 앞에 있으면 줄 번호가 어긋난다.
    let read = dotenvy::from_path_iter(&path)?
        .take_while(Result::is_ok)
        .count();
    let text = std::fs::read_to_string(&path)?;
    let (index, line) = text
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.trim();
            !line.is_empty() && !line.starts_with('#')
        })
        .nth(read)
        .context("읽지 못한 줄을 찾지 못했다")?;
    let key = line
        .trim_start()
        .trim_start_matches("export ")
        .split('=')
        .next()
        .unwrap_or_default()
        .trim();
    Ok(format!("{} {}번째 줄({key})", path.display(), index + 1))
}

/// 링크 미리보기 설정. 배포하는 빌드는 막는 것을 모두 막는다(사설 주소 허락 없음).
///
/// `FERRY_LINK_PREVIEW_ALLOW_PRIVATE`(쉼표로 나눈 `IP:포트`)는 E2E 서버가 링크 미리보기를 로컬 가짜 페이지에서
/// 가져오게 하는 테스트 전용 값이다. 켜면 서버가 사설 IP로 요청을 보낼 수 있다. 그래서 E2E 빌드
/// (`--features e2e`, `frontend/e2e/start-server.sh`)에서만 읽고, 다른 빌드에서 이 값이 있으면 뜨지 않는다.
fn link_preview_config() -> anyhow::Result<ferry::config::LinkPreviewConfig> {
    const ALLOW_PRIVATE: &str = "FERRY_LINK_PREVIEW_ALLOW_PRIVATE";
    let Ok(allowed) = env::var(ALLOW_PRIVATE) else {
        return Ok(Default::default());
    };
    if !cfg!(feature = "e2e") {
        anyhow::bail!(
            "{ALLOW_PRIVATE}는 E2E 전용이다. 서버가 사설 IP로 요청을 보낼 수 있어 E2E 빌드에서만 읽는다. 지우고 다시 띄운다"
        );
    }
    Ok(ferry::config::LinkPreviewConfig {
        allowed_private: allowed
            .split(',')
            .map(str::trim)
            .filter(|addr| !addr.is_empty())
            .map(|addr| {
                addr.parse()
                    .with_context(|| format!("{ALLOW_PRIVATE}의 {addr}는 IP:포트가 아니다"))
            })
            .collect::<anyhow::Result<_>>()?,
    })
}

fn required(key: &str) -> anyhow::Result<String> {
    env::var(key).with_context(|| format!("{key}가 없다. .env.example을 보고 .env에 적는다"))
}

fn optional(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

async fn shutdown() {
    let ctrl_c = tokio::signal::ctrl_c();
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("SIGTERM 받기");
    tokio::select! {
        _ = ctrl_c => {}
        _ = term.recv() => {}
    }
}
