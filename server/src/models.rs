use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

pub use crate::repositories::BlogId;

mod card;
mod image;
pub use card::{CardCursor, CardSort};
pub use image::{ImageFile, ImageFormat, ImageUser};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlogProfile {
    pub name: String,
    pub description: String,
    pub tagline: String,
    pub threads_url: String,
    pub github_url: String,
}

#[derive(Debug, Clone)]
pub struct Owner {
    pub blog: BlogId,
    pub session_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "post_state", rename_all = "lowercase")]
#[ts(export)]
pub enum PostState {
    Draft,
    Public,
    Private,
}
