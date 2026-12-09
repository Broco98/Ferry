mod support;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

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

fn 본문(text: &str) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }] })
}

fn 글_목록(page: &Page) -> Vec<(String, String)> {
    let texts = page.texts("main .card .cv-title, main .card h3");
    let hrefs = page.attrs("main .card", "href");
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
    assert_eq!(
        page.attrs("main .card time", "datetime"),
        ["2026-12-05", "2026-12-04"]
    );
    assert!(!page.text().contains("쓰는 중인 글"));
}

#[sqlx::test]
async fn 홈에는_최근_글_6편과_전체_글_수를_보이는_링크가_있고_페이지_나누기는_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    for n in 1..=8 {
        공개_글(&h, &owner, &format!("글 {n}"), 본문("본문"), &category).await;
    }

    let page = h.get("/").await.page();

    let titles: Vec<String> = 글_목록(&page).into_iter().map(|(t, _)| t).collect();
    let expected: Vec<String> = (3..=8).rev().map(|n| format!("글 {n}")).collect();
    assert_eq!(titles, expected);
    assert_eq!(page.texts("main a.more-link"), ["전체 글 8편 보기"]);
    assert_eq!(page.attrs("main a.more-link", "href"), ["/posts"]);
    assert!(page.attrs("a[rel='next']", "href").is_empty());
    assert_eq!(h.get("/?page=2").await.page().text(), page.text());
}

#[sqlx::test]
async fn 공개_글이_없으면_홈은_빈_상자만_보이고_전체_글_링크가_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    let page = h.get("/").await.page();

    assert_eq!(page.texts("main .empty-box"), ["아직 공개한 글이 없어요."]);
    assert!(page.texts("main a.more-link").is_empty());
}

#[sqlx::test]
async fn 전체_글은_공개_글을_최신순으로_보이고_정렬로_오래된순이_된다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "첫 글", 본문("하나"), &category).await;
    h.clock.advance(TimeDelta::days(1));
    공개_글(&h, &owner, "둘째 글", 본문("둘"), &category).await;
    공개_글(&h, &owner, "셋째 글", 본문("셋"), &category).await;
    초안(&h, &owner, "초안", 본문("넷"), &category).await;

    let newest = h.get("/posts").await;
    let oldest = h.get("/posts?sort=old").await.page();

    assert_eq!(newest.status, StatusCode::OK);
    let newest = newest.page();
    let titles =
        |page: &Page| -> Vec<String> { 글_목록(page).into_iter().map(|(t, _)| t).collect() };
    assert_eq!(titles(&newest), ["셋째 글", "둘째 글", "첫 글"]);
    assert_eq!(titles(&oldest), ["첫 글", "둘째 글", "셋째 글"]);
    assert_eq!(newest.texts("h1"), ["전체 글"]);
    assert_eq!(newest.texts("main .sec-h .n"), ["3"]);
    assert_eq!(newest.texts("main a.sortb"), ["최신순"]);
    assert_eq!(oldest.texts("main a.sortb"), ["오래된순"]);
    assert_eq!(newest.attrs("main a.sortb", "href"), ["/posts?sort=old"]);
    assert_eq!(oldest.attrs("main a.sortb", "href"), ["/posts"]);
    assert_eq!(newest.attrs("main a.vt", "href"), ["/posts?view=list"]);
    assert_eq!(
        oldest.attrs("main a.vt", "href"),
        ["/posts?sort=old&view=list"]
    );
}

#[sqlx::test]
async fn 전체_글의_보기는_목록이_되고_정렬_링크가_보기를_이어_간다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "글", 본문("본문"), &category).await;

    let page = h.get("/posts?view=list").await.page();

    assert_eq!(page.attrs("main [data-post-list]", "data-view"), ["list"]);
    assert_eq!(
        page.attrs("main a.sortb", "href"),
        ["/posts?sort=old&view=list"]
    );
    assert_eq!(page.attrs("main a.vt", "href"), ["/posts"]);
    assert_eq!(page.attrs("main a.vt", "aria-checked"), ["true"]);
}

