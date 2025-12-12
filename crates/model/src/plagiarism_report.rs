use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct PlagiarismReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, example = "submission:original_work_id")]
    pub original_work_id: Option<RecordId>,
}