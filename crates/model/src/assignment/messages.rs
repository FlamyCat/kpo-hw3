use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AssignmentRequest {
    #[schema(example = "Solve the equation x^2 + 2x + 1 = 0")]
    pub statement: String,
}