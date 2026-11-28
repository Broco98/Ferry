//! `ferry connect threads`의 연결 로직: 인증 주소를 브라우저로 열고, 돌아온 주소의 code를
//! 장기 토큰으로 바꿔 키체인에 넣는다.

mod support;

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta};
use ferry::{clock::Clock, secrets::SecretKey};
use support::{Harness, fixture, threads};

fn query(url: &url::Url) -> HashMap<String, String> {
    url.query_pairs().into_owned().collect()
}

#[tokio::test]
async fn ask_threads_consent_opens_the_authorization_page_with_both_scopes_and_a_state() {
    let h = Harness::new().await;

    let consent = h.ferry().ask_threads_consent(threads::app()).unwrap();

    let opened = h.threads.browser.opened();
    assert_eq!(opened.len(), 1, "{opened:?}");
    let url = &opened[0];
    assert_eq!(consent.authorize_url(), url);
    assert_eq!(url.scheme(), "https");
    assert_eq!(url.host_str(), Some("threads.com"));
    assert_eq!(url.path(), "/oauth/authorize");
    let q = query(url);
    assert_eq!(q["client_id"], threads::APP_ID);
    assert_eq!(q["redirect_uri"], threads::REDIRECT_URI);
    assert_eq!(q["scope"], "threads_basic,threads_content_publish");
    assert_eq!(q["response_type"], "code");
    assert_eq!(q["state"], threads::STATE);
    // secret은 브라우저로 가는 주소에 들어가지 않는다.
    assert!(!url.as_str().contains(threads::APP_SECRET), "{url}");
    // 동의를 받기 전에는 Threads에 아무것도 묻지 않는다.
    assert!(h.threads.requests().await.is_empty());
}

/// `application/x-www-form-urlencoded` 본문을 이름 → 값으로 읽는다.
fn form(request: &wiremock::Request) -> HashMap<String, String> {
    url::form_urlencoded::parse(&request.body)
        .into_owned()
        .collect()
}

fn find<'a>(requests: &'a [wiremock::Request], method: &str, path: &str) -> &'a wiremock::Request {
    requests
        .iter()
        .find(|r| r.method.as_str() == method && r.url.path() == path)
        .unwrap_or_else(|| panic!("{method} {path} 요청이 없다: {requests:?}"))
}

#[tokio::test]
async fn ask_threads_consent_refuses_a_redirect_that_is_not_https_or_is_localhost() {
    let h = Harness::new().await;

    for redirect_uri in [
        "http://example-blog.tistory.com/",
        "https://localhost:8443/",
        "https://127.0.0.1/",
        "example-blog.tistory.com",
    ] {
        let app = ferry::core::ThreadsApp {
            redirect_uri: redirect_uri.into(),
            ..threads::app()
        };
        let err = h.ferry().ask_threads_consent(app).unwrap_err();
        assert!(err.to_string().contains("HTTPS"), "{redirect_uri}: {err}");
    }

    assert!(h.threads.browser.opened().is_empty());
}

#[tokio::test]
async fn ask_threads_consent_refuses_an_empty_app_id_or_secret() {
    let h = Harness::new().await;

    let no_id = ferry::core::ThreadsApp {
        app_id: " ".into(),
        ..threads::app()
    };
    let no_secret = ferry::core::ThreadsApp {
        app_secret: "\n".into(),
        ..threads::app()
    };
    for app in [no_id, no_secret] {
        let err = h.ferry().ask_threads_consent(app).unwrap_err();
        assert!(err.to_string().contains("비어 있다"), "{err}");
    }

    assert!(h.threads.browser.opened().is_empty());
}

#[tokio::test]
async fn connect_threads_takes_the_code_from_the_pasted_address_without_the_trailing_hash() {
    let h = Harness::new().await;
    threads::short_lived_token(
        &h.threads.server,
        200,
        fixture("threads/short_lived_token.json"),
    )
    .await;
    threads::long_lived_token(
        &h.threads.server,
        200,
        fixture("threads/long_lived_token.json"),
    )
    .await;
    let ferry = h.ferry();
    let consent = ferry.ask_threads_consent(threads::app()).unwrap();

    // 주소창에서 복사해 붙여 넣으면 앞뒤에 공백이 딸려 오기도 한다.
    let pasted = format!(
        "  {}\n",
        threads::returned_url("AQB-test-code", threads::STATE)
    );
    ferry.connect_threads(&consent, &pasted).await.unwrap();

    let requests = h.threads.requests().await;
    let exchange = find(&requests, "POST", "/oauth/access_token");
    let f = form(exchange);
    assert_eq!(f["code"], "AQB-test-code");
    assert_eq!(f["client_id"], threads::APP_ID);
    assert_eq!(f["client_secret"], threads::APP_SECRET);
    assert_eq!(f["grant_type"], "authorization_code");
    // 토큰을 바꿀 때도 인증 주소와 같은 redirect 주소를 보낸다.
    assert_eq!(f["redirect_uri"], threads::REDIRECT_URI);
}

