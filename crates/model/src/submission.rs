use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use surrealdb::sql::Datetime;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Submission {
    pub author_id: RecordId,
    pub submitted_at: Datetime,
    pub content: String,
}