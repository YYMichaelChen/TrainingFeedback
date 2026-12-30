//! Phase 10 external handoff contracts (plan v1 and evidence v1).
//!
//! Pure serialization, Markdown projection and stored-ZIP packaging. All facts
//! come from immutable plan/session pins and root-local review rows; this module
//! never infers approvals, performance or missing images.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::plan_draft::RawPlanDraft;
use crate::prescription::{Occurrence, Prescription};
use crate::review_record::ExerciseReviewRecord;
use crate::session::{
    AbortReason, NextDayFeedback, OccurrenceResult, SessionBatch, SessionEvent, SessionStatus,
};

pub const PLAN_SCHEMA: &str = "training_feedback.plan";
pub const EVIDENCE_SCHEMA: &str = "training_feedback.evidence";
pub const EXCHANGE_SCHEMA_VERSION: u32 = 1;
pub const MAX_IMPORT_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_EXPORT_SESSIONS: usize = 50;
pub const MAX_BUNDLE_BYTES: usize = 128 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 4096;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

/// Safe ASCII download stem; Chinese characters are kept, path separators are not.
pub fn safe_stem(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches([' ', '.']);
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.chars().take(80).collect()
    }
}

/// Original imported file names are untrusted metadata; keep only the final
/// path component and strip control/reserved characters.
pub fn safe_leaf_name(raw: &str) -> Option<String> {
    let leaf = raw.rsplit(['/', '\\']).next()?.trim();
    if leaf.is_empty() || leaf == "." || leaf == ".." {
        return None;
    }
    let cleaned = safe_stem(leaf, "original.json");
    Some(cleaned)
}

