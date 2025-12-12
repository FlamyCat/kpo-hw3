use surrealdb::RecordId;
use surrealdb::sql::Datetime;

pub struct Submission {
    pub author_id: RecordId,
    pub submitted_at: Datetime,
}
