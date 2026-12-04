//! 글 본문의 블록: 서버가 아는 블록은 받고, 블록 안에 둘 수 없는 것은 거절한다.
//!
//! 지원 블록과 글자 서식이 모두 든 본문은 `tests/fixtures/all-blocks.json`이다.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 새 초안을 만들고 그 응답(JSON)을 돌려준다.
async fn 새_초안(h: &Harness, owner: &Session) -> Value {
    let reply = h.post("/api/posts").session(owner).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

fn 글_주소(post: &Value) -> String {
    format!("/api/posts/{}", post["id"].as_str().unwrap())
}

#[sqlx::test]
async fn 지원하는_모든_블록과_글자_서식이_든_글을_저장하면_받아들이고_그대로_돌려준다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let body = fixture("all-blocks.json");

    let saved = h
        .put(&글_주소(&post))
        .session(&owner)
        .json(json!({ "title": "모든 블록", "body": body, "version": post["version"] }))
        .await;

    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let reopened = h.get(&글_주소(&post)).session(&owner).await.json();
    assert_eq!(reopened["body"], body);
}

/// 본문을 저장하려다 `validation`으로 거절당하고, 글은 그대로인지 본다.
async fn 저장하지_못한다(h: &Harness, owner: &Session, post: &Value, body: Value) {
    let reply = h
        .put(&글_주소(post))
        .session(owner)
        .json(json!({ "title": "고친 제목", "body": body, "version": post["version"] }))
        .await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "{body}: {}",
        reply.text()
    );
    assert_eq!(reply.error_code(), "validation", "{body}");
    let now = h.get(&글_주소(post)).session(owner).await.json();
    assert_eq!(&now, post, "거절한 저장은 글을 바꾸지 않는다: {body}");
}

fn 문서(blocks: Value) -> Value {
    json!({ "type": "doc", "content": blocks })
}

fn 문단(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn 제목(text: &str) -> Value {
    json!({ "type": "heading", "attrs": { "level": 2 }, "content": [{ "type": "text", "text": text }] })
}

fn 항목(content: Value) -> Value {
    json!({ "type": "listItem", "content": content })
}

fn 글머리_목록(items: Value) -> Value {
    json!({ "type": "bulletList", "content": items })
}

#[sqlx::test]
async fn 목록_항목은_문단으로_시작하고_그_아래에는_하위_목록만_둔다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let 항목_안의_제목 = 문서(json!([글머리_목록(json!([항목(json!([
        문단("항목"),
        제목("제목")
    ]))]))]));
    let 항목_안의_두_번째_문단 = 문서(json!([글머리_목록(json!([항목(json!([
        문단("첫 문단"),
        문단("둘째 문단")
    ]))]))]));
    let 하위_목록으로_시작하는_항목 = 문서(json!([{
        "type": "orderedList",
        "attrs": { "start": 1 },
        "content": [항목(json!([글머리_목록(json!([항목(json!([문단("안")]))]))]))]
    }]));
    let 빈_항목 = 문서(json!([글머리_목록(json!([{ "type": "listItem" }]))]));
    let 목록_안의_문단 = 문서(json!([글머리_목록(json!([문단("항목 아님")]))]));
    let 목록_밖의_항목 = 문서(json!([항목(json!([문단("항목")]))]));
    let 글자인_첫_번호 = 문서(json!([{
        "type": "orderedList",
        "attrs": { "start": "셋" },
        "content": [항목(json!([문단("항목")]))]
    }]));

    for body in [
        항목_안의_제목,
        항목_안의_두_번째_문단,
        하위_목록으로_시작하는_항목,
        빈_항목,
        목록_안의_문단,
        목록_밖의_항목,
        글자인_첫_번호,
    ] {
        저장하지_못한다(&h, &owner, &post, body).await;
    }
}

#[sqlx::test]
async fn 인용과_콜아웃_안에는_문단만_둔다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    for kind in ["blockquote", "callout"] {
        let 안의_제목 = 문서(json!([{ "type": kind, "content": [문단("문단"), 제목("제목")] }]));
        let 안의_목록 = 문서(json!([{
            "type": kind,
            "content": [글머리_목록(json!([항목(json!([문단("항목")]))]))]
        }]));
        let 안의_인용 = 문서(json!([{
            "type": kind,
            "content": [{ "type": "blockquote", "content": [문단("겹친 인용")] }]
        }]));
        let 안의_맨_글자 =
            문서(json!([{ "type": kind, "content": [{ "type": "text", "text": "글자" }] }]));

        for body in [안의_제목, 안의_목록, 안의_인용, 안의_맨_글자] {
            저장하지_못한다(&h, &owner, &post, body).await;
        }
    }
}

