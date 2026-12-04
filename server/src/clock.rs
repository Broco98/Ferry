//! 시계. 서버는 지금 시각을 언제나 이것으로 얻는다. 테스트는 움직이는 시계로 바꾼다.

use chrono::{DateTime, FixedOffset, NaiveDate, Utc};

/// 블로그의 시간대: 한국 표준시(UTC+9, 일광 절약 시간 없음).
///
/// 발행일처럼 "날짜"를 적을 때 이 시간대로 센다. 서버가 어느 시간대에서 돌든(UTC인 배포 서버라도)
/// 한국 저녁에 발행한 글의 발행일이 하루 앞당겨지거나 밀리지 않는다.
/// 블로그가 여럿이 되면(클라우드) 블로그마다의 설정으로 옮긴다.
pub const BLOG_TIME_ZONE: FixedOffset = FixedOffset::east_opt(9 * 60 * 60).unwrap();

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;

    /// 블로그 시간대([`BLOG_TIME_ZONE`])의 오늘 날짜.
    fn today(&self) -> NaiveDate {
        self.now().with_timezone(&BLOG_TIME_ZONE).date_naive()
    }
}

/// 실제 시계.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
