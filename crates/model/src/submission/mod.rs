pub mod messages;

use serde::{Deserialize, Serialize};
use surrealdb::{
    RecordId,
    sql::Datetime
};
use utoipa::ToSchema;

use messages::SubmissionResponse;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct Submission {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, example = "123")]
    pub id: Option<RecordId>,

    #[schema(value_type = String, example = "m3xwqp7b2r9vevcr2c17")]
    pub author_id: RecordId,

    #[schema(value_type = String, format = "date-time", example = "2023-10-15T12:00:00Z")]
    pub submitted_at: Datetime,

    #[schema(example = "Here is my solution...")]
    pub content: String,
}

impl From<Submission> for SubmissionResponse {
    fn from(entity: Submission) -> Self {
        Self {
            id: entity.id.map(|r| r.key().to_string()).unwrap_or_default(),
            author_id: entity.author_id.to_string(),
            submitted_at: entity.submitted_at,
            content: entity.content,
        }
    }
}