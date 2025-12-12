pub mod messages;

use serde::{Deserialize, Serialize};
use surrealdb::RecordId;

use messages::{AssignmentRequest, AssignmentResponse, AssignmentUpdate};

/// Эта структура используется ТОЛЬКО для общения с БД.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Assignment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    pub statement: String,
    #[serde(default)]
    pub submissions: Box<[RecordId]>,
}

impl From<Assignment> for AssignmentResponse {
    fn from(entity: Assignment) -> Self {
        Self {
            id: entity
                .id
                .map(|rid| rid.key().to_string())
                .unwrap_or_default(),
            statement: entity.statement,
            submissions: entity
                .submissions
                .iter()
                .map(|rid| rid.key().to_string())
                .collect(),
        }
    }
}

impl From<AssignmentRequest> for Assignment {
    fn from(req: AssignmentRequest) -> Self {
        Self {
            id: None,
            statement: req.statement,
            submissions: Box::new([]),
        }
    }
}

impl From<AssignmentUpdate> for Assignment {
    fn from(req: AssignmentUpdate) -> Self {
        let rec_id = RecordId::from(("assignment", req.id.as_str()));
        Self {
            id: Some(rec_id),
            statement: req.statement,
            submissions: Box::new([]),
        }
    }
}
