pub mod blogs;
pub mod cards;
pub mod categories;
pub mod images;
pub mod owners;
pub mod posts;
pub mod sessions;
pub mod writing_records;

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlogId(Uuid);

impl BlogId {
    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}
