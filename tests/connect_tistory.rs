//! `ferry connect tistory`의 연결 로직: Ferry 전용 Chrome 창에서 broco가 카카오로 로그인하면
//! 티스토리 세션 쿠키를 키체인에 넣고, 내 블로그 목록에서 고른 블로그 이름을 설정 파일에 둔다.

mod support;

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
