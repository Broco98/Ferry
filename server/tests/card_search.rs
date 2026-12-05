//! 카드 목록의 검색, 태그 거르기, 정렬과 커서, 태그 목록.

mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::*;

/// 문단마다 글자 한 줄인 메모.
fn 메모(lines: &[&str]) -> Value {
    let paragraphs: Vec<Value> = lines
        .iter()
        .map(|line| json!({ "type": "paragraph", "content": [{ "type": "text", "text": line }] }))
        .collect();
    json!({ "type": "doc", "content": paragraphs })
}

/// 카드를 만들고 그 응답(JSON)을 돌려준다.
async fn 카드를_만든다(
    h: &Harness,
    owner: &Session,
    title: &str,
    tags: &[&str],
    memo: &[&str],
) -> Value {
    let reply = h
        .post("/api/cards")
        .session(owner)
        .json(json!({ "title": title, "tags": tags, "memo": 메모(memo) }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
    reply.json()
}

/// `GET /api/cards?…` 주소. 값은 주소에 맞게 바꿔 넣는다.
fn 목록_주소(params: &[(&str, &str)]) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params)
        .finish();
    format!("/api/cards?{query}")
}

/// 카드 목록 한 쪽: (카드 제목들, 다음 커서)
fn 목록(reply: &Reply) -> (Vec<String>, Option<String>) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    let body = reply.json();
    let titles = body["cards"]
        .as_array()
        .expect("cards 배열")
        .iter()
        .map(|c| c["title"].as_str().unwrap().to_owned())
        .collect();
    let cursor = body["next_cursor"].as_str().map(str::to_owned);
    (titles, cursor)
}

/// 이 조건으로 찾은 카드 제목들(한 쪽 안에 다 들어오는 경우).
async fn 찾은_카드(h: &Harness, owner: &Session, params: &[(&str, &str)]) -> Vec<String> {
    let (titles, cursor) = 목록(&h.get(&목록_주소(params)).session(owner).await);
    assert_eq!(cursor, None, "{params:?}: 한 쪽에 다 들어온다");
    titles
}

#[sqlx::test]
async fn 검색어가_제목이나_메모에_들어_있는_카드를_대소문자_없이_찾는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    카드를_만든다(
        &h,
        &owner,
        "Rust로 블로그 만들기",
        &[],
        &["버스에서 떠오른 생각"],
    )
    .await;
    h.clock.advance(chrono::TimeDelta::minutes(1));
    카드를_만든다(
        &h,
        &owner,
        "점심",
        &[],
        &["오늘은", "RUST 컴파일러를 기다렸다"],
    )
    .await;
    h.clock.advance(chrono::TimeDelta::minutes(1));
    카드를_만든다(&h, &owner, "상관없는 카드", &[], &["러스트"]).await;

    assert_eq!(
        찾은_카드(&h, &owner, &[("q", "rUsT")]).await,
        ["점심", "Rust로 블로그 만들기"]
    );
    assert_eq!(
        찾은_카드(&h, &owner, &[("q", "떠오른")]).await,
        ["Rust로 블로그 만들기"],
        "메모의 일부"
    );
    assert_eq!(
        찾은_카드(&h, &owner, &[("q", "블로그 만")]).await,
        ["Rust로 블로그 만들기"],
        "제목의 일부"
    );
    assert_eq!(
        찾은_카드(&h, &owner, &[("q", "없는 말")]).await,
        Vec::<String>::new()
    );
}

#[sqlx::test]
async fn 검색어의_퍼센트와_밑줄은_글자_그대로_찾는다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    for (title, memo) in [
        ("100% 확신", "퍼센트"),
        ("1000 확신", "퍼센트 없음"),
        ("snake_case 이름", "밑줄"),
        ("snakeXcase 이름", "밑줄 없음"),
        ("경로", "C:\\temp 폴더"),
        ("다른 경로", "C:temp 폴더"),
    ] {
        h.clock.advance(chrono::TimeDelta::minutes(1));
        카드를_만든다(&h, &owner, title, &[], &[memo]).await;
    }

    assert_eq!(찾은_카드(&h, &owner, &[("q", "100%")]).await, ["100% 확신"]);
    assert_eq!(찾은_카드(&h, &owner, &[("q", "%")]).await, ["100% 확신"]);
    assert_eq!(
        찾은_카드(&h, &owner, &[("q", "e_c")]).await,
        ["snake_case 이름"]
    );
    assert_eq!(찾은_카드(&h, &owner, &[("q", "C:\\")]).await, ["경로"]);
    assert_eq!(찾은_카드(&h, &owner, &[("q", "\\")]).await, ["경로"]);
}

