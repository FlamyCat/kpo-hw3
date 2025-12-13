use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// DTO для создания студента (POST)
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

/// DTO для обновления студента (PUT)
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

/// DTO для ответа клиенту (GET)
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

    /// Список ID отправленных работ.
    #[schema(example = json!(["zi1yqmaesl1qdlhbmwjr", "m3xwqp7b2r9vevcr2c17"]))]
    pub submissions: Box<[String]>,
}