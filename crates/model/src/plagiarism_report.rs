use serde::{Deserialize, Serialize};
use surrealdb::RecordId;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
struct PlagiarismReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    original_work_id: Option<RecordId>,
}