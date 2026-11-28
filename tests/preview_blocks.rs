//! `preview`가 규격의 블록을 모두 티스토리 에디터 HTML로 바꾸는지 본다.
//! 블록 종류마다 'Notion 응답 예시 → 기대 HTML'이다.

mod support;

use ferry::core::Preview;
use serde_json::json;
use support::{Harness, files::FakeFiles, fixture, notion};
use wiremock::ResponseTemplate;

/// 준비와 연결을 마친 컴퓨터에서, 블록 ID마다 그 자식 응답(`tests/fixtures/notion/{이름}.json`)을 걸고 글을 미리 본다.
async fn preview_with(children: &[(&str, &str)]) -> (Harness, Preview) {
    let h = Harness::ready_to_carry().await;
    for (block_id, name) in children {
        notion::children(&h.notion, block_id, fixture(&format!("notion/{name}.json"))).await;
    }
    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();
    (h, preview)
}

/// fixture의 가짜 블록 ID(`b0000000-0000-4000-8000-0000000000NN`).
fn block(n: u32) -> &'static str {
    // 테스트 안에서만 쓰므로 조금 새는 메모리는 상관없다.
    format!("b0000000-0000-4000-8000-{n:012x}").leak()
}

#[tokio::test]
async fn preview_turns_bulleted_and_numbered_items_into_tistory_lists() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_lists")]).await;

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
    let (_, preview) = preview_with(&[
        (notion::POST_ID, "children_nested_list"),
        (block(0x03), "children_nested_list_outer"),
        (block(0x10), "children_nested_list_inner"),
        (block(0x04), "children_nested_list_second"),
    ])
    .await;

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

