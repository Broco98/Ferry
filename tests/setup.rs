//! `ferry setup`이 쓰는 본체 쪽: 단계마다 필요한 페이지를 브라우저로 열고, 단계가 끝났는지는 `guide`와 같은 판단으로 확인한다.
//! 마법사는 다음 할 일을 하고, 판단을 다시 보고, 그 단계가 남아 있으면 멈춘다. 입력 화면 자체는 시험하지 않는다.

mod support;

use ferry::core::Step;
use support::{Harness, fixture, notion, threads, tistory, tistory::FakeTistory};

async fn next_step(h: &Harness) -> Option<Step> {
    h.ferry().guide().await.unwrap().next.map(|t| t.step)
}

async fn todo_steps(h: &Harness) -> Vec<Step> {
    let status = h.ferry().status().await.unwrap();
    status.todo.iter().map(|t| t.step).collect()
}

#[tokio::test]
async fn setup_opens_the_page_for_the_hand_work_before_each_connection() {
    let h = Harness::new().await;
    let ferry = h.ferry();

    let notion_pages = ferry.open_step_pages(Step::ConnectNotion);
    let threads_pages = ferry.open_step_pages(Step::ConnectThreads);
    let prepare_pages = ferry.open_step_pages(Step::Prepare);
    let tistory_pages = ferry.open_step_pages(Step::ConnectTistory);

    let opened: Vec<String> = h.browser.opened().iter().map(|u| u.to_string()).collect();
    assert_eq!(
        opened,
        [
            "https://www.notion.so/profile/integrations",
            "https://developers.facebook.com/apps/"
        ]
    );
    assert!(notion_pages.iter().all(|p| p.opened), "{notion_pages:?}");
    assert_eq!(notion_pages[0].url.as_str(), opened[0]);
    assert!(threads_pages.iter().all(|p| p.opened), "{threads_pages:?}");
    // 준비는 마법사가 직접 돌리고, 티스토리는 Ferry 전용 Chrome 창이 뜬다. 열 페이지가 없다.
    assert!(prepare_pages.is_empty());
    assert!(tistory_pages.is_empty());
}

#[tokio::test]
async fn on_the_first_computer_each_step_is_checked_before_moving_on_to_the_next() {
    let h = Harness::new().await;
    assert_eq!(next_step(&h).await, Some(Step::ConnectNotion));

    // 1·2단계: 연동과 빈 Ferry 페이지를 만들고 연동 토큰을 넣는다.
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    notion::search(&h.notion, fixture("notion/search_pages.json")).await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_empty.json"),
    )
    .await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    h.ferry()
        .connect_notion(support::NOTION_TOKEN)
        .await
        .unwrap();
    assert_eq!(next_step(&h).await, Some(Step::Prepare));

    // 3단계: 준비가 글 DB를 만든다.
    notion::create_database(&h.notion, 200, fixture("notion/database.json")).await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;
    h.ferry().prepare().await.unwrap();
    assert_eq!(next_step(&h).await, Some(Step::ConnectThreads));

    // 4·5단계: Threads를 연결한다.
    threads::connect(&h).await;
    assert_eq!(next_step(&h).await, Some(Step::ConnectTistory));

    // 6단계: 티스토리에 로그인하고 블로그를 고른다.
    h.tistory.window.will_log_in(tistory::SESSION);
    h.tistory
        .my_blogs(200, fixture("tistory/my_blogs.json"))
        .await;
    h.tistory
        .category_json(tistory::BLOG, FakeTistory::category_list())
        .await;
    let blogs = h.ferry().connect_tistory().await.unwrap();
    let blog = blogs.iter().find(|b| b.name == tistory::BLOG).unwrap();
    h.ferry().choose_tistory_blog(blog).unwrap();
    assert_eq!(next_step(&h).await, None);

    // 다시 실행하면 끝난 단계는 모두 건너뛴다.
    assert!(todo_steps(&h).await.is_empty());
}

#[tokio::test]
async fn on_another_computer_only_the_connections_are_left() {
    // Ferry 페이지와 규격대로인 글 DB는 첫 컴퓨터에서 이미 만들었다.
    let h = Harness::new().await;
    notion::users_me(&h.notion, 200, fixture("notion/users_me.json")).await;
    notion::search(&h.notion, fixture("notion/search_pages.json")).await;
    notion::children(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/children_ferry_page.json"),
    )
    .await;
    notion::page(
        &h.notion,
        notion::FERRY_PAGE_ID,
        fixture("notion/page_ferry.json"),
    )
    .await;
    notion::database(
        &h.notion,
        notion::DATABASE_ID,
        fixture("notion/database.json"),
    )
    .await;
    notion::data_source(
        &h.notion,
        notion::DATA_SOURCE_ID,
        fixture("notion/data_source.json"),
    )
    .await;
    assert_eq!(
        todo_steps(&h).await,
        [
            Step::ConnectNotion,
            Step::ConnectThreads,
            Step::ConnectTistory
        ]
    );

    h.ferry()
        .connect_notion(support::NOTION_TOKEN)
        .await
        .unwrap();

    // 준비는 첫 컴퓨터에서 끝났다. 연결만 남는다.
    assert_eq!(
        todo_steps(&h).await,
        [Step::ConnectThreads, Step::ConnectTistory]
    );
    // 글 DB를 다시 만들지 않는다.
    assert!(
        h.notion_requests_to("POST", "/v1/databases")
            .await
            .is_empty()
    );
}
