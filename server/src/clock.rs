use chrono::{DateTime, FixedOffset, NaiveDate, Utc};

pub const BLOG_TIME_ZONE: FixedOffset = FixedOffset::east_opt(9 * 60 * 60).unwrap();

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;

    fn today(&self) -> NaiveDate {
        self.now().with_timezone(&BLOG_TIME_ZONE).date_naive()
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
