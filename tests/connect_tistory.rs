//! `ferry connect tistory`의 연결 로직: Ferry 전용 Chrome 창에서 broco가 카카오로 로그인하면
//! 티스토리 세션 쿠키를 키체인에 넣고, 내 블로그 목록에서 고른 블로그 이름을 설정 파일에 둔다.

mod support;

use std::time::Duration;

use ferry::{config::Config, secrets::SecretKey};
use support::{Harness, fixture, tistory};

#[tokio::test]
async fn connect_tistory_waits_for_login_in_the_ferry_window_then_keeps_the_session_in_the_keychain()
 {
    let h = Harness::new().await;
    h.tistory.window.will_log_in(tistory::SESSION);
    h.tistory
        .my_blogs(200, fixture("tistory/my_blogs.json"))
        .await;

    let blogs = h.ferry().connect_tistory().await.unwrap();

    assert_eq!(h.tistory.window.opened(), 1);
    assert_eq!(
        h.secrets.value(SecretKey::TistorySession).as_deref(),
        Some(tistory::SESSION)
    );
    let names: Vec<_> = blogs
        .iter()
        .map(|b| (b.name.as_str(), b.title.as_str(), b.is_default))
        .collect();
    assert_eq!(
        names,
        [
            ("example-blog", "예시 블로그", true),
            ("second-blog", "두 번째 블로그", false),
        ]
    );
    let requests = h.tistory.requests().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].url.path(),
        "/www.tistory.com/legacy/member/blog/api/myBlogs"
    );
    assert_eq!(
        requests[0].headers.get("cookie").unwrap(),
        "TSSESSION=test-tistory-session"
    );
}

#[tokio::test]
async fn connect_tistory_keeps_nothing_when_the_window_is_closed_before_login() {
    let h = Harness::new().await;
    h.tistory.window.will_be_closed();

    let err = h.ferry().connect_tistory().await.unwrap_err();

    assert!(err.to_string().contains("창이 닫혔다"), "{err}");
    assert!(err.to_string().contains("ferry connect tistory"), "{err}");
    assert_eq!(h.secrets.value(SecretKey::TistorySession), None);
    assert!(h.tistory.requests().await.is_empty());
}

#[tokio::test]
async fn connect_tistory_keeps_nothing_when_tistory_does_not_take_the_new_session() {
    let h = Harness::new().await;
    h.tistory.window.will_log_in(tistory::SESSION);
    h.tistory
        .my_blogs(401, serde_json::json!({ "error": "unauthorized" }))
        .await;

    let err = h.ferry().connect_tistory().await.unwrap_err();

    assert!(err.to_string().contains("ferry connect tistory"), "{err}");
    assert_eq!(h.secrets.value(SecretKey::TistorySession), None);
}

#[tokio::test]
async fn connect_tistory_tells_to_make_a_blog_when_the_account_has_none() {
    let h = Harness::new().await;
    h.tistory.window.will_log_in(tistory::SESSION);
    h.tistory
        .my_blogs(200, serde_json::json!({ "data": [] }))
        .await;

    let err = h.ferry().connect_tistory().await.unwrap_err();

    assert!(err.to_string().contains("블로그가 없다"), "{err}");
    assert_eq!(h.config.value().tistory_blog_name, None);
}

#[tokio::test]
async fn opening_the_login_window_alone_does_not_wait_and_keeps_the_session_once_broco_logs_in() {
    // 나르기가 세션 끊김을 만났을 때 쓰는 길: 창만 띄우고 바로 돌아간다.
    let h = Harness::new().await;
    let login = h.tistory.window.will_log_in_later();

    tokio::time::timeout(Duration::from_secs(1), h.ferry().open_tistory_login())
        .await
        .expect("broco의 로그인을 기다리지 않고 돌아온다")
        .unwrap();

    assert_eq!(h.tistory.window.opened(), 1);
    assert_eq!(h.secrets.value(SecretKey::TistorySession), None);

    login.log_in(tistory::SESSION);

    let kept = wait_for(|| h.secrets.value(SecretKey::TistorySession)).await;
    assert_eq!(kept.as_deref(), Some(tistory::SESSION));
    assert!(h.tistory.requests().await.is_empty());
}

/// 뒤에서 일어나는 일이 끝날 때까지 잠깐 기다린다.
async fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    for _ in 0..100 {
        if let Some(found) = probe() {
            return Some(found);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

#[tokio::test]
async fn choosing_a_blog_puts_its_name_in_the_config_file_and_keeps_the_rest() {
    let h = Harness::new().await;
    h.config.put(Config {
        ferry_page_id: Some("f0000000-0000-4000-8000-000000000001".into()),
        ..Config::default()
    });
    h.tistory.window.will_log_in(tistory::SESSION);
    h.tistory
        .my_blogs(200, fixture("tistory/my_blogs.json"))
        .await;

    let ferry = h.ferry();
    let blogs = ferry.connect_tistory().await.unwrap();
    ferry.choose_tistory_blog(&blogs[1]).unwrap();

    assert_eq!(
        h.config.value(),
        Config {
            ferry_page_id: Some("f0000000-0000-4000-8000-000000000001".into()),
            tistory_blog_name: Some("second-blog".into()),
            ..Config::default()
        }
    );
}
