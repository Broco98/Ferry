use std::{collections::HashMap, net::IpAddr, sync::Mutex};

use chrono::{DateTime, TimeDelta, Utc};

use crate::error::{ApiError, ErrorCode};

const MAX_FAILURES: usize = 5;
const FAILURE_WINDOW: TimeDelta = TimeDelta::minutes(15);
const BLOCK_DURATION: TimeDelta = TimeDelta::minutes(15);

#[derive(Default)]
pub struct LoginAttempts {
    records: Mutex<HashMap<IpAddr, Record>>,
}

#[derive(Default)]
struct Record {
    failures: Vec<DateTime<Utc>>,
    in_flight: usize,
    blocked_until: Option<DateTime<Utc>>,
}

impl Record {
    fn prune(&mut self, now: DateTime<Utc>) {
        self.failures.retain(|&at| now - at < FAILURE_WINDOW);
        if self.blocked_until.is_some_and(|until| until <= now) {
            self.blocked_until = None;
        }
    }

    fn is_empty(&self) -> bool {
        self.failures.is_empty() && self.in_flight == 0 && self.blocked_until.is_none()
    }
}

pub struct Attempt<'a> {
    attempts: &'a LoginAttempts,
    ip: IpAddr,
}

impl LoginAttempts {
    pub fn begin(&self, ip: IpAddr, now: DateTime<Utc>) -> Result<Attempt<'_>, ApiError> {
        let mut records = self.records.lock().unwrap();
        records.retain(|_, record| {
            record.prune(now);
            !record.is_empty()
        });
        let record = records.entry(ip).or_default();
        let worst_case_failures = record.failures.len() + record.in_flight;
        if record.blocked_until.is_some() || worst_case_failures >= MAX_FAILURES {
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
    pub fn failed(self, now: DateTime<Utc>) {
        let mut records = self.attempts.records.lock().unwrap();
        let record = records.entry(self.ip).or_default();
        record.failures.retain(|&at| now - at < FAILURE_WINDOW);
        record.failures.push(now);
        if record.failures.len() >= MAX_FAILURES {
            record.failures.clear();
            record.blocked_until = Some(now + BLOCK_DURATION);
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
