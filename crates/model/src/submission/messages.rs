use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use surrealdb::sql::Datetime;

/// DTO для создания новой работы
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionCreate {
    #[schema(example = "Here is my solution...")]
    pub content: String,

    /// ID студента (без таблицы)
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub author_id: String,

    /// ID задания, к которому относится работа (без таблицы)
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub assignment_id: String,
}

/// DTO для ответа клиенту
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionResponse {
    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub id: String,

    #[schema(example = "zi1yqmaesl1qdlhbmwjr")]
    pub author_id: String,

    /// Дата и время отправки (ISO 8601)
    #[schema(value_type = String, format = "date-time", example = "2023-10-15T12:00:00Z")]
    pub submitted_at: Datetime,

    #[schema(example = "Here is my solution code...")]
    pub content: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "https://quickchart.io/wordcloud?text=...")]
    pub word_cloud_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SubmissionCreatedResponse {
    #[schema(example = "submission_id_string")]
    pub id: String,

    #[schema(example = "https://quickchart.io/wordcloud?text=...")]
    pub word_cloud_url: String,
}