use surrealdb::RecordId;

struct PlagiarismReport {
    original_work_id: Option<RecordId>
}