#[sqlx::test]
async fn 태그를_여러_개_고르면_그_태그를_모두_가진_카드만_나온다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    for (title, tags, memo) in [
        ("둘 다", &["rust", "블로그"][..], "서버를 Rust로"),
        ("rust만", &["rust"][..], "서버를 Rust로"),
        ("블로그만", &["블로그"][..], "서버를 Rust로"),
        ("셋 다", &["글감", "블로그", "rust"][..], "화면"),
        ("대문자", &["Rust", "블로그"][..], "서버를 Rust로"),
        ("태그 없음", &[][..], "서버를 Rust로"),
    ] {
        h.clock.advance(chrono::TimeDelta::minutes(1));
        카드를_만든다(&h, &owner, title, tags, &[memo]).await;
    }

    assert_eq!(
        찾은_카드(&h, &owner, &[("tags", "rust")]).await,
        ["셋 다", "rust만", "둘 다"]
    );
    assert_eq!(
        찾은_카드(&h, &owner, &[("tags", "블로그"), ("tags", "rust")]).await,
        ["셋 다", "둘 다"]
    );
    assert_eq!(
        찾은_카드(
            &h,
            &owner,
            &[("tags", "블로그"), ("tags", "rust"), ("q", "서버")]
        )
        .await,
        ["둘 다"],
        "검색과 함께"
    );
    assert_eq!(
        찾은_카드(&h, &owner, &[("tags", "rust"), ("tags", "없는 태그")]).await,
        Vec::<String>::new()
    );
}

/// 이 조건의 모든 쪽을 커서를 따라 받는다.
async fn 모든_쪽(h: &Harness, owner: &Session, params: &[(&str, &str)]) -> Vec<Vec<String>> {
    let mut pages = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut with_cursor = params.to_vec();
        if let Some(cursor) = &cursor {
            with_cursor.push(("cursor", cursor));
        }
        let (titles, next) = 목록(&h.get(&목록_주소(&with_cursor)).session(owner).await);
        pages.push(titles);
        match next {
            Some(next) => cursor = Some(next),
            None => return pages,
        }
    }
}

/// 받은 차례가 이 무리 차례와 맞는지 본다. 한 무리 안(같은 때에 만들거나 고친 카드)의 차례는 따지지 않는다.
fn 무리_차례와_같다(titles: &[String], groups: &[Vec<usize>], what: &str) {
    let mut rest = titles;
    for group in groups {
        assert!(rest.len() >= group.len(), "{what}: 카드가 모자란다");
        let (head, tail) = rest.split_at(group.len());
        let mut head = head.to_vec();
        head.sort();
        let mut expected: Vec<String> = group.iter().map(|n| format!("카드 {n}")).collect();
        expected.sort();
        assert_eq!(head, expected, "{what}");
        rest = tail;
    }
    assert!(rest.is_empty(), "{what}: 더 있다 {rest:?}");
}

#[sqlx::test]
async fn 세_가지_정렬_모두_커서로_받은_다음_쪽도_정렬을_지키고_겹치거나_빠지는_카드가_없다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    // 카드 1~53을 1분 간격으로 만든다. 3과 4, 50과 51은 같은 때에 만든다(쪽 경계에 같은 때의 카드가 오게).
    // 태그 없는 카드도 사이사이에 만들어 둔다(거르기와 커서를 함께 쓴다).
    let mut cards = Vec::new();
    for n in 1..=53 {
        if n != 4 && n != 51 {
            h.clock.advance(chrono::TimeDelta::minutes(1));
        }
        cards.push(카드를_만든다(&h, &owner, &format!("카드 {n}"), &["묶음"], &[""]).await);
        if n % 20 == 0 {
            카드를_만든다(&h, &owner, "태그 없는 카드", &[], &[""]).await;
        }
    }
    // 카드 10을 마지막에 고친다.
    h.clock.advance(chrono::TimeDelta::minutes(1));
    let tenth = &cards[9];
    let saved = h
        .put(&format!("/api/cards/{}", tenth["id"].as_str().unwrap()))
        .session(&owner)
        .json(json!({ "title": "카드 10", "tags": ["묶음"], "memo": 메모(&["고쳤다"]), "version": tenth["version"] }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());

    let one = |n: usize| vec![n];
    let created_desc: Vec<Vec<usize>> = (52..=53)
        .rev()
        .map(one)
        .chain([vec![50, 51]])
        .chain((5..=49).rev().map(one))
        .chain([vec![3, 4], vec![2], vec![1]])
        .collect();
    let created_asc: Vec<Vec<usize>> = created_desc.iter().rev().cloned().collect();
    let updated_desc: Vec<Vec<usize>> = [vec![10]]
        .into_iter()
        .chain(created_desc.iter().filter(|g| **g != [10]).cloned())
        .collect();

    for (sort, expected) in [
        (None, &created_desc),
        (Some("created_desc"), &created_desc),
        (Some("updated_desc"), &updated_desc),
        (Some("created_asc"), &created_asc),
    ] {
        let mut params = vec![("tags", "묶음")];
        if let Some(sort) = sort {
            params.push(("sort", sort));
        }
        let pages = 모든_쪽(&h, &owner, &params).await;

        let what = format!("정렬 {sort:?}");
        assert_eq!(
            pages.iter().map(Vec::len).collect::<Vec<_>>(),
            [50, 3],
            "{what}"
        );
        무리_차례와_같다(&pages.concat(), expected, &what);
    }
}

