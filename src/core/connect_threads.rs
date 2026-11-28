//! Threads 연결: 인증 주소를 브라우저로 열어 broco의 동의를 받고, 돌아온 주소의 code를
//! 장기 토큰으로 바꿔 이 컴퓨터의 키체인에 넣는다.
//! 앱 ID와 secret은 터미널에서 받는다(MCP 도구로는 받지 않는다).

use std::fmt;

use chrono::{DateTime, TimeDelta, Utc};
use url::Url;

use super::{Error, Ferry, threads_token::ThreadsKeys};
use crate::threads::{self, ThreadsError};

/// broco가 Meta 개발자 앱에서 옮겨 오는 것.
pub struct ThreadsApp {
    /// Threads 앱 ID(일반 Meta 앱 ID가 아니다)
    pub app_id: String,
    /// Threads 앱 secret
    pub app_secret: String,
    /// Meta 앱에 등록한 redirect 주소(HTTPS)
    pub redirect_uri: String,
}

/// 열어 둔 인증 주소와, 돌아온 주소를 확인하는 데 쓸 값들.
pub struct ThreadsConsent {
    app_id: String,
    app_secret: String,
    redirect_uri: String,
    state: String,
    authorize_url: Url,
    opened_in_browser: bool,
}

impl ThreadsConsent {
    /// broco가 동의할 인증 주소. 브라우저가 열리지 않았으면 이것을 보여 준다.
    pub fn authorize_url(&self) -> &Url {
        &self.authorize_url
    }

    pub fn opened_in_browser(&self) -> bool {
        self.opened_in_browser
    }
}

/// secret이 찍히지 않게 손으로 쓴다.
impl fmt::Debug for ThreadsConsent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThreadsConsent")
            .field("app_id", &self.app_id)
            .field("redirect_uri", &self.redirect_uri)
            .field("authorize_url", &self.authorize_url.as_str())
            .field("opened_in_browser", &self.opened_in_browser)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub struct ThreadsConnection {
    /// 연결한 Threads 사용자 ID
    pub user_id: String,
    /// 장기 토큰 만료 시각. 그 전에 Ferry가 돌면 알아서 갱신한다.
    pub expires_at: DateTime<Utc>,
}

impl Ferry {
    /// 앞서 연결할 때 쓴 redirect 주소(설정 파일). 다시 연결할 때 그대로 쓰라고 보여 준다.
    pub fn saved_threads_redirect_uri(&self) -> Result<Option<String>, Error> {
        Ok(self.out.config.load()?.threads_redirect_uri)
    }

    /// 인증 주소를 브라우저로 연다. 아직 Threads에는 아무것도 묻지 않는다.
    pub fn ask_threads_consent(&self, app: ThreadsApp) -> Result<ThreadsConsent, Error> {
        let (app_id, app_secret, redirect_uri) = (
            app.app_id.trim(),
            app.app_secret.trim(),
            app.redirect_uri.trim(),
        );
        if app_id.is_empty() || app_secret.is_empty() {
            return Err(Error::EmptyThreadsApp);
        }
        threads::check_redirect_uri(redirect_uri)?;

        let state = self.out.threads.state.new_state();
        let authorize_url = threads::authorize_url(app_id, redirect_uri, &state);
        let opened_in_browser = self.out.threads.browser.open(&authorize_url).is_ok();
        Ok(ThreadsConsent {
            app_id: app_id.to_owned(),
            app_secret: app_secret.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            state,
            authorize_url,
            opened_in_browser,
        })
    }

    /// 동의한 뒤 돌아온 주소(`returned_url`)의 code를 장기 토큰으로 바꿔 키체인에 넣는다.
    pub async fn connect_threads(
        &self,
        consent: &ThreadsConsent,
        returned_url: &str,
    ) -> Result<ThreadsConnection, Error> {
        let code = threads::code_from_returned_url(returned_url, &consent.state)?;
        let api = self.threads();
        let short = api
            .short_lived_token(
                &consent.app_id,
                &consent.app_secret,
                &consent.redirect_uri,
                &code,
            )
            .await
            .map_err(|e| match e {
                ThreadsError::Api {
                    status: 400..=499,
                    message,
                    ..
                } => Error::ThreadsCodeRejected(message),
                e => e.into(),
            })?;
        let long = api
            .long_lived_token(&consent.app_secret, &short.access_token)
            .await?;

        let now = self.out.clock.now();
        let keys = ThreadsKeys {
            app_id: consent.app_id.clone(),
            app_secret: consent.app_secret.clone(),
            access_token: long.access_token,
            user_id: short.user_id,
            issued_at: now,
            expires_at: now + TimeDelta::seconds(long.expires_in),
        };
        self.keep_threads_keys(&keys)?;
        let mut config = self.out.config.load()?;
        config.threads_redirect_uri = Some(consent.redirect_uri.clone());
        self.out.config.save(&config)?;

        Ok(ThreadsConnection {
            user_id: keys.user_id,
            expires_at: keys.expires_at,
        })
    }
}