// ---------------------------------------------------------------------------
// Standalone plan export envelope (matches storage::plans::StandalonePlanFile)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanExportIntent {
    New,
    Upgrade,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct StandalonePlanEnvelope {
    pub schema: &'static str,
    pub schema_version: u32,
    pub intent: PlanExportIntent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_base_number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_description: Option<String>,
    pub plan: RawPlanDraft,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedFile {
    pub path: String,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanExportPreview {
    pub revision_id: String,
    pub plan_id: String,
    pub intent: PlanExportIntent,
    pub status: crate::plan_draft::PlanRevisionStatus,
    pub plan_code: Option<String>,
    pub source_version: Option<String>,
    pub target_base_number: Option<u32>,
    pub name: String,
    #[serde(skip)]
    pub json_text: String,
    pub markdown_text: String,
    pub json_sha256: String,
    pub markdown_sha256: String,
    pub original_file_name: Option<String>,
    pub original_sha256: Option<String>,
    pub image_count: usize,
    pub missing_images: Vec<String>,
    pub warnings: Vec<String>,
    pub files: Vec<ExportedFile>,
    pub preview_token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanTemplate {
    pub json_text: String,
    pub markdown_text: String,
}

/// Blank import template with one illustrative placeholder action so users see
/// the exact `RawPlanItem` shape before choosing an exercise in the app.
pub fn plan_template() -> StandalonePlanEnvelope {
    use crate::plan_draft::{ExecutionMode, RawAction, RawDose, RawPlanItem};
    use crate::prescription::{Phase, Unit};
    StandalonePlanEnvelope {
        schema: PLAN_SCHEMA,
        schema_version: EXCHANGE_SCHEMA_VERSION,
        intent: PlanExportIntent::New,
        source_version: None,
        target_base_number: None,
        plan_code: None,
        change_description: Some(
            "从模板新建计划；导入前请填写有效的动作引用并补全处方。".to_owned(),
        ),
        plan: RawPlanDraft {
            format_version: 1,
            name: "新计划模板".to_owned(),
            purpose: String::new(),
            rationale: String::new(),
            items: vec![RawPlanItem::Action(RawAction {
                id: "action-1".to_owned(),
                exercise_ref: None,
                exercise_name: String::new(),
                phase: Some(Phase::Main),
                mode: Some(ExecutionMode::Whole),
                per_side: false,
                start: None,
                unit: Some(Unit::Reps),
                first_side: None,
                rest_between_sides_seconds: "0".to_owned(),
                rest_after_seconds: "60".to_owned(),
                note: String::new(),
                sets: vec![RawDose {
                    id: Some("set-1".to_owned()),
                    order: Some(1),
                    value: "10".to_owned(),
                    note: String::new(),
                    rest_after_seconds: "0".to_owned(),
                }],
            })],
        },
    }
}

mod markdown;
pub use markdown::{
    markdown_cell, push_asset_table, render_evidence_markdown, render_plan_markdown,
};

// ---------------------------------------------------------------------------
// Evidence v1 document and Markdown projection
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceDocument {
    pub schema: &'static str,
    pub schema_version: u32,
    pub exported_at: String,
    pub app_version: String,
    pub root_id: String,
    pub scope: EvidenceScope,
    pub sessions: Vec<EvidenceSession>,
    pub assets: Vec<EvidenceAsset>,
    pub review_attachments: Vec<EvidenceAttachment>,
    pub management_events: Vec<EvidenceManagementEvent>,
    pub files: Vec<ExportedFile>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceManagementEvent {
    pub id: String,
    pub occurred_at: String,
    pub source: &'static str,
    pub action: String,
    pub exercise_key: Option<String>,
    pub exercise_ref: Option<String>,
    pub summary: String,
    pub details: Value,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceScope {
    pub kind: &'static str,
    pub session_count: usize,
    pub includes: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceAsset {
    pub sha256: String,
    pub path: String,
    pub media_type: &'static str,
    pub bytes: usize,
    pub status: &'static str,
    pub captions: Vec<String>,
    pub exercise_refs: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceAttachment {
    pub sha256: String,
    pub path: String,
    pub file_name: String,
    pub bytes: usize,
    pub review_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceReviewEvent {
    pub id: String,
    pub kind: String,
    pub occurred_at: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceReview {
    #[serde(flatten)]
    pub record: ExerciseReviewRecord,
    pub attachment_path: Option<String>,
    pub events: Vec<EvidenceReviewEvent>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceOccurrence {
    pub id: String,
    pub position: u32,
    pub frozen: Occurrence,
    pub result: Option<OccurrenceResult>,
    pub image_paths: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceArchivedResult {
    pub occurrence_id: String,
    pub result: Option<OccurrenceResult>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRetraction {
    pub event_id: String,
    pub occurred_at: String,
    pub occurrence_ids: Vec<String>,
    pub archived_results: Vec<EvidenceArchivedResult>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceNoteCorrection {
    pub event_id: String,
    pub occurred_at: String,
    pub target: String,
    pub occurrence_id: Option<String>,
    pub old_note: String,
    pub new_note: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceSession {
    pub session_id: String,
    pub plan_revision_id: String,
    pub source_version: Option<String>,
    pub plan_name: String,
    pub training_date: String,
    pub status: SessionStatus,
    pub version: u64,
    pub started_at: String,
    pub paused_at: Option<String>,
    pub ended_at: Option<String>,
    pub abort_reason: Option<AbortReason>,
    pub abort_note: Option<String>,
    pub unreviewed_exercises: Vec<String>,
    pub prescription: Prescription,
    pub occurrences: Vec<EvidenceOccurrence>,
    pub batches: Vec<SessionBatch>,
    pub retractions: Vec<EvidenceRetraction>,
    pub note_corrections: Vec<EvidenceNoteCorrection>,
    pub feedback: Option<NextDayFeedback>,
    pub reviews: Vec<EvidenceReview>,
    pub events: Vec<SessionEvent>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceSessionSummary {
    pub session_id: String,
    pub plan_name: String,
    pub source_version: Option<String>,
    pub training_date: String,
    pub status: SessionStatus,
    pub occurrence_count: usize,
    pub recorded_count: usize,
    pub feedback_submitted: bool,
    pub retraction_count: usize,
    pub correction_count: usize,
    pub review_count: usize,
    pub image_count: usize,
    pub missing_image_count: usize,
    pub unreviewed_exercises: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidencePreview {
    pub session_ids: Vec<String>,
    pub summaries: Vec<EvidenceSessionSummary>,
    pub total_occurrences: usize,
    pub total_images: usize,
    pub missing_images: usize,
    pub image_bytes: usize,
    pub attachment_count: usize,
    #[serde(skip)]
    pub json_text: String,
    pub markdown_text: String,
    pub json_sha256: String,
    pub markdown_sha256: String,
    pub warnings: Vec<String>,
    pub files: Vec<ExportedFile>,
    pub preview_token: String,
}

mod zip;
pub use zip::{ZipEntry, write_zip, zip_size};

pub fn decode_retraction(event: &SessionEvent) -> EvidenceRetraction {
    let occurrence_ids = event
        .facts
        .get("occurrenceIds")
        .and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let archived_results = event
        .facts
        .get("before")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let pair = row.as_array()?;
                    let id = pair.first()?.as_str()?.to_owned();
                    let result = pair.get(1).and_then(|value| {
                        serde_json::from_value::<OccurrenceResult>(value.clone()).ok()
                    });
                    Some(EvidenceArchivedResult {
                        occurrence_id: id,
                        result,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    EvidenceRetraction {
        event_id: event.id.clone(),
        occurred_at: event
            .occurred_at
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        occurrence_ids,
        archived_results,
    }
}

pub fn decode_note_correction(event: &SessionEvent) -> EvidenceNoteCorrection {
    EvidenceNoteCorrection {
        event_id: event.id.clone(),
        occurred_at: event
            .occurred_at
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        target: event
            .facts
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned(),
        occurrence_id: event
            .facts
            .get("occurrenceId")
            .and_then(Value::as_str)
            .map(str::to_owned),
        old_note: event
            .facts
            .get("oldNote")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        new_note: event
            .facts
            .get("newNote")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    }
}

/// Deterministic token over content inputs only (never wall-clock export time).
pub fn content_token(domain: &str, parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(domain.as_bytes());
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}