#[sqlx::test]
async fn 전체_글은_20편씩_이어_붙고_더_보기_링크가_정렬과_보기를_이어_간다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    for n in 1..=41 {
        공개_글(&h, &owner, &format!("글 {n}"), 본문("본문"), &category).await;
    }
    let titles =
        |page: &Page| -> Vec<String> { 글_목록(page).into_iter().map(|(t, _)| t).collect() };

    let first = h.get("/posts?sort=old&view=list").await.page();
    let second = h.get("/posts?page=2&sort=old&view=list").await.page();
    let last = h.get("/posts?page=3&sort=old&view=list").await.page();

    assert_eq!(
        titles(&first),
        (1..=20).map(|n| format!("글 {n}")).collect::<Vec<_>>()
    );
    assert_eq!(
        first.attrs("a[data-more-link]", "href"),
        ["/posts?page=2&sort=old&view=list"]
    );
    assert!(first.texts(".end-mark").is_empty());
    assert_eq!(
        titles(&second),
        (21..=40).map(|n| format!("글 {n}")).collect::<Vec<_>>()
    );
    assert_eq!(
        second.attrs("a[data-more-link]", "href"),
        ["/posts?page=3&sort=old&view=list"]
    );
    assert_eq!(titles(&last), ["글 41"]);
    assert!(last.attrs("a[data-more-link]", "href").is_empty());
    assert_eq!(last.texts(".end-mark"), ["41편을 모두 봤어요"]);
    for missing in ["/posts?page=4", "/posts?page=0", "/posts?page=abc"] {
        assert_eq!(
            h.get(missing).await.status,
            StatusCode::NOT_FOUND,
            "{missing}"
        );
    }
}

#[sqlx::test]
async fn 전체_글은_받은_묶음_수를_주소로_받으면_그만큼을_한_번에_보인다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    for n in 1..=45 {
        공개_글(&h, &owner, &format!("글 {n}"), 본문("본문"), &category).await;
    }

    let page = h.get("/posts?loaded=2").await.page();

    assert_eq!(page.attrs("main .card", "href").len(), 40);
    assert_eq!(page.attrs("[data-post-list]", "data-loaded"), ["2"]);
    assert_eq!(page.attrs("a[data-more-link]", "href"), ["/posts?page=3"]);
}

#[sqlx::test]
async fn 공개_글이_없으면_전체_글은_빈_상자만_보이고_정렬과_보기가_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;

    let reply = h.get("/posts").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = reply.page();
    assert_eq!(page.texts("main .sec-h .n"), ["0"]);
    assert_eq!(page.texts("main .empty-box"), ["아직 공개한 글이 없어요."]);
    assert!(page.texts("main a.sortb").is_empty());
    assert!(page.attrs("main a.vt", "href").is_empty());
}

#[sqlx::test]
async fn 사이드바에_전체_글과_공개_글_수가_있고_없는_페이지에는_전체_글_보기가_있다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let empty_missing = h.get("/없는-곳").await.page();
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "글", 본문("본문"), &category).await;
    초안(&h, &owner, "초안", 본문("초안"), &category).await;

    let home = h.get("/").await.page();
    let missing = h.get("/없는-곳").await.page();

    assert_eq!(
        home.texts("nav[aria-label='블로그'] a.nav-item")[1],
        "전체 글1"
    );
    assert_eq!(
        home.attrs("a.ibtn[href='/posts']", "aria-label"),
        ["전체 글 1편"]
    );
    assert_eq!(
        missing.attrs(".not-found-actions a", "href"),
        ["/", "/posts"]
    );
    assert_eq!(empty_missing.attrs(".not-found-actions a", "href"), ["/"]);
    let on_all = h.get("/posts").await.page();
    assert_eq!(on_all.texts("a.nav-item.on"), ["전체 글1"]);
    assert_eq!(
        on_all.texts("nav[data-crumb] [aria-current='page']"),
        ["전체 글"]
    );
}

