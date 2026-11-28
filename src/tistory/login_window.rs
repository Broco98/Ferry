//! Ferry 전용 Chrome 창. 이 Mac에 둔 Ferry 전용 프로필로 티스토리 로그인 화면을 띄우고,
//! broco가 카카오로 로그인하면 티스토리 세션 쿠키를 꺼낸 뒤 창을 닫는다.
//!
//! - 카카오 비밀번호는 broco가 창에 직접 넣는다. Ferry는 비밀번호를 보지도 저장하지도 않는다.
//! - Chrome은 CDP로 다룬다(chromiumoxide). Playwright는 쓰지 않는다.
//! - 전용 프로필을 쓴다. Chrome 기본 프로필은 원격 디버깅이 막힐 수 있고, broco의 평소 브라우저를 건드리지 않기 위해서다.
//! - 창 띄우기와 로그인 기다리기를 나눈다. `ferry connect tistory`는 기다리고,
//!   나르기는 창만 띄우고 바로 돌아간다(기다리는 일은 뒤에서 한다).

use std::{future::Future, path::PathBuf, pin::Pin, time::Duration};

use async_trait::async_trait;
use chromiumoxide::{
    Browser, BrowserConfig, Page,
    cdp::browser_protocol::network::{Cookie, DeleteCookiesParams},
};
use futures::StreamExt;
use tokio::{task::JoinHandle, time::Instant};

use super::{SESSION_COOKIE, client::is_login_page};

/// 띄운 로그인 창. 기다리면 broco가 로그인을 마쳤을 때 창을 닫고 `TSSESSION` 쿠키 값을 준다.
pub type LoginInProgress = Pin<Box<dyn Future<Output = Result<String, LoginError>> + Send>>;

/// 본체가 밖에서 받는 'Chrome 창 띄우기'. 테스트는 띄운 기록만 남기는 가짜로 바꾼다.
#[async_trait]
pub trait LoginWindow: Send + Sync {
    /// 티스토리 로그인 화면을 띄운다. 창이 뜨면 로그인을 기다리지 않고 바로 돌아온다.
    async fn open(&self) -> Result<LoginInProgress, LoginError>;
}

#[derive(Debug, thiserror::Error)]
pub enum LoginError {
    #[error(
        "Ferry 전용 Chrome 창을 띄우지 못했다({0}). Google Chrome이 설치되어 있는지, Ferry 창이 이미 떠 있지 않은지 확인하라."
    )]
    Launch(String),
    #[error("로그인이 끝나기 전에 Ferry 전용 Chrome 창이 닫혔다.")]
    WindowClosed,
    #[error("로그인을 {}분 동안 기다렸지만 끝나지 않아 창을 닫았다.", .0.as_secs() / 60)]
    TimedOut(Duration),
    #[error("Ferry 전용 Chrome 창을 다루지 못했다: {0}")]
    Cdp(String),
}

/// 로그인을 시작하는 화면. 카카오 로그인을 마치면 티스토리가 세션 쿠키를 준다.
const LOGIN_PAGE: &str = "https://www.tistory.com/auth/login";

/// 로그인을 기다리는 가장 긴 시간. 카카오톡 2단계 인증 승인까지 넉넉히 둔다.
const WAIT_UP_TO: Duration = Duration::from_secs(10 * 60);

/// 쿠키를 다시 들여다보는 간격.
const POLL_EVERY: Duration = Duration::from_secs(1);

/// 실제 Chrome 창(chromiumoxide).
pub struct ChromeLoginWindow {
    profile_dir: PathBuf,
}

impl ChromeLoginWindow {
    /// `profile_dir`에 Ferry 전용 Chrome 프로필을 둔다(없으면 Chrome이 만든다).
    pub fn at(profile_dir: impl Into<PathBuf>) -> Self {
        Self {
            profile_dir: profile_dir.into(),
        }
    }

    /// `~/Library/Application Support/ferry/chrome-profile`
    pub fn default_location() -> Option<Self> {
        dirs::config_dir().map(|dir| Self::at(dir.join("ferry").join("chrome-profile")))
    }
}

