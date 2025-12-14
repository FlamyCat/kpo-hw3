pub mod messages;

use messages::PlagiarismReportResponse;
use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct PlagiarismReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, example = "submission:original_work_id")]
    pub original_work_id: Option<RecordId>,
}

impl From<PlagiarismReport> for PlagiarismReportResponse {
    fn from(report: PlagiarismReport) -> Self {
        Self {
            is_plagiarism: report.original_work_id.is_some(),
            original_work_id: report.original_work_id.map(|rid| rid.key().to_string()),
        }
    }
}
