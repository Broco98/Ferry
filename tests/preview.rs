//! `preview(글 링크)`: Notion에서 글을 읽어 티스토리 에디터 HTML로 돌려준다. 아무 데도 올리지 않는다.

mod support;

use support::{Harness, fixture, notion};

#[tokio::test]
async fn preview_turns_a_paragraph_into_tistory_editor_html() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(
        preview.tistory_html,
        r#"<p data-ke-size="size16">소유권은 값마다 주인이 하나라는 규칙이다.</p>"#
    );
}

#[tokio::test]
async fn preview_turns_headings_1_to_3_into_tistory_headings() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_headings.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 티스토리 에디터의 제목1·2·3은 h2·h3·h4다(h1은 글 제목 자리).
    assert_eq!(
        preview.tistory_html,
        [
            r#"<h2 data-ke-size="size26">소유권</h2>"#,
            r#"<h3 data-ke-size="size23">들어가며</h3>"#,
            r#"<h4 data-ke-size="size20">빌림</h4>"#,
            r#"<p data-ke-size="size16">값을 넘기면 주인도 넘어간다.</p>"#,
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_keeps_bold_italic_underline_strikethrough_code_and_links() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_formatting.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 글자 색과 블록 배경색은 규격에 없어서 버린다.
    assert_eq!(
        preview.tistory_html,
        [
            concat!(
                r#"<p data-ke-size="size16">Rust의 <strong>소유권</strong>은 "#,
                r#"<code>let x = 5;</code><em><u><s>처럼 </s></u></em>"#,
                r#"<a href="https://doc.example.com/book/">공식 문서</a></p>"#,
            ),
            concat!(
                r#"<p data-ke-size="size16">a &lt; b &amp;&amp; c &gt; d<br>둘째 줄 "#,
                r#"<a href="https://doc.example.com/search?q=&quot;rust&quot;&amp;lang=ko"><strong>검색</strong></a></p>"#,
            ),
            r#"<p data-ke-size="size16">&nbsp;</p>"#,
        ]
        .join("\n")
    );
}
