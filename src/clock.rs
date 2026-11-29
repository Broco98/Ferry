//! 시계. 본체는 지금 시각과 오늘 날짜를 언제나 이것으로 얻는다. 테스트는 고정 시계로 바꾼다.

use chrono::{DateTime, Local, NaiveDate, Utc};

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;

    /// broco가 있는 곳의 오늘 날짜. 나른 날짜로 Notion에 적는다.
    /// 기본은 이 Mac의 시간대로 본 [`Clock::now`]의 날짜다.
    fn today(&self) -> NaiveDate {
        self.now().with_timezone(&Local).date_naive()
    }
}

/// 실제 시계.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
