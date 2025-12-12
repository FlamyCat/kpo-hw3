use serde::{Deserialize, Serialize};
use surrealdb::RecordId;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Assignment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,

    pub statement: String,

    #[serde(default)]
    pub submissions: Box<[RecordId]>,
}
