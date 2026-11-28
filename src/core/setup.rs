//! `ferry setup`이 쓰는 본체 쪽: 단계 앞에 broco가 손으로 할 일의 페이지를 브라우저로 연다.
//! 단계가 끝났는지는 `guide`와 같은 판단(`step::todo`)으로 확인한다. 마법사(입력 화면)는 `cli::setup`에 있다.

use url::Url;

use super::{Ferry, Step};

/// 브라우저로 연 페이지 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedPage {
    pub url: Url,
    /// 브라우저가 열렸는지. 안 열렸으면 broco가 주소를 직접 연다
    pub opened: bool,
}

impl Ferry {
    /// 이 단계 앞에 손으로 할 일([`Step::hand_work`])의 페이지를 브라우저로 연다. 손으로 할 일이 없으면 아무것도 열지 않는다.
    pub fn open_step_pages(&self, step: Step) -> Vec<OpenedPage> {
        let pages = step.hand_work().map(|work| work.pages).unwrap_or_default();
        pages
            .iter()
            .map(|page| {
                let url = Url::parse(page).expect("단계 페이지 주소");
                let opened = self.out.browser.open(&url).is_ok();
                OpenedPage { url, opened }
            })
            .collect()
    }
}