#[sqlx::test]
async fn 코드_블록에는_서식_없는_글자만_두고_언어는_글자다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    let 코드 = |attrs: Value, content: Value| {
        문서(json!([{ "type": "codeBlock", "attrs": attrs, "content": content }]))
    };
    let 굵은_코드 = 코드(
        json!({ "language": "rust" }),
        json!([{ "type": "text", "text": "fn", "marks": [{ "type": "bold" }] }]),
    );
    let 링크_건_코드 = 코드(
        json!({ "language": null }),
        json!([{ "type": "text", "text": "주소", "marks": [{ "type": "link", "attrs": { "href": "https://example.com" } }] }]),
    );
    let 코드_안의_줄바꿈_노드 = 코드(
        json!({ "language": null }),
        json!([{ "type": "text", "text": "한 줄" }, { "type": "hardBreak" }]),
    );
    let 코드_안의_문단 = 코드(json!({ "language": null }), json!([문단("문단")]));
    let 숫자인_언어 = 코드(
        json!({ "language": 3 }),
        json!([{ "type": "text", "text": "x" }]),
    );

    for body in [
        굵은_코드,
        링크_건_코드,
        코드_안의_줄바꿈_노드,
        코드_안의_문단,
        숫자인_언어,
    ] {
        저장하지_못한다(&h, &owner, &post, body).await;
    }
}

fn 표(rows: Value) -> Value {
    문서(json!([{ "type": "table", "content": rows }]))
}

fn 칸(attrs: Value, content: Value) -> Value {
    json!({ "type": "tableCell", "attrs": attrs, "content": content })
}

fn 보통_칸(text: &str) -> Value {
    칸(
        json!({ "colspan": 1, "rowspan": 1, "colwidth": null }),
        json!([문단(text)]),
    )
}

#[sqlx::test]
async fn 표_칸에는_문단만_두고_칸을_합칠_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;
    let 행 = |cells: Value| json!({ "type": "tableRow", "content": cells });
    let 보통_속성 = json!({ "colspan": 1, "rowspan": 1, "colwidth": null });

    let 칸_안의_목록 = 표(json!([행(json!([칸(
        보통_속성.clone(),
        json!([글머리_목록(json!([항목(json!([문단("항목")]))]))])
    )]))]));
    let 칸_안의_제목 = 표(json!([행(json!([칸(
        보통_속성.clone(),
        json!([제목("제목")])
    )]))]));
    let 가로로_합친_칸 = 표(json!([
        행(json!([칸(
            json!({ "colspan": 2, "rowspan": 1, "colwidth": null }),
            json!([문단("합친 칸")])
        )])),
        행(json!([보통_칸("아래 하나"), 보통_칸("아래 둘")]))
    ]));
    let 세로로_합친_칸 = 표(json!([
        행(json!([
            칸(
                json!({ "colspan": 1, "rowspan": 2, "colwidth": null }),
                json!([문단("합친 칸")])
            ),
            보통_칸("오른쪽 위")
        ])),
        행(json!([보통_칸("오른쪽 아래")]))
    ]));
    let 행_없이_칸 = 표(json!([보통_칸("칸")]));
    let 행_안의_문단 = 표(json!([행(json!([문단("칸 아님")]))]));
    let 표_밖의_행 = 문서(json!([행(json!([보통_칸("칸")]))]));

    for body in [
        칸_안의_목록,
        칸_안의_제목,
        가로로_합친_칸,
        세로로_합친_칸,
        행_없이_칸,
        행_안의_문단,
        표_밖의_행,
    ] {
        저장하지_못한다(&h, &owner, &post, body).await;
    }
}

#[sqlx::test]
async fn 지원하지_않는_블록은_여전히_거절한다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let post = 새_초안(&h, &owner).await;

    // 스펙의 "범위 밖": 토글, 할 일 목록, 수식, 임베드. 그리고 Tiptap에 있지만 켜지 않은 노드.
    for kind in [
        "details",
        "taskList",
        "mathematics",
        "youtube",
        "mention",
        "emoji",
    ] {
        let body = 문서(json!([{ "type": kind, "content": [문단("안")] }]));
        저장하지_못한다(&h, &owner, &post, body).await;
    }
    let 구분선_안의_글자 = 문서(
        json!([{ "type": "horizontalRule", "content": [{ "type": "text", "text": "선" }] }]),
    );
    저장하지_못한다(&h, &owner, &post, 구분선_안의_글자).await;
}
