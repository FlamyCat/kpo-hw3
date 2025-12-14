use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// DTO for creating students (POST)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct StudentCreate {
    #[schema(example = "Ivan")]
    pub first_name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Ivanovich")]
    pub middle_name: Option<String>,

    #[schema(example = "Ivanov")]
    pub last_name: String,
}

/// DTO for updating students (PUT)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct StudentUpdate {
    #[schema(example = "student_id_string")]
    pub id: String,

    #[schema(example = "Ivan")]
    pub first_name: String,

    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Ivanovich")]
    pub middle_name: Option<String>,

    #[schema(example = "Ivanov")]
    pub last_name: String,
}

/// DTO with service response (GET)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct StudentResponse {
    #[schema(example = "m3xwqp7b2r9vevcr2c17")]
    pub id: String,

    #[schema(example = "Ivan")]
    pub first_name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Ivanovich")]
    pub middle_name: Option<String>,

    #[schema(example = "Ivanov")]
    pub last_name: String,

    /// Submissions' IDs list.
    #[schema(example = json!(["zi1yqmaesl1qdlhbmwjr", "m3xwqp7b2r9vevcr2c17"]))]
    pub submissions: Box<[String]>,
}
