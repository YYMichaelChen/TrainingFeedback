//! Historical review facts shared by storage and export.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Approved,
    InsufficientInformation,
    Rejected,
    Revoked,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseReviewRecord {
    pub id: String,
    pub exercise_ref: String,
    pub conclusion: String,
    pub status: ReviewStatus,
    pub reviewer: String,
    pub occurred_at: Option<String>,
    pub confirmed_at: String,
    pub response_text: String,
    pub attachment_name: Option<String>,
    pub attachment_sha256: Option<String>,
    pub revoked_at: Option<String>,
    pub revoke_reason: Option<String>,
}
