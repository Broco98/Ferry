//! 공개 페이지 HTML 읽기. 독자가 보는 것(요소와 글자)만 본다.

use scraper::{Html, Selector};

/// 받은 HTML 페이지 하나.
pub struct Page {
    pub html: Html,
    /// 받은 HTML 그대로
    pub source: String,
}

impl Page {
    pub fn parse(source: String) -> Self {
        Self {
            html: Html::parse_document(&source),
            source,
        }
    }

    /// CSS 선택자에 맞는 요소마다 그 안의 글자(앞뒤 공백을 뺀다).
    pub fn texts(&self, selector: &str) -> Vec<String> {
        let selector = Selector::parse(selector).expect("CSS 선택자");
        self.html
            .select(&selector)
            .map(|e| e.text().collect::<String>().trim().to_owned())
            .collect()
    }

    /// CSS 선택자에 맞는 요소마다 그 속성 값.
    pub fn attrs(&self, selector: &str, attr: &str) -> Vec<String> {
        let selector = Selector::parse(selector).expect("CSS 선택자");
        self.html
            .select(&selector)
            .filter_map(|e| e.value().attr(attr).map(str::to_owned))
            .collect()
    }

    /// 페이지의 모든 글자(공백은 하나로).
    pub fn text(&self) -> String {
        self.html
            .root_element()
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}
