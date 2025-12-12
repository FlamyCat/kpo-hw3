pub mod messages;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use surrealdb::RecordId;
use utoipa::ToSchema;
use crate::assignment::messages::AssignmentRequest;

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, ToSchema)]
pub struct Assignment {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(serialize_with = "serialize_id", deserialize_with = "deserialize_id")]
    #[schema(value_type = Option<String>, example = "kc8392")]
    pub id: Option<RecordId>,

    #[schema(example = "Solve the equation x^2 + 2x + 1 = 0")]
    pub statement: String,

    #[serde(default)]
    #[serde(serialize_with = "serialize_id_list")]
    #[schema(value_type = Vec<String>, example = json!(["abc", "xyz"]))]
    pub submissions: Box<[RecordId]>,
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

fn serialize_id<S>(id: &Option<RecordId>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match id {
        Some(rec_id) => serializer.serialize_str(&rec_id.key().to_string()),
        None => serializer.serialize_none(),
    }
}

fn serialize_id_list<S>(ids: &[RecordId], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let strings: Vec<String> = ids
        .iter()
        .map(|rec_id| rec_id.key().to_string())
        .collect();
    serializer.collect_seq(strings)
}

fn deserialize_id<'de, D>(deserializer: D) -> Result<Option<RecordId>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(id_str) => Ok(Some(RecordId::from(("assignment", id_str.as_str())))),
        None => Ok(None),
    }
}