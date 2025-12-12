use crate::submission::Submission;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Assignment {
    pub statement: String,
    pub submissions: Box<[Submission]>,
}
