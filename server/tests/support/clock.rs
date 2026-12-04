//! 테스트가 움직이는 시계.

use std::sync::Mutex;

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use ferry::clock::Clock;

/// 멈춰 있는 시계. 테스트가 [`FixedClock::advance`]나 [`FixedClock::set`]으로만 움직인다.
///
/// 만들 때 준 시간대를 들고 있어서, 날짜 계산이 테스트를 돌리는 컴퓨터의 시간대에 기대지 않는다.
pub struct FixedClock(Mutex<DateTime<FixedOffset>>);

impl FixedClock {
    /// `FixedClock::at("2026-12-04T10:00:00+09:00")`
    pub fn at(rfc3339: &str) -> Self {
        Self(Mutex::new(parse(rfc3339)))
    }

    /// 시계를 이만큼 앞으로 돌린다. `h.clock.advance(TimeDelta::days(31))`
    pub fn advance(&self, by: TimeDelta) {
        let mut now = self.0.lock().unwrap();
        *now += by;
    }

    /// 시계를 이 시각에 맞춘다.
    pub fn set(&self, rfc3339: &str) {
        *self.0.lock().unwrap() = parse(rfc3339);
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0.lock().unwrap().with_timezone(&Utc)
    }
}

fn parse(rfc3339: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(rfc3339).expect("RFC 3339 시각")
}
