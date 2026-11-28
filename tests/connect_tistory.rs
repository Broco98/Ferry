//! `ferry connect tistory`의 연결 로직: Ferry 전용 Chrome 창에서 broco가 카카오로 로그인하면
//! 티스토리 세션 쿠키를 키체인에 넣고, 내 블로그 목록에서 고른 블로그 이름을 설정 파일에 둔다.

mod support;

use ferry::secrets::SecretKey;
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