#[sqlx::test]
async fn 초안과_없는_번호는_로그인한_주인이_열어도_같은_404_페이지다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    공개_글(&h, &owner, "공개 글", 본문("하나"), &category).await;
    초안(&h, &owner, "숨은 초안", 본문("둘"), &category).await;
    let missing = h.get("/posts/999").await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let page = missing.page();
    assert!(page.text().contains("없는 페이지"), "{}", page.source);
    let 초안의_다음_번호 = "/posts/2";

    for path in [
        초안의_다음_번호,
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

const ALL_BLOCKS_HTML: &str = concat!(
    "<h2 id=\"제목-1단계\"><a data-anchor href=\"#제목-1단계\" aria-hidden=\"true\" tabindex=\"-1\">#</a>",
    "제목 1단계</h2>\n",
    "<p>보통 글자, <strong>굵게</strong>, <em>기울임</em>, <u>밑줄</u>, <s>취소선</s>, ",
    "<code>인라인 코드</code>, <strong><em>굵은 기울임</em></strong><br>줄바꿈 뒤 ",
    "<a href=\"https://example.com/글?a=1&amp;b=2\">링크<strong> 안의 굵은 글자</strong></a>, ",
    "<a href=\"mailto:broco@example.com\">메일</a></p>\n",
    "<h3 id=\"제목-2단계\"><a data-anchor href=\"#제목-2단계\" aria-hidden=\"true\" tabindex=\"-1\">#</a>",
    "제목 2단계</h3>\n",
    "<h4>제목 3단계</h4>\n",
    "<ul><li>글머리 하나<ul><li>안의 글머리</li></ul><ol><li>안의 번호</li></ol></li>",
    "<li><strong>글머리 둘</strong></li></ul>\n",
    "<ol start=\"3\"><li>셋째부터 세는 번호</li><li></li></ol>\n",
    "<blockquote><p>인용 첫 문단</p><p>인용 둘째 문단, <em>기울임</em></p></blockquote>\n",
    "<aside data-callout><p><strong>콜아웃</strong>: 눈에 띄게 둘 말</p><p>콜아웃 둘째 문단</p></aside>\n",
    "<div data-code-block><div data-code-head><span data-code-language>rust</span>",
    "<button type=\"button\" class=\"needs-js\" data-copy-code>복사</button></div>",
    "<pre><code><span class=\"hl-keyword\">fn</span> <span class=\"hl-function\">main</span>() {\n",
    "    <span class=\"hl-function\">println!</span>",
    "(<span class=\"hl-string\">&quot;&lt;안녕&gt; &amp; &#39;ferry&#39;&quot;</span>);\n",
    "}</code></pre></div>\n",
    "<div data-code-block><div data-code-head><span>code</span>",
    "<button type=\"button\" class=\"needs-js\" data-copy-code>복사</button></div>",
    "<pre><code>언어를 고르지 않은 코드</code></pre></div>\n",
    "<div data-code-block><div data-code-head><span data-code-language>plaintext</span>",
    "<button type=\"button\" class=\"needs-js\" data-copy-code>복사</button></div>",
    "<pre><code></code></pre></div>\n",
    "<hr>\n",
    "<div data-table><table>",
    "<thead><tr><th><p>머리글 칸</p></th><th><p>둘째 머리글</p></th></tr></thead>",
    "<tbody>",
    "<tr><th><p>행 머리글</p></th><td><p>칸 첫 문단, <code>코드</code></p><p>칸 둘째 문단<br>줄바꿈</p></td></tr>",
    "<tr><td><p>보통 칸</p></td><td><p></p></td></tr>",
    "</tbody></table></div>\n",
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
    let public_css: Vec<_> = sheets
        .iter()
        .filter(|href| href.starts_with("/assets/public.css?v="))
        .collect();
    assert_eq!(public_css.len(), 1, "{}", page.source);

    let reply = h.get(public_css[0]).await;

    assert_eq!(reply.status, StatusCode::OK);
    let content_type = reply.headers["content-type"].to_str().unwrap();
    assert!(content_type.starts_with("text/css"), "{content_type}");
    let css = reply.text();
    assert!(css.contains(".post-body"));
    assert!(css.contains("data-callout"));
}