#[tokio::test]
async fn preview_turns_a_quote_into_a_tistory_quote() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_quote")]).await;

    // Notion 인용은 왼쪽 세로줄 모양이라 티스토리의 슬라이스형(style2)으로 옮긴다.
    assert_eq!(
        preview.tistory_html,
        r#"<blockquote data-ke-style="style2">인용 첫 줄<br>둘째 줄<strong>굵게</strong></blockquote>"#
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_turns_code_into_a_tistory_code_block_with_its_language() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_code")]).await;

    // 하이라이트는 티스토리가 한다. Notion 언어 이름은 티스토리(highlight.js) 이름으로 바꾸고,
    // 바꿀 수 없는 이름은 언어 없음(plaintext)으로 둔다. 코드 캡션은 코드 바로 아래 문단이 된다.
    assert_eq!(
        preview.tistory_html,
        [
            concat!(
                r#"<pre class="rust" data-ke-language="rust" data-ke-type="codeblock"><code>"#,
                "fn main() {\n    println!(\"&lt;hi&gt; &amp; bye\");\n}",
                "</code></pre>",
            ),
            r#"<p data-ke-size="size16">main.rs</p>"#,
            concat!(
                r#"<pre class="cpp" data-ke-language="cpp" data-ke-type="codeblock"><code>"#,
                "int x = 1;\nint y = 2;",
                "</code></pre>",
            ),
            concat!(
                r#"<pre class="plaintext" data-ke-language="plaintext" data-ke-type="codeblock"><code>"#,
                "그냥 글",
                "</code></pre>",
            ),
            concat!(
                r#"<pre class="plaintext" data-ke-language="plaintext" data-ke-type="codeblock"><code>"#,
                "x = 1",
                "</code></pre>",
            ),
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_turns_a_divider_into_a_tistory_horizontal_rule() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_divider")]).await;

    assert_eq!(
        preview.tistory_html,
        [
            r#"<p data-ke-size="size16">위</p>"#,
            r#"<hr contenteditable="false" data-ke-type="horizontalRule" data-ke-style="style1">"#,
            r#"<p data-ke-size="size16">아래</p>"#,
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_turns_a_table_into_a_tistory_table_with_its_headers() {
    let (_, preview) = preview_with(&[
        (notion::POST_ID, "children_tables"),
        (block(0x20), "children_table_column_header"),
        (block(0x23), "children_table_row_header"),
    ])
    .await;

    // 행은 표 블록의 자식으로 읽는다. 첫 행 머리글은 thead의 th, 첫 열 머리글은 행마다 첫 칸의 th다.
    let table = r#"<table style="border-collapse: collapse; width: 100%;" data-ke-align="alignLeft" data-ke-style="style1">"#;
    assert_eq!(
        preview.tistory_html,
        [
            [
                table,
                "<thead><tr><th>언어</th><th>특징</th></tr></thead>",
                "<tbody><tr><td><strong>Rust</strong></td><td></td></tr></tbody>",
                "</table>",
            ]
            .concat(),
            [
                table,
                "<tbody>",
                "<tr><th>Rust</th><td>빠르다<br>안전하다</td></tr>",
                "<tr><th>Go</th><td>단순하다</td></tr>",
                "</tbody>",
                "</table>",
            ]
            .concat(),
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_shows_images_with_captions_at_their_notion_address() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_images")]).await;

    // 미리보기는 그림을 올리지 않으므로 그림 자리표시자 대신 Notion 그림 주소의 `img`를 쓴다.
    // 그 밖의 모양은 나를 때와 같다: 캡션은 그림 바로 아래 문단이다.
    assert_eq!(
        preview.tistory_html,
        [
            concat!(
                r#"<img src="https://files.example.com/secure/00000000-0000-4000-8000-00000000000a/"#,
                r#"f1000000-0000-4000-8000-000000000001/ownership.png"#,
                r#"?X-Amz-Algorithm=AWS4-HMAC-SHA256&amp;X-Amz-Expires=3600&amp;X-Amz-Signature=fake">"#,
            ),
            r#"<p data-ke-size="size16">소유권 <em>그림</em></p>"#,
            r#"<img src="https://cdn.example.com/photos/rust.jpg">"#,
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_turns_a_callout_into_a_tistory_box_quote_without_icon_or_color() {
    let (_, preview) = preview_with(&[
        (notion::POST_ID, "children_callouts"),
        (block(0x38), "children_callout_inside"),
    ])
    .await;

    // 콜아웃 안의 문단은 같은 상자 안의 줄로 잇는다.
    assert_eq!(
        preview.tistory_html,
        [
            r#"<blockquote data-ke-style="style3">주의: 빌림은 한 번에 하나만 가변이다.</blockquote>"#,
            r#"<blockquote data-ke-style="style3">알아 둘 것<br>첫째 문단<br><strong>둘째</strong> 문단</blockquote>"#,
            r#"<blockquote data-ke-style="style3">아이콘 없음</blockquote>"#,
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_turns_a_bookmark_into_a_one_line_link_paragraph() {
    let (_, preview) = preview_with(&[(notion::POST_ID, "children_bookmarks")]).await;

    // Notion API의 북마크에는 제목이 없다. 캡션이 있으면 캡션을, 없으면 주소를 링크 글자로 쓴다.
    // 링크가 같은 글자 토막이 이어지면 링크 하나로 묶는다.
    assert_eq!(
        preview.tistory_html,
        [
            concat!(
                r#"<p data-ke-size="size16"><a href="https://blog.example.com/posts/ownership">"#,
                "https://blog.example.com/posts/ownership</a></p>",
            ),
            concat!(
                r#"<p data-ke-size="size16"><a href="https://blog.example.com/posts/borrow?a=1&amp;b=2">"#,
                r#"소유권 <strong>정리</strong></a></p>"#,
            ),
        ]
        .join("\n")
    );
    assert!(preview.problems.is_empty(), "{:?}", preview.problems);
}

#[tokio::test]
async fn preview_lists_every_unsupported_block_with_where_to_find_it() {
    let (h, preview) = preview_with(&[(notion::POST_ID, "children_unsupported")]).await;

    // 단서는 블록의 앞부분 글자(30자), 주소, 제목, 수식, 파일 이름 가운데 블록에 있는 것이다.
    // 블록에 그런 것이 없으면 바로 앞 블록의 단서를 `after`로 준다.
    let after_pdf = "https://files.example.com/paper.pdf";
    let after_link = "https://code.example.com/example/repo/pull/1";
    assert_eq!(
        serde_json::to_value(&preview.problems).unwrap(),
        json!([
            { "kind": "unsupported_block", "block_type": "toggle", "text": "접힌 설명 이 토글 안에는 소유권을 넘기는 세 가지 방…" },
            { "kind": "unsupported_block", "block_type": "equation", "text": "a^2 + b^2 = c^2" },
            { "kind": "unsupported_block", "block_type": "embed", "text": "https://player.example.com/v/1" },
            { "kind": "unsupported_block", "block_type": "to_do", "text": "할 일 하나" },
            { "kind": "unsupported_block", "block_type": "column_list", "after": "할 일 하나" },
            { "kind": "unsupported_block", "block_type": "child_page", "text": "하위 페이지" },
            { "kind": "unsupported_block", "block_type": "child_database", "text": "하위 DB" },
            { "kind": "unsupported_block", "block_type": "video", "text": "https://video.example.com/watch/1" },
            { "kind": "unsupported_block", "block_type": "file", "text": "notes.zip" },
            { "kind": "unsupported_block", "block_type": "pdf", "text": after_pdf },
            { "kind": "unsupported_block", "block_type": "synced_block", "after": after_pdf },
            { "kind": "unsupported_block", "block_type": "link_preview", "text": after_link },
            { "kind": "unsupported_block", "block_type": "table_of_contents", "after": after_link },
            { "kind": "unsupported_block", "block_type": "breadcrumb", "after": after_link },
            // API가 다루지 못하는 블록은 Notion이 알려 준 종류로 보인다.
            { "kind": "unsupported_block", "block_type": "button", "after": after_link },
            { "kind": "unsupported_block", "block_type": "toggle_heading_3", "text": "접히는 제목" },
            { "kind": "unsupported_block", "block_type": "heading_4", "text": "작은 제목" },
            { "kind": "unsupported_block", "block_type": "tab", "after": "작은 제목" },
            { "kind": "unsupported_block", "block_type": "link_to_page", "after": "작은 제목" },
            // 주소를 넣지 않은 빈 북마크는 옮길 것이 없다.
            { "kind": "unsupported_block", "block_type": "bookmark", "after": "작은 제목" },
        ])
    );
    assert_eq!(
        preview.tistory_html,
        r#"<p data-ke-size="size16">들어가며</p>"#
    );
    // 지원하지 않는 블록 안으로는 내려가지 않는다(토글, 열, 하위 페이지, 동기화 블록, 토글 제목, 탭).
    assert_eq!(h.notion_block_reads().await.len(), 1);
}

#[tokio::test]
async fn preview_finds_unsupported_blocks_nested_inside_supported_ones() {
    let (h, preview) = preview_with(&[
        (notion::POST_ID, "children_nested_unsupported"),
        (block(0x80), "children_nested_unsupported_list"),
        (block(0x84), "children_nested_unsupported_list_item"),
        (block(0x81), "children_nested_unsupported_callout"),
        (block(0x82), "children_nested_unsupported_paragraph"),
        (block(0x83), "children_nested_unsupported_quote"),
    ])
    .await;

    // 목록 항목 아래에는 목록 항목만, 인용·콜아웃 안에는 문단만 둘 수 있다. 문단 아래 들여쓴 블록은 둘 수 없다.
    // 다른 블록 안에 든 블록은 `inside`로 그 바깥 블록의 단서를 준다.
    assert_eq!(
        serde_json::to_value(&preview.problems).unwrap(),
        json!([
            { "kind": "unsupported_block", "block_type": "to_do", "text": "저지방으로", "inside": "우유" },
            { "kind": "unsupported_block", "block_type": "to_do", "text": "계란 사기", "inside": "장보기" },
            { "kind": "unsupported_block", "block_type": "toggle", "text": "더 보기", "inside": "알아 둘 것" },
            { "kind": "unsupported_block", "block_type": "code", "text": "let x = 1;", "inside": "알아 둘 것" },
            { "kind": "unsupported_block", "block_type": "paragraph", "text": "들여쓴 문단", "inside": "들여쓴 문단의 부모" },
            { "kind": "unsupported_block", "block_type": "divider", "after": "인용 둘째 줄", "inside": "인용" },
        ])
    );
    assert_eq!(
        preview.tistory_html,
        [
            r#"<ul data-ke-list-type="disc"><li>장보기<ul data-ke-list-type="circle"><li>우유</li></ul></li></ul>"#,
            r#"<blockquote data-ke-style="style3">알아 둘 것<br>첫 줄</blockquote>"#,
            r#"<p data-ke-size="size16">들여쓴 문단의 부모</p>"#,
            r#"<blockquote data-ke-style="style2">인용<br>인용 둘째 줄</blockquote>"#,
        ]
        .join("\n")
    );
    // 콜아웃 안의 토글 안으로는 내려가지 않는다. 그 밖의 바깥 블록은 모두 읽는다.
    assert_eq!(h.notion_block_reads().await.len(), 6);
    let toggle_children = format!("/v1/blocks/{}/children", block(0x87));
    assert!(
        h.notion_requests()
            .await
            .iter()
            .all(|r| r.url.path() != toggle_children)
    );
}

#[tokio::test]
async fn preview_lists_images_in_a_format_tistory_does_not_take() {
    let files = FakeFiles::start().await;
    // 확장자가 없는 바깥 주소 그림은 내려받아 실제 형식으로 본다. 이 그림은 내려받지 못한다.
    files
        .respond("/photo-123", ResponseTemplate::new(404))
        .await;
    let h = Harness::ready_to_carry().await;
    notion::children(
        &h.notion,
        notion::POST_ID,
        files.notion_children("children_image_formats.json"),
    )
    .await;

    let preview = h.ferry().preview(notion::POST_LINK).await.unwrap();

    // 형식은 주소 경로의 확장자로 본다(query는 보지 않는다). 티스토리가 받는 것은
    // JPG, JPEG, PNG, GIF, BMP, WEBP, TIFF, TIF, JFIF, JPE, ICO뿐이다.
    // 확장자가 없는 그림은 그것만 내려받아 본다. 내려받지 못해 형식을 알 수 없는 그림도 알린다(`format`이 null).
    assert_eq!(
        serde_json::to_value(&preview.problems).unwrap(),
        json!([
            { "kind": "unsupported_image_format", "format": "svg", "file_name": "borrow.svg" },
            { "kind": "unsupported_image_format", "format": "heic", "file_name": "아침.HEIC", "caption": "아침 사진" },
            { "kind": "unsupported_image_format", "format": null, "file_name": "photo-123" },
        ])
    );
    // 미리보기에는 그림이 모두 보인다.
    assert_eq!(preview.tistory_html.matches("<img ").count(), 6);
    let downloads: Vec<String> = files
        .requests()
        .await
        .iter()
        .map(|r| r.url.path().to_owned())
        .collect();
    assert_eq!(downloads, ["/photo-123"]);
}
