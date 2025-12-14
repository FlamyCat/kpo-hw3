use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AnalysisRequest {
    #[schema(example = "submission_id_string")]
    pub submission_id: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PlagiarismReportResponse {
    #[schema(example = true)]
    pub is_plagiarism: bool,

    /// ID of the original work (if one is found. None, if this submission 
    /// is considered original)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "1wz4xgw5nxyuv9hw85pc")]
    pub original_work_id: Option<String>,
}