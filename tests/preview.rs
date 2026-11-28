//! `preview(글 링크)`: Notion에서 글을 읽어 티스토리 에디터 HTML로 돌려준다. 아무 데도 올리지 않는다.

mod support;

use ferry::core::Problem;
use support::{Harness, fixture, notion};

#[tokio::test]
async fn preview_turns_a_paragraph_into_tistory_editor_html() {
    let h = Harness::prepared().await;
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
    let h = Harness::prepared().await;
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
    let h = Harness::prepared().await;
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
    let h = Harness::prepared().await;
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
    let children_path = format!("/v1/blocks/{}/children", notion::POST_ID);
    let queries: Vec<_> = h
        .notion_requests_to("GET", &children_path)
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
    let h = Harness::prepared().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 글 속성 읽기와 블록 읽기, 모두 같은 헤더로 간다.
    let requests = h.notion_requests().await;
    assert_eq!(requests.len(), 2);
    for request in &requests {
        let header = |name: &str| {
            request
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
    let h = Harness::prepared().await;
    notion::fail_everything(&h.notion, 401, fixture("notion/error_401.json")).await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("`ferry connect notion`"), "{message}");
    assert!(!message.contains(support::NOTION_TOKEN), "{message}");
}

#[tokio::test]
async fn preview_of_a_post_ferry_cannot_see_says_what_to_check() {
    let h = Harness::prepared().await;
    notion::fail_everything(&h.notion, 404, fixture("notion/error_404.json")).await;

    let err = h.ferry().preview(notion::POST_LINK).await.unwrap_err();

    let message = err.to_string();
    assert!(message.contains("글을 찾지 못했다"), "{message}");
    assert!(message.contains("Ferry 연동"), "{message}");
}

#[tokio::test]
async fn preview_accepts_every_form_of_a_notion_post_link() {
    let links = [
        "https://www.notion.so/example-ws/Rust-a0000000000040008000000000000001",
        "https://www.notion.so/example-ws/Rust-a0000000000040008000000000000001?pvs=4",
        "https://www.notion.so/a0000000000040008000000000000001",
        "https://notion.so/Rust-%EA%B3%B5%EB%B6%80-a0000000000040008000000000000001",
        "https://app.notion.com/p/a0000000000040008000000000000001",
        "https://app.notion.com/p/Rust-a0000000000040008000000000000001",
        "https://app.notion.com/p/a0000000-0000-4000-8000-000000000001",
        "https://example-ws.notion.site/Rust-a0000000000040008000000000000001",
        "notion://www.notion.so/example-ws/Rust-a0000000000040008000000000000001",
        "https://www.notion.so/example-ws/Rust-a0000000000040008000000000000001#b00000000000400080000000000000aa",
        // 글 DB에서 '옆에서 보기'로 연 글
        "https://www.notion.so/example-ws/db000000000040008000000000000001?v=7e000000000040008000000000000001&p=a0000000000040008000000000000001&pm=s",
        "  <https://app.notion.com/p/Rust-a0000000000040008000000000000001>  ",
        "a0000000000040008000000000000001",
        "A0000000-0000-4000-8000-000000000001",
    ];
    let h = Harness::prepared().await;
    // 이 글 ID로 온 요청에만 답한다. 다른 ID로 가면 404가 되어 미리보기가 실패한다.
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_paragraph.json"),
    )
    .await;

    for link in links {
        let result = h.ferry().preview(link).await;
        assert!(result.is_ok(), "{link}: {:?}", result.err());
    }
    let children_path = format!("/v1/blocks/{}/children", notion::POST_ID);
    assert_eq!(
        h.notion_requests_to("GET", &children_path).await.len(),
        links.len()
    );
}

#[tokio::test]
async fn preview_refuses_links_that_are_not_a_post_without_asking_notion() {
    let cases = [
        (
            "https://www.notion.so/example-ws/db000000000040008000000000000001?v=7e000000000040008000000000000001",
            "글 DB 링크",
        ),
        (
            "https://www.notion.so/example-ws/Rust",
            "글 ID를 찾지 못했다",
        ),
        (
            "https://example.com/a0000000000040008000000000000001",
            "Notion 링크가 아니다",
        ),
        ("소유권 정리 글", "Notion 링크가 아니다"),
    ];
    let h = Harness::prepared().await;

    for (link, expected) in cases {
        let err = h.ferry().preview(link).await.unwrap_err();
        assert!(err.to_string().contains(expected), "{link}: {err}");
    }
    assert!(h.notion_requests().await.is_empty());
}

#[tokio::test]
async fn preview_lists_blocks_it_cannot_carry_instead_of_dropping_them_silently() {
    let h = Harness::prepared().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        fixture("notion/children_with_to_do.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    assert_eq!(
        preview.problems,
        [Problem::UnsupportedBlock {
            block_type: "to_do".into(),
            text: Some("할 일 하나".into()),
            after: None,
            inside: None,
        }]
    );
    assert_eq!(
        preview.tistory_html,
        [
            r#"<p data-ke-size="size16">앞 문단</p>"#,
            r#"<p data-ke-size="size16">뒤 문단</p>"#,
        ]
        .join("\n")
    );
}
