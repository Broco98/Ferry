//! `preview`가 규격의 블록을 모두 티스토리 에디터 HTML로 바꾸는지 본다.
//! 블록 종류마다 'Notion 응답 예시 → 기대 HTML'이다.

mod support;

use support::{Harness, fixture, notion};

#[tokio::test]
async fn preview_turns_bulleted_and_numbered_items_into_tistory_lists() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_lists.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 형제로 이어진 항목이 목록 하나가 된다. 번호 목록이 3에서 시작하면 그대로 둔다.
    assert_eq!(
        preview.tistory_html,
        [
            r#"<ul data-ke-list-type="disc"><li>사과</li><li>배</li></ul>"#,
            r#"<ol data-ke-list-type="decimal"><li>씻는다</li><li>자른다</li></ol>"#,
            r#"<p data-ke-size="size16">끝</p>"#,
            r#"<ol start="3" data-ke-list-type="decimal"><li>다시 시작</li></ol>"#,
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}