#[async_trait]
impl LoginWindow for ChromeLoginWindow {
    async fn open(&self) -> Result<LoginInProgress, LoginError> {
        let config = BrowserConfig::builder()
            .with_head()
            .user_data_dir(&self.profile_dir)
            // 기본 800x600 화면 흉내를 끄고 보통 창 크기로 띄운다.
            .viewport(None)
            // 기본 인자에는 `--enable-automation`(자동화 표시줄)과 `--use-mock-keychain` 등이 있다.
            // 같은 프로필은 언제나 같은 인자로 띄워야 프로필에 저장된 쿠키를 다시 읽을 수 있다.
            .disable_default_args()
            .args(["--no-first-run", "--no-default-browser-check"])
            .launch_timeout(Duration::from_secs(20))
            .build()
            .map_err(LoginError::Launch)?;
        let (mut browser, mut handler) = Browser::launch(config)
            .await
            .map_err(|e| LoginError::Launch(e.to_string()))?;
        // CDP 메시지는 이 스트림을 끝까지 돌려야 흐른다.
        let pump = tokio::spawn(async move { while handler.next().await.is_some() {} });

        let page = match show_login_page(&browser).await {
            Ok(page) => page,
            Err(e) => {
                close(&mut browser, pump).await;
                return Err(e);
            }
        };
        Ok(Box::pin(async move {
            let result = wait_for_session(&mut browser, &page, &pump).await;
            close(&mut browser, pump).await;
            result
        }))
    }
}

fn cdp(e: chromiumoxide::error::CdpError) -> LoginError {
    LoginError::Cdp(e.to_string())
}

fn is_session_cookie(cookie: &Cookie) -> bool {
    cookie.name == SESSION_COOKIE && cookie.domain.ends_with("tistory.com")
}

/// 지난 로그인에서 남은 세션 쿠키를 지우고 로그인 화면을 연다.
/// 남은 쿠키를 지워야 이번 로그인으로 생긴 쿠키만 꺼낸다(남은 쿠키는 이미 끊겼을 수 있다).
/// 카카오 쪽 쿠키('로그인 상태 유지')는 건드리지 않는다.
async fn show_login_page(browser: &Browser) -> Result<Page, LoginError> {
    let page = browser.new_page("about:blank").await.map_err(cdp)?;
    let stale: Vec<DeleteCookiesParams> = browser
        .get_cookies()
        .await
        .map_err(cdp)?
        .into_iter()
        .filter(is_session_cookie)
        .map(|c| DeleteCookiesParams {
            name: c.name,
            url: None,
            domain: Some(c.domain),
            path: Some(c.path),
            partition_key: None,
        })
        .collect();
    if !stale.is_empty() {
        page.delete_cookies(stale).await.map_err(cdp)?;
    }
    page.goto(LOGIN_PAGE).await.map_err(cdp)?;
    Ok(page)
}

/// 로그인이 끝날 때까지 기다린다. 세션 쿠키가 있고 창이 로그인 화면(티스토리·카카오)을 떠났으면 끝난 것으로 본다.
/// broco가 창을 닫거나 [`WAIT_UP_TO`]가 지나면 멈춘다.
async fn wait_for_session(
    browser: &mut Browser,
    page: &Page,
    pump: &JoinHandle<()>,
) -> Result<String, LoginError> {
    let deadline = Instant::now() + WAIT_UP_TO;
    loop {
        if pump.is_finished()
            || browser
                .try_wait()
                .map_err(|e| LoginError::Cdp(e.to_string()))?
                .is_some()
        {
            return Err(LoginError::WindowClosed);
        }
        // Storage.getCookies: httpOnly 쿠키까지 브라우저의 쿠키 전부를 준다.
        let cookies = match browser.get_cookies().await {
            Ok(cookies) => cookies,
            Err(_) if pump.is_finished() => return Err(LoginError::WindowClosed),
            Err(e) => return Err(cdp(e)),
        };
        if let Some(cookie) = cookies.into_iter().find(is_session_cookie) {
            let still_logging_in = page
                .url()
                .await
                .ok()
                .flatten()
                .is_none_or(|url| is_login_page(&url));
            if !still_logging_in {
                return Ok(cookie.value);
            }
        }
        // macOS의 Chrome은 마지막 창을 닫아도 앱이 남는다. 탭이 하나도 없으면 닫은 것으로 본다.
        if browser.pages().await.map_err(cdp)?.is_empty() {
            return Err(LoginError::WindowClosed);
        }
        if Instant::now() >= deadline {
            return Err(LoginError::TimedOut(WAIT_UP_TO));
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

/// 창을 닫고 Chrome이 끝날 때까지 기다린다(좀비 프로세스를 남기지 않는다).
async fn close(browser: &mut Browser, pump: JoinHandle<()>) {
    let _ = browser.close().await;
    let _ = browser.wait().await;
    pump.abort();
}
