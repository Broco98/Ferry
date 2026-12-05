use scraper::{Html, Selector};

pub struct Page {
    pub html: Html,
    pub source: String,
}

impl Page {
    pub fn parse(source: String) -> Self {
        Self {
            html: Html::parse_document(&source),
            source,
        }
    }

    pub fn texts(&self, selector: &str) -> Vec<String> {
        let selector = Selector::parse(selector).expect("CSS 선택자");
        self.html
            .select(&selector)
            .map(|e| e.text().collect::<String>().trim().to_owned())
            .collect()
    }

    pub fn attrs(&self, selector: &str, attr: &str) -> Vec<String> {
        let selector = Selector::parse(selector).expect("CSS 선택자");
        self.html
            .select(&selector)
            .filter_map(|e| e.value().attr(attr).map(str::to_owned))
            .collect()
    }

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
