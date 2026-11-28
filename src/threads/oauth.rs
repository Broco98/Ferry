//! 연결: 인증 주소 만들기, 돌아온 주소에서 code 꺼내기, code → 단기 토큰 → 장기 토큰, 장기 토큰 갱신.
//! 요청 모양은 `docs/research/external-api-constraints.md` 2.6절을 따른다.

use reqwest::Method;
use serde::Deserialize;
use url::Url;

use super::{Threads, ThreadsError};

/// 인증 창 주소. broco의 브라우저로 열 뿐 Ferry가 요청하지 않으므로 갈아 끼우지 않는다.
pub const AUTHORIZE_URL: &str = "https://threads.com/oauth/authorize";

/// v1이 받는 권한. 답글(`threads_manage_replies`)은 쓰지 않는다.
pub const SCOPES: &str = "threads_basic,threads_content_publish";

#[derive(Debug, thiserror::Error)]
#[error(
    "Threads redirect 주소 `{0}`는 쓸 수 없다. Threads는 HTTPS 주소만 받고 localhost는 받지 않는다. Meta 앱에 등록한 HTTPS 주소를 그대로 넣어라."
)]
pub struct BadRedirectUri(pub String);

/// redirect 주소가 Threads가 받는 꼴인지 본다: HTTPS이고, localhost가 아니다.
/// Meta 앱에 등록한 주소와 글자 하나까지 같아야 하므로 고치지 않고 그대로 쓴다.
pub fn check_redirect_uri(uri: &str) -> Result<(), BadRedirectUri> {
    let bad = || BadRedirectUri(uri.to_owned());
    let url = Url::parse(uri).map_err(|_| bad())?;
    let local = match url.host() {
        Some(url::Host::Domain(d)) => d == "localhost" || d.ends_with(".localhost"),
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => true,
    };
    if url.scheme() != "https" || local {
        return Err(bad());
    }
    Ok(())
}

/// broco가 동의할 인증 주소.
pub fn authorize_url(app_id: &str, redirect_uri: &str, state: &str) -> Url {
    let mut url = Url::parse(AUTHORIZE_URL).expect("Threads 인증 주소");
    url.query_pairs_mut()
        .append_pair("client_id", app_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("scope", SCOPES)
        .append_pair("response_type", "code")
        .append_pair("state", state);
    url
}

#[derive(Debug, thiserror::Error)]
pub enum ReturnedUrlError {
    #[error(
        "붙여 넣은 것이 주소가 아니다. 동의한 뒤 브라우저 주소창에 뜬 주소 전체를 붙여 넣어라."
    )]
    NotUrl,
    #[error(
        "돌아온 주소의 state가 Ferry가 연 인증 주소의 것과 다르다. 다른 인증에서 돌아온 주소일 수 있다. 이번에 열린 인증 주소에서 동의한 뒤 다시 붙여 넣어라."
    )]
    StateMismatch,
    #[error(
        "돌아온 주소에 code가 없다. 동의하지 않았거나 주소를 잘못 붙여 넣었다. 인증 주소에서 동의한 뒤 주소창의 주소 전체를 붙여 넣어라."
    )]
    NoCode,
}

/// 동의한 뒤 돌아온 주소에서 code를 꺼낸다. `state`가 인증 주소의 것과 같아야 한다.
/// Threads가 주소 끝에 붙이는 `#_`는 code가 아니므로 떼어 낸다.
pub fn code_from_returned_url(
    returned: &str,
    expected_state: &str,
) -> Result<String, ReturnedUrlError> {
    let url = Url::parse(returned.trim()).map_err(|_| ReturnedUrlError::NotUrl)?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if param("state").as_deref() != Some(expected_state) {
        return Err(ReturnedUrlError::StateMismatch);
    }
    // `#_`는 보통 주소의 fragment로 떨어져 나가지만, 인코딩되어 code에 붙어 와도 뗀다.
    let code = param("code").unwrap_or_default();
    let code = code.trim_end_matches("#_");
    if code.is_empty() {
        return Err(ReturnedUrlError::NoCode);
    }
    Ok(code.to_owned())
}

/// code를 바꿔 받은 단기 토큰(1시간).
#[derive(Deserialize)]
pub struct ShortLivedToken {
    pub access_token: String,
    /// Threads 사용자 ID. 응답에 숫자로 오기도 하므로 글자로 읽는다.
    #[serde(deserialize_with = "string_or_number")]
    pub user_id: String,
}

/// 장기 토큰(60일). 장기 토큰으로 바꿀 때와 갱신할 때 같은 모양으로 온다.
#[derive(Deserialize)]
pub struct LongLivedToken {
    pub access_token: String,
    /// 남은 유효 시간(초)
    pub expires_in: i64,
}

fn string_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Text(String),
        Number(u64),
    }
    Ok(match Id::deserialize(d)? {
        Id::Text(s) => s,
        Id::Number(n) => n.to_string(),
    })
}

impl Threads {
    /// `POST /oauth/access_token`: code → 단기 토큰. code는 한 번만 쓸 수 있다.
    pub async fn short_lived_token(
        &self,
        app_id: &str,
        app_secret: &str,
        redirect_uri: &str,
        code: &str,
    ) -> Result<ShortLivedToken, ThreadsError> {
        let request = self.request(Method::POST, "oauth/access_token").form(&[
            ("client_id", app_id),
            ("client_secret", app_secret),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", redirect_uri),
        ]);
        self.send(request).await
    }

    /// `GET /access_token`: 단기 토큰 → 장기 토큰. 만료된 단기 토큰은 바꿀 수 없다.
    pub async fn long_lived_token(
        &self,
        app_secret: &str,
        short_lived_token: &str,
    ) -> Result<LongLivedToken, ThreadsError> {
        let request = self.request(Method::GET, "access_token").query(&[
            ("grant_type", "th_exchange_token"),
            ("client_secret", app_secret),
            ("access_token", short_lived_token),
        ]);
        self.send(request).await
    }

    /// `GET /refresh_access_token`: 장기 토큰 갱신. 받은 지 24시간이 지났고 아직 만료 전이어야 한다.
    /// 갱신한 때부터 다시 60일이 유효하다.
    pub async fn refresh_token(
        &self,
        long_lived_token: &str,
    ) -> Result<LongLivedToken, ThreadsError> {
        let request = self.request(Method::GET, "refresh_access_token").query(&[
            ("grant_type", "th_refresh_token"),
            ("access_token", long_lived_token),
        ]);
        self.send(request).await
    }
}