/// `GET /api/tags`의 태그들.
async fn 태그_목록(h: &Harness, owner: &Session) -> Value {
    let reply = h.get("/api/tags").session(owner).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    reply.json()["tags"].clone()
}

#[sqlx::test]
async fn 태그_목록은_지금_카드들이_가진_태그를_많이_쓴_것부터_하나씩_준다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    assert_eq!(태그_목록(&h, &owner).await, json!([]));

    카드를_만든다(&h, &owner, "가", &["블로그", "rust"], &[""]).await;
    카드를_만든다(&h, &owner, "나", &["rust"], &[""]).await;
    카드를_만든다(&h, &owner, "다", &["글감", "rust", "블로그"], &[""]).await;
    카드를_만든다(&h, &owner, "라", &["Rust"], &[""]).await;
    카드를_만든다(&h, &owner, "마", &[], &[""]).await;

    // 같은 수면 이름 차례(대문자, 소문자, 한글)
    assert_eq!(
        태그_목록(&h, &owner).await,
        json!(["rust", "블로그", "Rust", "글감"])
    );
}

#[sqlx::test]
async fn 어느_카드에도_없는_태그는_태그_목록에서_사라진다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    let kept = 카드를_만든다(&h, &owner, "남길 카드", &["남는 태그", "뗄 태그"], &[""]).await;
    let deleted = 카드를_만든다(&h, &owner, "지울 카드", &["지울 태그", "남는 태그"], &[""]).await;

    let saved = h
        .put(&format!("/api/cards/{}", kept["id"].as_str().unwrap()))
        .session(&owner)
        .json(json!({ "title": "남길 카드", "tags": ["남는 태그"], "memo": 메모(&[""]), "version": kept["version"] }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let removed = h
        .delete(&format!("/api/cards/{}", deleted["id"].as_str().unwrap()))
        .session(&owner)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.text());

    assert_eq!(태그_목록(&h, &owner).await, json!(["남는 태그"]));
}

#[sqlx::test]
async fn 다른_블로그의_카드와_태그는_검색_결과와_태그_목록에_나오지_않는다(
    pool: PgPool,
) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    카드를_만든다(&h, &owner, "내 Rust 카드", &["rust"], &["내 메모"]).await;
    let other = h.another_blog().await;
    카드를_만든다(
        &h,
        &other.owner,
        "남의 Rust 카드",
        &["rust", "남의 태그"],
        &["남의 메모"],
    )
    .await;

    for params in [
        &[("q", "rust")][..],
        &[("q", "메모")][..],
        &[("tags", "rust")][..],
        &[("q", "카드"), ("tags", "rust"), ("sort", "updated_desc")][..],
    ] {
        assert_eq!(
            찾은_카드(&h, &owner, params).await,
            ["내 Rust 카드"],
            "{params:?}"
        );
    }
    assert_eq!(
        찾은_카드(&h, &owner, &[("tags", "남의 태그")]).await,
        Vec::<String>::new()
    );
    assert_eq!(태그_목록(&h, &owner).await, json!(["rust"]));
    assert_eq!(
        태그_목록(&h, &other.owner).await,
        json!(["rust", "남의 태그"])
    );
}

#[sqlx::test]
async fn 로그인하지_않으면_태그_목록을_볼_수_없다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;
    카드를_만든다(&h, &owner, "카드", &["비밀 태그"], &[""]).await;

    let reply = h.get("/api/tags").await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.text());
    assert_eq!(reply.error_code(), "unauthorized");
}

#[sqlx::test]
async fn 모르는_정렬은_validation이다(pool: PgPool) {
    let h = Harness::new(pool).await;
    let owner = h.log_in().await;

    for sort in ["newest", "", "CREATED_DESC"] {
        let reply = h.get(&목록_주소(&[("sort", sort)])).session(&owner).await;

        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "정렬 {sort:?}: {}",
            reply.text()
        );
        assert_eq!(reply.error_code(), "validation");
    }
}
