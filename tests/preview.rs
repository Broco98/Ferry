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

#[tokio::test]
async fn preview_reads_every_page_when_notion_splits_the_blocks() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_page1.json"),
    )
    .await;
    notion::children_after(
        &h.notion,
        notion::POST_ID,
        "cursor-2",
        fixture("notion/children_page2.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(
        preview.tistory_html,
        [
            r#"<h3 data-ke-size="size23">첫 쪽</h3>"#,
            r#"<p data-ke-size="size16">앞부분</p>"#,
            r#"<p data-ke-size="size16">뒷부분</p>"#,
        ]
        .join("\n")
    );
    let queries: Vec<_> = h
        .notion_requests()
        .await
        .iter()
        .map(|r| r.url.query().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(
        queries,
        ["page_size=100", "page_size=100&start_cursor=cursor-2"]
    );
}

#[tokio::test]
async fn preview_reads_with_the_stored_token_and_a_fixed_notion_version() {
    let h = Harness::with_notion_connected().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    h.ferry().preview(notion::POST_LINK).await.unwrap();

    let requests = h.notion_requests().await;
    assert_eq!(requests.len(), 1);
    let header = |name: &str| {
        requests[0]
            .headers
            .get(name)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(header("authorization"), "Bearer test-notion-token");
    assert_eq!(header("notion-version"), "2026-03-11");
}

#[tokio::test]
async fn preview_without_notion_connection_says_to_run_ferry_connect_notion() {
    let h = Harness::new().await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    assert!(err.to_string().contains("`ferry connect notion`"), "{err}");
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn preview_with_a_rejected_token_says_to_connect_notion_again() {
    let h = Harness::with_notion_connected().await;
    notion::fail_everything(&h.notion, 401, fixture("notion/error_401.json")).await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("`ferry connect notion`"), "{message}");
    assert!(!message.contains(support::NOTION_TOKEN), "{message}");
}

#[tokio::test]
async fn preview_of_a_post_ferry_cannot_see_says_what_to_check() {
    let h = Harness::with_notion_connected().await;
    notion::fail_everything(&h.notion, 404, fixture("notion/error_404.json")).await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("글을 찾지 못했다"), "{message}");
    assert!(message.contains("Ferry 연동"), "{message}");
}
