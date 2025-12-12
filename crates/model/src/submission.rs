use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use surrealdb::sql::Datetime;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct Submission {
    #[schema(value_type = String, example = "student:m3xwqp7b2r9vevcr2c17")]
    pub author_id: RecordId,

    #[schema(value_type = String, format = "date-time", example = "2023-10-15T12:00:00Z")]
    pub submitted_at: Datetime,

    #[schema(example = "Here is my solution...")]
    pub content: String,
}