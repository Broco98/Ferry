//! 로그인 실패 제한. 같은 IP에서 [`WINDOW`] 안에 [`MAX_FAILURES`]번 틀리면,
//! 그 IP의 로그인을 [`BLOCK`] 동안 막는다. 막힌 동안에는 맞는 비밀번호도 받지 않는다.
//!
//! 기록은 서버 메모리에만 두고, 서버의 시계로 판정한다. 서버를 다시 띄우면 사라진다.
//!
//! 비밀번호 확인은 오래 걸리므로, 한꺼번에 보낸 시도가 실패로 적히기 전에 모두 확인을 받지 않도록
//! 확인 중인 시도도 실패처럼 센다([`LoginAttempts::begin`]).

use std::{collections::HashMap, net::IpAddr, sync::Mutex};

use chrono::{DateTime, TimeDelta, Utc};

use crate::error::{ApiError, ErrorCode};

/// 이만큼 틀리면 막는다.
const MAX_FAILURES: usize = 5;
/// 실패를 세는 기간.
const WINDOW: TimeDelta = TimeDelta::minutes(15);
/// 막는 기간.
const BLOCK: TimeDelta = TimeDelta::minutes(15);

#[derive(Default)]
pub struct LoginAttempts {
    records: Mutex<HashMap<IpAddr, Record>>,
}

/// IP 하나의 기록.
#[derive(Default)]
struct Record {
    /// 막히지 않은 동안 틀린 시각들
    failures: Vec<DateTime<Utc>>,
    /// 비밀번호를 확인 중인 시도 수
    in_flight: usize,
    blocked_until: Option<DateTime<Utc>>,
}

impl Record {
    /// [`WINDOW`]를 벗어난 실패와 끝난 막기를 버린다. 남은 것이 없으면 `false`.
    fn prune(&mut self, now: DateTime<Utc>) -> bool {
        self.failures.retain(|&at| now - at < WINDOW);
        if self.blocked_until.is_some_and(|until| until <= now) {
            self.blocked_until = None;
        }
        !self.failures.is_empty() || self.in_flight > 0 || self.blocked_until.is_some()
    }
}

/// 비밀번호를 확인 중인 로그인 시도 하나. 틀렸으면 [`Attempt::failed`]를 부르고, 맞으면 그냥 버린다.
pub struct Attempt<'a> {
    attempts: &'a LoginAttempts,
    ip: IpAddr,
}

impl LoginAttempts {
    /// 이 IP의 로그인 시도를 시작한다.
    /// 막혔거나, 틀린 시도와 확인 중인 시도가 이미 [`MAX_FAILURES`]번이면 `too_many_attempts`.
    pub fn begin(&self, ip: IpAddr, now: DateTime<Utc>) -> Result<Attempt<'_>, ApiError> {
        let mut records = self.records.lock().unwrap();
        // 지난 기록을 버린다. 기록은 IP마다 최근 15분 것만 남는다.
        records.retain(|_, r| r.prune(now));
        let record = records.entry(ip).or_default();
        if record.blocked_until.is_some()
            || record.failures.len() + record.in_flight >= MAX_FAILURES
        {
            return Err(ApiError::new(
                ErrorCode::TooManyAttempts,
                "비밀번호를 여러 번 틀려 잠시 로그인을 막았다",
            ));
        }
        record.in_flight += 1;
        Ok(Attempt { attempts: self, ip })
    }
}

impl Attempt<'_> {
    /// 비밀번호가 틀렸다. [`WINDOW`] 안에 [`MAX_FAILURES`]번째이면 이 IP를 막는다.
    pub fn failed(self, now: DateTime<Utc>) {
        let mut records = self.attempts.records.lock().unwrap();
        let record = records.entry(self.ip).or_default();
        record.failures.retain(|&at| now - at < WINDOW);
        record.failures.push(now);
        if record.failures.len() >= MAX_FAILURES {
            record.failures.clear();
            record.blocked_until = Some(now + BLOCK);
        }
    }
}

impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        let mut records = self.attempts.records.lock().unwrap();
        if let Some(record) = records.get_mut(&self.ip) {
            record.in_flight -= 1;
        }
    }
}
