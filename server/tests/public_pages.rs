//! 공개 페이지: 홈의 공개 글 목록, 공개 글, 404 페이지. 독자는 로그인하지 않고 연다.

mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 맨 위 카테고리를 만들고 그 ID를 돌려준다.
async fn 카테고리(h: &Harness, owner: &Session, name: &str) -> String {
    let reply = h
        .post("/api/categories")
        .session(owner)
        .json(json!({ "name": name }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()["id"].as_str().unwrap().to_owned()
}

/// 제목, 본문, 카테고리를 넣어 저장한 초안.
async fn 초안(h: &Harness, owner: &Session, title: &str, body: Value, category: &str) -> Value {
    let created = h.post("/api/posts").session(owner).await.json();
    let id = created["id"].as_str().unwrap();
    let reply = h
        .put(&format!("/api/posts/{id}"))
        .session(owner)
        .json(json!({
            "title": title,
            "body": body,
            "category_id": category,
            "version": created["version"],
        }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 글을 만들어 발행하고, 발행한 글을 돌려준다.
async fn 공개_글(
    h: &Harness,
    owner: &Session,
    title: &str,
    body: Value,
    category: &str,
) -> Value {
    let post = 초안(h, owner, title, body, category).await;
    let id = post["id"].as_str().unwrap();
    let reply = h
        .post(&format!("/api/posts/{id}/publish"))
        .session(owner)
        .json(json!({ "version": post["version"] }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()
}

/// 글자 하나만 든 본문.
fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

/// 페이지의 글 목록: 글 주소로 가는 링크마다 (글자, 주소).
fn 글_목록(page: &Page) -> Vec<(String, String)> {
    let texts = page.texts("a[href^='/posts/']");
    let hrefs = page.attrs("a[href^='/posts/']", "href");
    texts.into_iter().zip(hrefs).collect()
}

#[sqlx::test]
async fn 홈에는_블로그_이름과_블로그_소개와_공개_글이_최근_발행일_순으로_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", 본문("하나"), &category).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "둘째 글", 본문("둘"), &category).await;
    초안(&h, &owner, "쓰는 중인 글", 본문("셋"), &category).await;

    let reply = h.get("/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("h1"), [BLOG_NAME]);
    assert!(page.text().contains(BLOG_DESCRIPTION), "{}", page.source);
    assert_eq!(
        글_목록(&page),
        [
            ("둘째 글".to_owned(), "/posts/2".to_owned()),
            ("첫 글".to_owned(), "/posts/1".to_owned()),
        ]
    );
    assert_eq!(page.attrs("time", "datetime"), ["2026-12-05", "2026-12-04"]);
    assert!(!page.text().contains("쓰는 중인 글"));
}

#[sqlx::test]
async fn 홈의_공개_글_목록은_한_페이지에_20개씩_나뉜다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    // 같은 날 발행한 21개: 나중에 발행한 글이 위다.
    for n in 1..=21 {
        공개_글(&h, &owner, &format!("글 {n}"), 본문("본문"), &category).await;
    }

    let first = h.get("/").await.page();
    let second = h.get("/?page=2").await.page();

    let titles =
        |page: &Page| -> Vec<String> { 글_목록(page).into_iter().map(|(t, _)| t).collect() };
    let expected: Vec<String> = (2..=21).rev().map(|n| format!("글 {n}")).collect();
    assert_eq!(titles(&first), expected);
    assert_eq!(first.attrs("a[rel='next']", "href"), ["/?page=2"]);
    assert!(first.attrs("a[rel='prev']", "href").is_empty());
    assert_eq!(titles(&second), ["글 1"]);
    assert_eq!(second.attrs("a[rel='prev']", "href"), ["/"]);
    assert!(second.attrs("a[rel='next']", "href").is_empty());
    assert_eq!(h.get("/?page=1").await.text(), h.get("/").await.text());
    for missing in ["/?page=3", "/?page=0", "/?page=abc"] {
        assert_eq!(
            h.get(missing).await.status,
            StatusCode::NOT_FOUND,
            "{missing}"
        );
    }
}

#[sqlx::test]
async fn 초안과_없는_번호는_로그인한_주인이_열어도_같은_404_페이지다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "공개 글", 본문("하나"), &category).await;
    // 초안에는 글 번호가 없다. 다음 번호(2)로 열어 본다.
    초안(&h, &owner, "숨은 초안", 본문("둘"), &category).await;
    let missing = h.get("/posts/999").await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let page = missing.page();
    assert!(page.text().contains("없는 페이지"), "{}", page.source);

    for path in [
        "/posts/2",
        "/posts/0",
        "/posts/01",
        "/posts/abc",
        "/posts/",
        "/없는/주소",
    ] {
        for session in [None, Some(&owner)] {
            let call = h.get(path);
            let reply = match session {
                Some(s) => call.session(s).await,
                None => call.await,
            };
            assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
            assert_eq!(reply.page().source, page.source, "{path}");
        }
    }
}

/// `all-blocks.json`을 발행했을 때 공개 페이지에 나와야 할 본문 HTML. 손으로 적었다.
///
/// - 제목 1~3단계는 `<h2>`~`<h4>`(글 제목이 `<h1>`이다)
/// - 서식은 바깥부터 굵게 > 기울임 > 밑줄 > 취소선 > 인라인 코드, 줄바꿈은 `<br>`
/// - 주소가 같은 링크 토막은 `<a>` 하나로 묶는다
/// - 글자와 주소는 모두 이스케이프한다
const ALL_BLOCKS_HTML: &str = concat!(
    "<h2>제목 1단계</h2>\n",
    "<p>보통 글자, <strong>굵게</strong>, <em>기울임</em>, <u>밑줄</u>, <s>취소선</s>, ",
    "<code>인라인 코드</code>, <strong><em>굵은 기울임</em></strong><br>줄바꿈 뒤 ",
    "<a href=\"https://example.com/글?a=1&amp;b=2\">링크<strong> 안의 굵은 글자</strong></a>, ",
    "<a href=\"mailto:broco@example.com\">메일</a></p>\n",
    "<h3>제목 2단계</h3>\n",
    "<h4>제목 3단계</h4>\n",
    "<ul><li>글머리 하나<ul><li>안의 글머리</li></ul><ol><li>안의 번호</li></ol></li>",
    "<li><strong>글머리 둘</strong></li></ul>\n",
    "<ol start=\"3\"><li>셋째부터 세는 번호</li><li></li></ol>\n",
    "<blockquote><p>인용 첫 문단</p><p>인용 둘째 문단, <em>기울임</em></p></blockquote>\n",
    "<aside data-callout><p><strong>콜아웃</strong>: 눈에 띄게 둘 말</p><p>콜아웃 둘째 문단</p></aside>\n",
    "<div data-code-block><div data-code-language>rust</div><pre><code>fn main() {\n",
    "    println!(&quot;&lt;안녕&gt; &amp; &#39;ferry&#39;&quot;);\n",
    "}</code></pre></div>\n",
    "<div data-code-block><pre><code>언어를 고르지 않은 코드</code></pre></div>\n",
    "<div data-code-block><div data-code-language>plaintext</div><pre><code></code></pre></div>\n",
    "<hr>\n",
    "<div data-table><table>",
    "<thead><tr><th><p>머리글 칸</p></th><th><p>둘째 머리글</p></th></tr></thead>",
    "<tbody>",
    "<tr><th><p>행 머리글</p></th><td><p>칸 첫 문단, <code>코드</code></p><p>칸 둘째 문단<br>줄바꿈</p></td></tr>",
    "<tr><td><p>보통 칸</p></td><td><p></p></td></tr>",
    "</tbody></table></div>\n",
    // 그림: 올릴 때 받은 가로·세로와 loading="lazy"를 단다. 캡션은 글자로 보이고, 캡션이 없으면 figcaption이 없다.
    // alt는 비운다(캡션이 그림을 설명한다. 화면 낭독기가 같은 말을 두 번 읽지 않게).
    "<figure><img src=\"/media/6807e958f8b7d049bed4f20c9285c3481c043a8042eed28dff3c12efdc957d53.png\" ",
    "width=\"3\" height=\"2\" loading=\"lazy\" alt=\"\">",
    "<figcaption>캡션 &lt;b&gt;는&lt;/b&gt; 글자 &amp; &quot;그대로&quot;</figcaption></figure>\n",
    "<figure><img src=\"/media/b1442e85b03bdcaf66dc58c7abb98745dd2687d86350be9a298a1d9382ac849b.gif\" ",
    "width=\"1\" height=\"1\" loading=\"lazy\" alt=\"\"></figure>\n",
    "<p></p>",
);

#[sqlx::test]
async fn 모든_블록과_글자_서식이_든_글을_발행하면_공개_페이지에_모두_나온다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;

    공개_글(
        &h,
        &owner,
        "모든 블록",
        fixture("all-blocks.json"),
        &category,
    )
    .await;

    let reply = h.get("/posts/1").await;
    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert!(
        page.source.contains(ALL_BLOCKS_HTML),
        "본문 HTML이 다르다.\n기대:\n{ALL_BLOCKS_HTML}\n\n받은 페이지:\n{}",
        page.source
    );
}

#[sqlx::test]
async fn 공개_페이지의_글자는_모두_이스케이프한다(pool: PgPool) {
    let setup = Setup {
        blog_name: "<b>블로그</b> & \"이름\"".into(),
        blog_description: "<script>alert('소개')</script>".into(),
        ..Setup::default()
    };
    let h = Harness::with(pool, setup).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "<i>카테고리</i>").await;
    let title = "<script>alert('제목')</script> & \"따옴표\"";

    공개_글(
        &h,
        &owner,
        title,
        본문("<img src=x onerror=alert(1)>"),
        &category,
    )
    .await;

    for path in ["/", "/posts/1", "/categories/1"] {
        let page = h.get(path).await.page();
        assert!(!page.source.contains("<script>"), "{path}: {}", page.source);
        assert!(!page.source.contains("<b>"), "{path}: {}", page.source);
        assert!(!page.source.contains("<i>"), "{path}: {}", page.source);
        assert!(!page.source.contains("<img"), "{path}: {}", page.source);
    }
    let page = h.get("/posts/1").await.page();
    assert_eq!(page.texts("h1"), [title]);
    assert!(page.text().contains("<i>카테고리</i>"), "{}", page.source);
    assert!(
        page.text().contains("<img src=x onerror=alert(1)>"),
        "{}",
        page.source
    );
    let home = h.get("/").await.page();
    assert_eq!(home.texts("h1"), ["<b>블로그</b> & \"이름\""]);
    assert!(
        home.text().contains("<script>alert('소개')</script>"),
        "{}",
        home.source
    );
}

#[sqlx::test]
async fn 공개_페이지의_모양은_서버가_함께_낸다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let page = h.get("/").await.page();
    let sheets = page.attrs("link[rel='stylesheet']", "href");
    assert_eq!(sheets.len(), 1, "{}", page.source);

    let reply = h.get(&sheets[0]).await;

    assert_eq!(reply.status, StatusCode::OK);
    let content_type = reply.headers["content-type"].to_str().unwrap();
    assert!(content_type.starts_with("text/css"), "{content_type}");
    // 본문 글자 모양(typography의 prose)과 블록 모양이 들어 있다.
    let css = reply.text();
    assert!(css.contains(".prose"));
    assert!(css.contains("data-callout"));
}

#[sqlx::test]
async fn 공개_글이_없으면_홈에_빈_목록이_보인다(pool: PgPool) {
    let h = Harness::new(pool).await;

    let reply = h.get("/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert!(글_목록(&page).is_empty());
    assert!(
        page.text().contains("아직 공개한 글이 없습니다"),
        "{}",
        page.source
    );
}
