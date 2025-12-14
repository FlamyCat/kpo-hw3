use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// DTO for creating assignments (POST /assignments)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AssignmentRequest {
    #[schema(example = "Solve the equation x^2 + 2x + 1 = 0")]
    pub statement: String,
}

/// DTO for updating assignments (POST /assignments)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AssignmentUpdate {
    #[schema(example = "8dvpivirw69duo9j5s7k")]
    pub id: String,
    #[schema(example = "Updated statement")]
    pub statement: String,
}

/// DTO with server response (GET /assignments)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AssignmentResponse {
    #[schema(example = "8dvpivirw69duo9j5s7k")]
    pub id: String,

    #[schema(example = "Solve the equation...")]
    pub statement: String,

    #[schema(example = json!(["abc", "xyz"]))]
    pub submissions: Box<[String]>,
}
