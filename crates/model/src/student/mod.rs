pub mod messages;

use serde::{Deserialize, Serialize};
use surrealdb::RecordId;
use crate::student::messages::{StudentCreate, StudentUpdate};

/// Сущность базы данных.
/// Не содержит списка работ.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Student {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,

    /// Имя.
    pub first_name: String,

    /// Отчество.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub middle_name: Option<String>,

    /// Фамилия.
    pub last_name: String,
}

impl From<StudentCreate> for Student {
    fn from(req: StudentCreate) -> Self {
        Self {
            id: None,
            first_name: req.first_name,
            middle_name: req.middle_name,
            last_name: req.last_name,
        }
    }
}

impl From<StudentUpdate> for Student {
    fn from(req: StudentUpdate) -> Self {
        let rec_id = RecordId::from(("student", req.id.as_str()));
        Self {
            id: Some(rec_id),
            first_name: req.first_name,
            middle_name: req.middle_name,
            last_name: req.last_name,
        }
    }
}
