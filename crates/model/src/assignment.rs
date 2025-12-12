use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct Assignment {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, example = "assignment:kc8392")]
    pub id: Option<RecordId>,

    #[schema(example = "Solve the equation x^2 + 2x + 1 = 0")]
    pub statement: String,

    #[serde(default)]
    #[schema(value_type = Vec<String>, example = json!(["submission:abc", "submission:xyz"]))]
    pub submissions: Box<[RecordId]>,
}