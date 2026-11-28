//! 티스토리 세션 확인: 해가 없는 요청(카테고리 목록)으로 세션이 살아 있는지 보고, 끊겼으면 '끊김'으로 알려 준다.

mod support;

use ferry::{config::Config, core::TistoryConnection};
use support::{Harness, tistory, tistory::FakeTistory};
use wiremock::ResponseTemplate;

#[tokio::test]
async fn tistory_session_is_alive_when_the_category_list_answers() {
    let h = Harness::new().await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::category_list())
        .await;

    let connection = h.ferry().tistory_connection().await.unwrap();

    assert_eq!(
        connection,
        TistoryConnection::Connected {
            blog_name: "example-blog".into()
        }
    );
    let requests = h.tistory.requests().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method.as_str(), "GET");
    assert_eq!(
        requests[0].url.path(),
        "/example-blog.tistory.com/manage/category.json"
    );
    assert_eq!(
        requests[0].headers.get("cookie").unwrap(),
        "TSSESSION=test-tistory-session"
    );
}

#[tokio::test]
async fn tistory_session_is_disconnected_when_tistory_sends_the_login_page_instead() {
    // 세션 끊김 신호 세 가지: 로그인 화면으로 가는 302, 401, 200인데 본문이 로그인 화면 HTML.
    for expired in [
        FakeTistory::redirect_to_login(tistory::BLOG),
        ResponseTemplate::new(401),
        FakeTistory::login_page(),
    ] {
        let h = Harness::new().await;
        h.mark_tistory_connected();
        h.tistory.category_json(tistory::BLOG, expired).await;

        let connection = h.ferry().tistory_connection().await.unwrap();

        assert_eq!(
            connection,
            TistoryConnection::Disconnected {
                blog_name: "example-blog".into()
            }
        );
        // 로그인 화면으로 따라가지 않는다(가짜 서버 밖으로 나가지 않는다).
        assert_eq!(h.tistory.requests().await.len(), 1);
        // 세션을 사람 없이 다시 받지 않는다: 창도 띄우지 않는다.
        assert_eq!(h.tistory.window.opened(), 0);
    }
}

#[tokio::test]
async fn tistory_session_is_disconnected_without_asking_tistory_when_the_keychain_has_none() {
    // 블로그는 골랐지만 키체인에 세션이 없다(예: 다른 컴퓨터에서 설정 파일만 옮겨 왔다).
    let h = Harness::new().await;
    h.config.put(Config {
        tistory_blog_name: Some(tistory::BLOG.into()),
        ..Config::default()
    });

    let connection = h.ferry().tistory_connection().await.unwrap();

    assert_eq!(
        connection,
        TistoryConnection::Disconnected {
            blog_name: "example-blog".into()
        }
    );
    assert!(h.tistory.requests().await.is_empty());
}

#[tokio::test]
async fn tistory_is_not_connected_on_a_computer_that_has_not_chosen_a_blog() {
    let h = Harness::new().await;

    let connection = h.ferry().tistory_connection().await.unwrap();

    assert_eq!(connection, TistoryConnection::NotConnected);
    assert!(h.tistory.requests().await.is_empty());
}

#[tokio::test]
async fn tistory_403_is_not_taken_as_disconnected() {
    // 403은 한도·세션·추가 인증 가운데 무엇 때문인지 알 수 없다(조사 문서). 끊김으로 단정하지 않는다.
    let h = Harness::new().await;
    h.mark_tistory_connected();
    h.tistory
        .category_json(tistory::BLOG, ResponseTemplate::new(403))
        .await;

    let err = h.ferry().tistory_connection().await.unwrap_err();

    assert!(err.to_string().contains("403"), "{err}");
    assert_eq!(h.tistory.requests().await.len(), 1);
}
