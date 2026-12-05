//! 관리 화면 내기.

mod support;

use axum::http::StatusCode;
use sqlx::PgPool;
use support::*;

#[sqlx::test]
async fn 서버는_빌드한_관리_화면을_admin에서_낸다(pool: PgPool) {
    let h = Harness::new(pool).await;

    for path in ["/admin", "/admin/"] {
        let reply = h.get(path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert!(
            reply.text().contains(ADMIN_INDEX_MARK),
            "{path}: {}",
            reply.text()
        );
    }

    let script = h.get("/admin/assets/app.js").await;
    assert_eq!(script.status, StatusCode::OK);
    assert_eq!(script.text(), "console.log('ferry')");
}

#[sqlx::test]
async fn 관리_화면의_모르는_하위_경로는_index_html로_돌린다(pool: PgPool) {
    let h = Harness::new(pool).await;

    for path in [
        "/admin/login",
        "/admin/cards/0190a1b2-c3d4",
        "/admin/settings/",
    ] {
        let reply = h.get(path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert!(
            reply.text().contains(ADMIN_INDEX_MARK),
            "{path}: {}",
            reply.text()
        );
    }
}