#[tokio::test]
async fn connect_threads_trades_the_short_lived_token_for_a_long_lived_one() {
    let h = Harness::new().await;

    threads::connect(&h).await;

    let requests = h.threads.requests().await;
    let exchange = find(&requests, "GET", "/access_token");
    let q = query(&exchange.url);
    assert_eq!(q["grant_type"], "th_exchange_token");
    assert_eq!(q["client_secret"], threads::APP_SECRET);
    assert_eq!(q["access_token"], threads::SHORT_LIVED_TOKEN);
    // code는 한 번만 쓸 수 있으므로, 단기 토큰 받기와 장기 토큰 바꾸기는 한 번씩만 한다.
    assert_eq!(requests.len(), 2, "{requests:?}");
}

#[tokio::test]
async fn connect_threads_puts_app_id_secret_token_issue_time_and_user_id_in_the_keychain() {
    let h = Harness::new().await;
    threads::short_lived_token(
        &h.threads.server,
        200,
        fixture("threads/short_lived_token.json"),
    )
    .await;
    threads::long_lived_token(
        &h.threads.server,
        200,
        fixture("threads/long_lived_token.json"),
    )
    .await;
    let ferry = h.ferry();
    let consent = ferry.ask_threads_consent(threads::app()).unwrap();

    let connection = ferry
        .connect_threads(
            &consent,
            &threads::returned_url("test-code", threads::STATE),
        )
        .await
        .unwrap();

    let now = h.clock.now();
    assert_eq!(connection.user_id, threads::USER_ID);
    assert_eq!(
        connection.expires_at,
        now + TimeDelta::seconds(threads::EXPIRES_IN)
    );

    let kept: serde_json::Value = serde_json::from_str(
        &h.secrets
            .value(SecretKey::Threads)
            .expect("키체인의 Threads 값"),
    )
    .unwrap();
    assert_eq!(kept["app_id"], threads::APP_ID);
    assert_eq!(kept["app_secret"], threads::APP_SECRET);
    assert_eq!(kept["access_token"], threads::LONG_LIVED_TOKEN);
    assert_eq!(kept["user_id"], threads::USER_ID);
    let issued_at = DateTime::parse_from_rfc3339(kept["issued_at"].as_str().unwrap()).unwrap();
    assert_eq!(issued_at, now);

    // redirect 주소는 비밀값이 아니므로 설정 파일에 둔다. 다시 연결할 때 그대로 쓰라고 보여 준다.
    assert_eq!(
        h.config.value().threads_redirect_uri.as_deref(),
        Some(threads::REDIRECT_URI)
    );
    assert!(!kept.to_string().contains(threads::REDIRECT_URI), "{kept}");
    assert_eq!(
        h.ferry().saved_threads_redirect_uri().unwrap().as_deref(),
        Some(threads::REDIRECT_URI)
    );
}

#[tokio::test]
async fn connect_threads_refuses_a_returned_address_whose_state_differs() {
    let h = Harness::new().await;
    let ferry = h.ferry();
    let consent = ferry.ask_threads_consent(threads::app()).unwrap();

    let err = ferry
        .connect_threads(
            &consent,
            &threads::returned_url("test-code", "some-other-state"),
        )
        .await
        .unwrap_err();

    assert!(err.to_string().contains("state"), "{err}");
    assert!(h.threads.requests().await.is_empty());
    assert_eq!(h.secrets.value(SecretKey::Threads), None);
    assert_eq!(h.config.value().threads_redirect_uri, None);
}

#[tokio::test]
async fn connect_threads_keeps_nothing_when_threads_refuses_the_code() {
    let h = Harness::new().await;
    threads::short_lived_token(
        &h.threads.server,
        400,
        fixture("threads/error_code_used.json"),
    )
    .await;
    let ferry = h.ferry();
    let consent = ferry.ask_threads_consent(threads::app()).unwrap();

    let err = ferry
        .connect_threads(
            &consent,
            &threads::returned_url("used-code", threads::STATE),
        )
        .await
        .unwrap_err();

    assert!(err.to_string().contains("다시 동의"), "{err}");
    assert!(!err.to_string().contains(threads::APP_SECRET), "{err}");
    assert_eq!(h.secrets.value(SecretKey::Threads), None);
    let requests = h.threads.requests().await;
    assert_eq!(requests.len(), 1, "{requests:?}");
}
