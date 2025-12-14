use serde::{Deserialize, Serialize};
use surrealdb::sql::Datetime;
use utoipa::ToSchema;

/// DTO for creating submissions
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionCreate {
    #[schema(example = "Here is my solution...")]
    pub content: String,

    /// The ID of a student who submitted this work
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub author_id: String,

    /// The ID of the assignment this submission is for
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub assignment_id: String,
}

/// DTO with service response
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionResponse {
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub id: String,

    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub author_id: String,

    /// Date and time of submission (ISO 8601)
    #[schema(value_type = String, format = "date-time", example = "2023-10-15T12:00:00Z")]
    pub submitted_at: Datetime,

    #[schema(example = "Here is my solution code...")]
    pub content: String,

    /// Link to the word cloud of this submission
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "https://quickchart.io/wordcloud?text=...")]
    pub word_cloud_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionCreatedResponse {
    #[schema(example = "submission_id_string")]
    pub id: String,

    /// Link to the word cloud of this submission
    #[schema(example = "https://quickchart.io/wordcloud?text=...")]
    pub word_cloud_url: String,
}
