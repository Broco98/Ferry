use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::error::ApiError;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardSort {
    #[default]
    CreatedDesc,
    UpdatedDesc,
    CreatedAsc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardCursor {
    pub at: DateTime<Utc>,
    pub id: Uuid,
}

impl fmt::Display for CardCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.at.timestamp_micros(), self.id)
    }
}

impl FromStr for CardCursor {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ApiError::validation(format!("읽지 못하는 커서: {s}"));
        let (micros, id) = s.split_once('_').ok_or_else(invalid)?;
        let at = micros
            .parse()
            .ok()
            .and_then(DateTime::from_timestamp_micros)
            .ok_or_else(invalid)?;
        let id = id.parse().map_err(|_| invalid())?;
        Ok(Self { at, id })
    }
}
