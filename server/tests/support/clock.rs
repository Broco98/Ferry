use std::sync::Mutex;

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use ferry::clock::Clock;

pub struct FixedClock(Mutex<DateTime<FixedOffset>>);

impl FixedClock {
    pub fn at(rfc3339: &str) -> Self {
        Self(Mutex::new(parse(rfc3339)))
    }

    pub fn advance(&self, by: TimeDelta) {
        let mut now = self.0.lock().unwrap();
        *now += by;
    }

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
