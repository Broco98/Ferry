//! `guide()`: 지금 상태에서 다음에 할 일 하나와 그 방법을 돌려준다.
//! 상태는 `status`와 같이 모으고, 다음 할 일은 같은 판단(`step::todo`)의 첫 번째다.

use rmcp::schemars;
use serde::Serialize;

use super::{Error, Ferry, step::Todo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Guide {
    /// 다음 할 일 하나와 그 방법. 없으면 남은 할 일이 없다
    pub next: Option<Todo>,
    /// 그 뒤에 남은 단계 이름(순서대로)
    pub later: Vec<String>,
    /// 상태를 확인하지 못한 것과 그 이유. 비어 있지 않으면 다 됐다고 단정하지 않는다
    pub unchecked: Vec<String>,
    /// broco에게 전할 한 줄
    pub summary: String,
}

impl Ferry {
    pub async fn guide(&self) -> Result<Guide, Error> {
        let status = self.status().await?;
        let unchecked = status.unchecked();
        let mut todo = status.todo.into_iter();
        let next = todo.next();
        let later: Vec<String> = todo.map(|t| t.title).collect();
        let summary = match &next {
            Some(next) => format!("다음 할 일은 {}이다. {}", next.title, next.why),
            None if unchecked.is_empty() => {
                "연결과 준비가 다 됐다. 채팅에서 글 링크와 함께 \"날라 줘\"라고 하면 된다."
                    .to_owned()
            }
            None => format!(
                "남은 할 일은 없지만 확인하지 못한 것이 있다: {}",
                unchecked.join(" ")
            ),
        };
        Ok(Guide {
            next,
            later,
            unchecked,
            summary,
        })
    }
}
