mod support;

use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

fn 코드_블록(language: Option<&str>, text: &str) -> Value {
    json!({ "type": "codeBlock", "attrs": { "language": language }, "content": [{ "type": "text", "text": text }] })
}

fn 문서(blocks: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": blocks })
}

async fn 코드가_든_글_페이지(blocks: Vec<Value>, pool: PgPool) -> Page {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let category = 카테고리(&h, &owner, "개발").await;
    let post = 새_초안(&h, &owner).await;
    let edit = json!({ "title": "코드", "body": 문서(blocks), "category_id": category });
    let saved = 글을_저장한다(&h, &owner, &post, edit).await;
    assert_eq!(saved.status, 200, "{}", saved.text());
    let published = 발행한다(&h, &owner, &saved.json()).await;
    assert_eq!(published.status, 200, "{}", published.text());
    h.get("/posts/1").await.page()
}

#[sqlx::test]
async fn rust_코드_블록은_키워드와_문자열과_주석을_서로_다른_표시로_칠한다(
    pool: PgPool,
) {
    let code = "fn main() {\n    let s = \"글\"; // 주석\n}";

    let page = 코드가_든_글_페이지(vec![코드_블록(Some("rust"), code)], pool).await;

    assert_eq!(page.texts("main pre code .hl-keyword"), ["fn", "let"]);
    assert_eq!(page.texts("main pre code .hl-string"), ["\"글\""]);
    assert_eq!(page.texts("main pre code .hl-comment"), ["// 주석"]);
    assert_eq!(page.texts("main pre code"), [code]);
}

#[sqlx::test]
async fn 모르는_언어와_언어를_고르지_않은_코드_블록은_표시_없이_글자만_나온다(
    pool: PgPool,
) {
    let code = "fn main() { let s = \"글\"; } // 주석";

    let page = 코드가_든_글_페이지(
        vec![
            코드_블록(Some("brainfuck"), code),
            코드_블록(Some("plaintext"), code),
            코드_블록(None, code),
        ],
        pool,
    )
    .await;

    assert_eq!(page.texts("main pre code span"), Vec::<String>::new());
    assert_eq!(page.texts("main pre code"), [code, code, code]);
}

const 고를_수_있는_언어와_보기: [(&str, &str); 21] = [
    ("bash", "echo \"hi\" # 끝"),
    ("c", "int main(void) { return 0; }"),
    ("cpp", "#include <vector>"),
    ("csharp", "public class Post {}"),
    ("css", "a { color: red; }"),
    ("diff", "+ 더한 줄"),
    ("go", "func main() {}"),
    ("html", "<b class=\"x\">굵게</b>"),
    ("java", "public class Post {}"),
    ("javascript", "const a = 1;"),
    ("json", "{\"a\": 1}"),
    ("kotlin", "fun main() {}"),
    ("markdown", "# 제목"),
    ("python", "def main(): pass"),
    ("ruby", "def main; end"),
    ("rust", "fn main() {}"),
    ("sql", "SELECT 1;"),
    ("swift", "func main() {}"),
    ("toml", "a = 1"),
    ("typescript", "let a: number = 1"),
    ("yaml", "a: 1"),
];

#[sqlx::test]
async fn 글쓰기_화면에서_고를_수_있는_언어는_모두_칠한다(pool: PgPool) {
    let page = 코드가_든_글_페이지(
        고를_수_있는_언어와_보기
            .iter()
            .map(|(language, code)| 코드_블록(Some(language), code))
            .collect(),
        pool,
    )
    .await;

    let languages: Vec<&str> = 고를_수_있는_언어와_보기.iter().map(|(l, _)| *l).collect();
    let codes: Vec<&str> = 고를_수_있는_언어와_보기.iter().map(|(_, c)| *c).collect();
    assert_eq!(
        page.texts(
            "main [data-code-block]:has(pre code span[class^=\"hl-\"]) [data-code-language]"
        ),
        languages
    );
    assert_eq!(page.texts("main pre code"), codes);
}

#[sqlx::test]
async fn 꺾쇠와_앰퍼샌드가_든_코드도_이스케이프한_채로_칠하고_글자는_그대로다(
    pool: PgPool,
) {
    let code = "if a < b && c > d { \"<b>&amp;</b>\" } // <script>&";

    let page = 코드가_든_글_페이지(vec![코드_블록(Some("rust"), code)], pool).await;

    assert!(
        page.source.contains(concat!(
            "<span class=\"hl-string\">&quot;&lt;b&gt;&amp;amp;&lt;/b&gt;&quot;</span> } ",
            "<span class=\"hl-comment\">// &lt;script&gt;&amp;</span>",
        )),
        "{}",
        page.source
    );
    assert!(
        page.source.contains(" &lt; b &amp;&amp; c &gt; d "),
        "{}",
        page.source
    );
    assert_eq!(page.texts("main pre code"), [code]);
}
