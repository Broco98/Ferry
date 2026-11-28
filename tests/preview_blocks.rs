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

#[tokio::test]
async fn preview_nests_a_list_inside_the_item_it_belongs_to() {
    let h = Harness::with_notion_connected().await;
    for (block_id, file) in [
        (notion::POST_ID, "children_nested_list"),
        (
            "b0000000-0000-4000-8000-000000000003",
            "children_nested_list_outer",
        ),
        (
            "b0000000-0000-4000-8000-000000000010",
            "children_nested_list_inner",
        ),
        (
            "b0000000-0000-4000-8000-000000000004",
            "children_nested_list_second",
        ),
    ] {
        notion::children(&h.notion, block_id, fixture(&format!("notion/{file}.json"))).await;
    }

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 하위 목록은 바깥 항목의 li 안에 둔다. 글머리 모양은 깊이에 따라 disc → circle → square다.
    assert_eq!(
        preview.tistory_html,
        concat!(
            r#"<ul data-ke-list-type="disc">"#,
            r#"<li>바깥 항목<ol data-ke-list-type="decimal">"#,
            r#"<li>안쪽 번호 항목<ul data-ke-list-type="square"><li>가장 안쪽</li></ul></li>"#,
            r#"</ol></li>"#,
            r#"<li>바깥 둘째<ul data-ke-list-type="circle"><li>둘째의 안쪽</li></ul></li>"#,
            r#"</ul>"#,
        )
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}
