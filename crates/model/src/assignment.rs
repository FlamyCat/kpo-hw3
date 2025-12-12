use crate::submission::Submission;

pub struct Assignment {
    pub statement: String,
    pub submissions: Box<[Submission]>,
}