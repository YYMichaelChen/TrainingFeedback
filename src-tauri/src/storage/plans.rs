use std::collections::HashSet;
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::Store;
use super::library::eligible_pin;
use super::training::{StoreError, StoreResult};
use crate::prescription::{
    Dose, ExercisePin, GroupMember, Mode, Occurrence, Phase, PlanAction, PlanGroup, PlanItem,
    Prescription, RestBoundary, Side, SideSequence, Start, Unit,
};

const BUILTIN_PLAN_SPECS: [BuiltinPlanSpec; 2] = [
    BuiltinPlanSpec {
        key: "glute-core",
        plan_id: "builtin-plan-glute-core",
        bytes: include_bytes!("../../../content/plans/glute-core.json"),
    },
    BuiltinPlanSpec {
        key: "glute-legs",
        plan_id: "builtin-plan-glute-legs",
        bytes: include_bytes!("../../../content/plans/glute-legs.json"),
    },
];

struct BuiltinPlanSpec {
    key: &'static str,
    plan_id: &'static str,
    bytes: &'static [u8],
}

struct BuiltinTemplate {
    draft: RawPlanDraft,
    item_ids: Vec<String>,
    sha256: String,
}

fn is_builtin_plan_id(plan_id: &str) -> bool {
    BUILTIN_PLAN_SPECS
        .iter()
        .any(|spec| spec.plan_id == plan_id)
}

fn builtin_templates() -> StoreResult<&'static [BuiltinTemplate]> {
    static TEMPLATES: LazyLock<Result<Vec<BuiltinTemplate>, String>> = LazyLock::new(|| {
        #[derive(Deserialize)]
        struct Envelope {
            plan: StandalonePlanBody,
        }
        let mut templates = Vec::with_capacity(BUILTIN_PLAN_SPECS.len());
        for spec in &BUILTIN_PLAN_SPECS {
            let envelope: Envelope = serde_json::from_slice(spec.bytes)
                .map_err(|error| format!("内置计划解析失败：{error}"))?;
            let body = envelope.plan;
            let mut item_ids: Vec<String> =
                body.items.iter().map(|item| item.id().to_owned()).collect();
            item_ids.sort();
            templates.push(BuiltinTemplate {
                draft: RawPlanDraft {
                    format_version: body.format_version,
                    name: body.name,
                    purpose: body.purpose,
                    rationale: body.rationale,
                    items: body.items,
                },
                item_ids,
                sha256: hex_sha256(spec.bytes),
            });
        }
        Ok(templates)
    });
    match &*TEMPLATES {
        Ok(templates) => Ok(templates.as_slice()),
        Err(_) => Err(StoreError::Domain("内置计划模板解析失败。")),
    }
}

use crate::exchange::{EXCHANGE_SCHEMA_VERSION, MAX_IMPORT_BYTES, PLAN_SCHEMA};
use crate::plan_diff::{
    PlanDiffEntry, diff_prescriptions, format_number, next_upgrade_parts, version_string,
};
use crate::plan_draft::{
    DRAFT_FORMAT_VERSION, ExecutionMode, RawAction, RawDose, RawGroup, RawMember, RawPlanDraft,
    RawPlanItem,
};
const MAX_JSON_DEPTH: usize = 64;
const MAX_JSON_VALUES: usize = 50_000;
const MAX_TEXT_LEN: usize = 20_000;

// ---------------------------------------------------------------------------
// IPC / view models
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftKind {
    New,
    Copy,
    Upgrade,
}

impl DraftKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Copy => "copy",
            Self::Upgrade => "upgrade",
        }
    }

    fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "new" => Ok(Self::New),
            "copy" => Ok(Self::Copy),
            "upgrade" => Ok(Self::Upgrade),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanIssue {
    pub code: &'static str,
    pub severity: IssueSeverity,
    pub path: String,
    pub item_id: Option<String>,
    pub field: Option<String>,
    pub message: String,
}

impl PlanIssue {
    fn error(
        code: &'static str,
        path: impl Into<String>,
        item_id: Option<String>,
        field: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            severity: IssueSeverity::Error,
            path: path.into(),
            item_id,
            field: field.map(str::to_owned),
            message: message.into(),
        }
    }

    fn warning(
        code: &'static str,
        path: impl Into<String>,
        item_id: Option<String>,
        field: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            severity: IssueSeverity::Warning,
            path: path.into(),
            item_id,
            field: field.map(str::to_owned),
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanListItem {
    pub revision_id: String,
    pub plan_id: String,
    pub status: crate::plan_draft::PlanRevisionStatus,
    pub draft_kind: Option<DraftKind>,
    pub name: String,
    pub display_name: String,
    pub base_number: Option<u32>,
    pub plan_code: Option<String>,
    pub version_label: String,
    pub active_revision_id: Option<String>,
    pub active_plan_code: Option<String>,
    pub is_complete: bool,
    pub issue_count: usize,
    pub occurrence_count: usize,
    pub is_builtin: bool,
    pub edit_version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub activated_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinPlan {
    pub key: String,
    pub name: String,
    pub revision_id: Option<String>,
    pub added: bool,
}

/// Execution step for editor previews; exposes only the action display name, never full pins.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanOccurrence {
    pub position: u32,
    pub group_id: Option<String>,
    pub group_name: Option<String>,
    pub round: Option<u32>,
    pub batch_side: Option<Side>,
    pub action_id: String,
    pub phase: Phase,
    pub exercise_name: String,
    pub side: Option<Side>,
    pub mode: Mode,
    pub sets: Vec<Dose>,
    pub unit: Unit,
    pub note: String,
    pub rest_after_seconds: f64,
    pub rest_boundary: RestBoundary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

impl From<&Occurrence> for PlanOccurrence {
    fn from(occurrence: &Occurrence) -> Self {
        Self {
            position: occurrence.position,
            group_id: occurrence.group_id.clone(),
            group_name: occurrence.group_name.clone(),
            round: occurrence.round,
            batch_side: occurrence.batch_side,
            action_id: occurrence.action_id.clone(),
            phase: occurrence.phase,
            exercise_name: occurrence.exercise.name.clone(),
            side: occurrence.side,
            mode: occurrence.mode,
            sets: occurrence.sets.clone(),
            unit: occurrence.unit,
            note: occurrence.note.clone(),
            rest_after_seconds: occurrence.rest_after_seconds,
            rest_boundary: occurrence.rest_boundary,
            transition: occurrence.transition.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanPreview {
    pub revision_id: String,
    pub edit_version: u64,
    pub preview_token: String,
    pub name: String,
    pub base_number: Option<u32>,
    pub plan_code: Option<String>,
    pub can_activate: bool,
    pub issues: Vec<PlanIssue>,
    pub diff: Vec<PlanDiffEntry>,
    pub occurrences: Vec<PlanOccurrence>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanEditorData {
    pub summary: PlanListItem,
    pub draft: RawPlanDraft,
    pub active_revision_id: Option<String>,
    pub version_label: String,
    pub issues: Vec<PlanIssue>,
    pub diff: Vec<PlanDiffEntry>,
    pub occurrences: Vec<PlanOccurrence>,
    pub original_file_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandalonePlanPreview {
    pub file_name: Option<String>,
    pub valid: bool,
    pub name: String,
    pub intent: DraftKind,
    pub issues: Vec<PlanIssue>,
    pub warnings: Vec<PlanIssue>,
    pub diff: Vec<PlanDiffEntry>,
    pub occurrences: Vec<PlanOccurrence>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanExportData {
    pub revision_id: String,
    pub plan_id: String,
    pub status: crate::plan_draft::PlanRevisionStatus,
    pub plan_code: String,
    pub name: String,
    pub prescription: Prescription,
    pub original_file_name: Option<String>,
    pub original_bytes: Option<Vec<u8>>,
}
// ---------------------------------------------------------------------------
// Draft compilation: collect every independently determinable issue
// ---------------------------------------------------------------------------

fn new_node_id() -> String {
    format!("node-{}", Uuid::new_v4().simple())
}

fn is_stable_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=128).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|&byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

mod compile;
use compile::compile_draft;

fn sort_json(value: &mut Value) {
    if let Value::Object(map) = value {
        let mut entries: Vec<_> = std::mem::take(map).into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (key, mut child) in entries {
            sort_json(&mut child);
            map.insert(key, child);
        }
    } else if let Value::Array(items) = value {
        for item in items {
            sort_json(item);
        }
    }
}

fn canonical_sha256<T: Serialize>(value: &T) -> StoreResult<String> {
    let mut json = serde_json::to_value(value)?;
    sort_json(&mut json);
    Ok(hex_sha256(&serde_json::to_vec(&json)?))
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

mod strict_json;
use strict_json::parse_strict_json;
// ---------------------------------------------------------------------------
// Persistence helpers
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
struct VersionMeta {
    base_number: u32,
    structural: u32,
    dose: u32,
}

struct RevisionRecord {
    id: String,
    plan_id: String,
    status: crate::plan_draft::PlanRevisionStatus,
    name: String,
    prescription_json: String,
    occurrences_json: String,
    edit_version: u64,
    created_at: String,
    activated_at: Option<String>,
    plan_updated_at: String,
    draft_kind: Option<DraftKind>,
    source_revision_id: Option<String>,
    requested_base_number: Option<u32>,
    document_json: Option<String>,
    is_complete: bool,
    issue_count: usize,
    occurrence_count: usize,
    original_file_name: Option<String>,
    meta: Option<VersionMeta>,
    public_version: Option<String>,
}

const REVISION_SELECT: &str = "\
    SELECT r.id, r.plan_id, r.revision_number, r.status, r.name, r.prescription_json, r.occurrences_json, \
           r.edit_version, r.created_at, r.activated_at, p.updated_at, \
           d.kind, d.source_revision_id, d.requested_base_number, d.document_json, \
           d.is_complete, d.issue_count, d.occurrence_count, d.original_file_name, \
           m.base_number, m.structural, m.dose, m.public_version \
    FROM training_plan_revision r \
    JOIN training_plan p ON p.id = r.plan_id \
    LEFT JOIN plan_draft d ON d.revision_id = r.id \
    LEFT JOIN plan_revision_meta m ON m.revision_id = r.id";

// Summary queries never fetch draft documents, guidance or expanded snapshots.
const LIST_SELECT: &str = "SELECT r.id, r.plan_id, r.status, r.name, r.edit_version,
    r.created_at, r.activated_at, p.updated_at, d.kind, d.is_complete, d.issue_count,
    d.occurrence_count, m.base_number, m.public_version, a.id, am.public_version
    FROM training_plan_revision r JOIN training_plan p ON p.id=r.plan_id
    LEFT JOIN plan_draft d ON d.revision_id=r.id
    LEFT JOIN plan_revision_meta m ON m.revision_id=r.id
    LEFT JOIN training_plan_revision a ON r.status='draft' AND a.plan_id=r.plan_id AND a.status='active'
    LEFT JOIN plan_revision_meta am ON am.revision_id=a.id";

fn summary_row(row: &Row<'_>) -> rusqlite::Result<PlanListItem> {
    let name: String = row.get(3)?;
    let plan_id: String = row.get(1)?;
    let status = parse_revision_status(&row.get::<_, String>(2)?)?;
    let plan_code: Option<String> = row.get(13)?;
    let draft = status == crate::plan_draft::PlanRevisionStatus::Draft;
    Ok(PlanListItem {
        revision_id: row.get(0)?,
        is_builtin: is_builtin_plan_id(&plan_id),
        plan_id,
        status,
        display_name: if name.trim().is_empty() {
            "未命名草稿".into()
        } else {
            name.trim().into()
        },
        name,
        edit_version: row.get(4)?,
        created_at: row.get(5)?,
        activated_at: row.get(6)?,
        updated_at: row.get(7)?,
        draft_kind: row
            .get::<_, Option<String>>(8)?
            .as_deref()
            .map(DraftKind::from_db)
            .transpose()?,
        is_complete: row.get::<_, Option<bool>>(9)?.unwrap_or_default(),
        issue_count: row.get::<_, Option<usize>>(10)?.unwrap_or_default(),
        occurrence_count: row.get::<_, Option<usize>>(11)?.unwrap_or_default(),
        base_number: row.get(12)?,
        version_label: plan_code.clone().unwrap_or_else(|| {
            if draft {
                "草稿编号待确定".into()
            } else {
                "未分配编号".into()
            }
        }),
        plan_code,
        active_revision_id: row.get(14)?,
        active_plan_code: row.get(15)?,
    })
}

fn parse_revision_status(value: &str) -> rusqlite::Result<crate::plan_draft::PlanRevisionStatus> {
    match value {
        "draft" => Ok(crate::plan_draft::PlanRevisionStatus::Draft),
        "active" => Ok(crate::plan_draft::PlanRevisionStatus::Active),
        "superseded" => Ok(crate::plan_draft::PlanRevisionStatus::Superseded),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

fn map_revision_row(row: &Row<'_>) -> rusqlite::Result<RevisionRecord> {
    let status: String = row.get(3)?;
    let kind: Option<String> = row.get(11)?;
    let base_number: Option<i64> = row.get(19)?;
    let structural: Option<i64> = row.get(20)?;
    let dose: Option<i64> = row.get(21)?;
    Ok(RevisionRecord {
        id: row.get(0)?,
        plan_id: row.get(1)?,
        status: parse_revision_status(&status)?,
        name: row.get(4)?,
        prescription_json: row.get(5)?,
        occurrences_json: row.get(6)?,
        edit_version: row.get::<_, i64>(7)? as u64,
        created_at: row.get(8)?,
        activated_at: row.get(9)?,
        plan_updated_at: row.get(10)?,
        draft_kind: kind.as_deref().map(DraftKind::from_db).transpose()?,
        source_revision_id: row.get(12)?,
        requested_base_number: row.get::<_, Option<i64>>(13)?.map(|v| v as u32),
        document_json: row.get(14)?,
        is_complete: row.get::<_, Option<i64>>(15)?.unwrap_or(0) != 0,
        issue_count: row.get::<_, Option<i64>>(16)?.unwrap_or(0) as usize,
        occurrence_count: row.get::<_, Option<i64>>(17)?.unwrap_or(0) as usize,
        original_file_name: row.get(18)?,
        meta: base_number
            .zip(structural)
            .zip(dose)
            .map(|((base, s), d)| VersionMeta {
                base_number: base as u32,
                structural: s as u32,
                dose: d as u32,
            }),
        public_version: row.get(22)?,
    })
}

fn load_revision(conn: &Connection, revision_id: &str) -> StoreResult<RevisionRecord> {
    conn.query_row(
        &format!("{REVISION_SELECT} WHERE r.id = ?1"),
        [revision_id],
        map_revision_row,
    )
    .optional()?
    .ok_or(StoreError::NotFound(
        "找不到指定的计划草稿或版本，请刷新计划列表。",
    ))
}

fn load_active_revision(conn: &Connection, plan_id: &str) -> StoreResult<Option<RevisionRecord>> {
    conn.query_row(
        &format!("{REVISION_SELECT} WHERE r.plan_id = ?1 AND r.status = 'active'"),
        [plan_id],
        map_revision_row,
    )
    .optional()
    .map_err(StoreError::from)
}

fn to_list_item(record: &RevisionRecord, active: Option<&RevisionRecord>) -> PlanListItem {
    let blank = record.name.trim().is_empty();
    let display_name = if blank {
        "未命名草稿".to_owned()
    } else {
        record.name.trim().to_owned()
    };
    let version_label = record.public_version.clone().unwrap_or_else(|| {
        if record.status == crate::plan_draft::PlanRevisionStatus::Draft {
            "草稿编号待确定".to_owned()
        } else {
            "未分配编号".to_owned()
        }
    });
    PlanListItem {
        revision_id: record.id.clone(),
        plan_id: record.plan_id.clone(),
        status: record.status,
        draft_kind: record.draft_kind,
        name: record.name.clone(),
        display_name,
        base_number: record.meta.map(|m| m.base_number),
        plan_code: record.public_version.clone(),
        version_label,
        active_revision_id: active.map(|a| a.id.clone()),
        active_plan_code: active.and_then(|a| a.public_version.clone()),
        is_complete: record.is_complete,
        issue_count: record.issue_count,
        occurrence_count: record.occurrence_count,
        is_builtin: is_builtin_plan_id(&record.plan_id),
        edit_version: record.edit_version,
        created_at: record.created_at.clone(),
        updated_at: record.plan_updated_at.clone(),
        activated_at: record.activated_at.clone(),
    }
}

fn parse_prescription(record: &RevisionRecord) -> StoreResult<Prescription> {
    Ok(serde_json::from_str(&record.prescription_json)?)
}

fn parse_occurrences(record: &RevisionRecord) -> StoreResult<Vec<Occurrence>> {
    Ok(serde_json::from_str(&record.occurrences_json)?)
}

fn allocate_base_number(conn: &Connection, requested: Option<u32>) -> StoreResult<u32> {
    if let Some(base) = requested {
        if !(1..=999).contains(&base) {
            return Err(StoreError::Domain("计划基础编号必须在 001 到 999 之间。"));
        }
        let used: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM plan_number WHERE base_number = ?1)",
            [base],
            |row| row.get(0),
        )?;
        if used {
            return Err(StoreError::Domain(
                "计划基础编号已被其他计划占用，请修改编号。",
            ));
        }
        return Ok(base);
    }
    let next: i64 = conn.query_row(
        "SELECT COALESCE(MAX(base_number), 0) + 1 FROM plan_number",
        [],
        |row| row.get(0),
    )?;
    if next > 999 {
        return Err(StoreError::Domain(
            "计划基础编号已达 999 上限，请复制或升级已有计划。",
        ));
    }
    Ok(next as u32)
}

fn upsert_meta(
    tx: &Connection,
    revision_id: &str,
    plan_id: &str,
    base: u32,
    structural: u32,
    dose: u32,
    now: DateTime<Utc>,
) -> StoreResult<()> {
    tx.execute("INSERT INTO plan_number (base_number,plan_id) VALUES (?1,?2) ON CONFLICT(plan_id) DO NOTHING", params![base,plan_id])?;
    tx.execute(
        "INSERT INTO plan_revision_meta (revision_id, plan_id, base_number, structural, dose, public_version, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
         ON CONFLICT(revision_id) DO UPDATE SET \
           base_number = excluded.base_number, \
           structural = excluded.structural, \
           dose = excluded.dose, \
           public_version = excluded.public_version",
        params![
            revision_id,
            plan_id,
            base,
            structural,
            dose,
            version_string(base, structural, dose),
            now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        ],
    )?;
    Ok(())
}

fn raw_dose(dose: &Dose) -> RawDose {
    RawDose {
        id: Some(new_node_id()),
        order: Some(dose.order),
        value: dose.value.map(format_number).unwrap_or_default(),
        note: dose.note.clone(),
        rest_after_seconds: format_number(dose.rest_after_seconds),
    }
}

fn raw_mode(mode: Mode) -> (ExecutionMode, bool, Option<Start>) {
    match mode {
        Mode::Whole => (ExecutionMode::Whole, false, None),
        Mode::SeparateSides => (ExecutionMode::SeparateSides, true, None),
        Mode::Alternating { per_side, start } => {
            (ExecutionMode::Alternating, per_side, Some(start))
        }
    }
}

fn raw_from_prescription(prescription: &Prescription) -> RawPlanDraft {
    let mut items = Vec::with_capacity(prescription.items.len());
    for item in &prescription.items {
        match item {
            PlanItem::Action(action) => {
                let (mode, per_side, start) = raw_mode(action.mode);
                items.push(RawPlanItem::Action(RawAction {
                    id: action.id.clone(),
                    exercise_ref: Some(action.exercise.content.sha256.clone()),
                    exercise_name: action.exercise.name.clone(),
                    phase: Some(action.phase),
                    mode: Some(mode),
                    per_side,
                    start,
                    unit: Some(action.unit),
                    first_side: action.first_side,
                    rest_between_sides_seconds: format_number(action.rest_between_sides_seconds),
                    rest_after_seconds: format_number(action.rest_after_seconds),
                    note: action.note.clone(),
                    sets: action.sets.iter().map(raw_dose).collect(),
                }));
            }
            PlanItem::Group(group) => {
                let members = group
                    .members
                    .iter()
                    .map(|member| {
                        let (mode, per_side, start) = raw_mode(member.mode);
                        RawMember {
                            id: member.id.clone(),
                            exercise_ref: Some(member.exercise.content.sha256.clone()),
                            exercise_name: member.exercise.name.clone(),
                            mode: Some(mode),
                            per_side,
                            start,
                            unit: Some(member.unit),
                            rest_after_seconds: format_number(member.rest_after_seconds),
                            note: member.note.clone(),
                            sets: member.sets.iter().map(raw_dose).collect(),
                        }
                    })
                    .collect();
                items.push(RawPlanItem::Group(RawGroup {
                    id: group.id.clone(),
                    name: group.name.clone(),
                    phase: Some(group.phase),
                    round_count: group.round_count.to_string(),
                    side_sequence: Some(group.side_sequence),
                    first_side: group.first_side,
                    transition: group.transition.clone(),
                    rest_between_sides_seconds: format_number(group.rest_between_sides_seconds),
                    rest_between_rounds_seconds: format_number(group.rest_between_rounds_seconds),
                    rest_after_seconds: format_number(group.rest_after_seconds),
                    note: group.note.clone(),
                    members,
                }));
            }
        }
    }
    RawPlanDraft {
        format_version: DRAFT_FORMAT_VERSION,
        name: prescription.name.clone(),
        purpose: prescription.purpose.clone(),
        rationale: prescription.rationale.clone(),
        items,
    }
}

fn regenerate_ids(draft: &mut RawPlanDraft) {
    for item in &mut draft.items {
        match item {
            RawPlanItem::Action(action) => {
                action.id = new_node_id();
                for set in &mut action.sets {
                    set.id = Some(new_node_id());
                }
            }
            RawPlanItem::Group(group) => {
                group.id = new_node_id();
                for member in &mut group.members {
                    member.id = new_node_id();
                    for set in &mut member.sets {
                        set.id = Some(new_node_id());
                    }
                }
            }
        }
    }
}

fn unique_copy_name(conn: &Connection, base: &str) -> StoreResult<String> {
    let trimmed = base.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    for index in 1..=999u32 {
        let candidate = if index == 1 {
            format!("{trimmed}（副本）")
        } else {
            format!("{trimmed}（副本 {index}）")
        };
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_plan_revision WHERE trim(name) = trim(?1))",
            [&candidate],
            |row| row.get(0),
        )?;
        if !exists {
            return Ok(candidate);
        }
    }
    Err(StoreError::Domain("无法生成唯一的副本名称，请手动重命名。"))
}

fn preview_token(
    record: &RevisionRecord,
    draft: &RawPlanDraft,
    source: Option<&RevisionRecord>,
    prescription: Option<&Prescription>,
) -> StoreResult<String> {
    canonical_sha256(&json!({
        "revisionId": record.id,
        "editVersion": record.edit_version,
        "draft": draft,
        "sourceRevisionId": source.map(|s| &s.id),
        "sourceEditVersion": source.map(|s| s.edit_version),
        "sourcePrescription": source.map(|s| &s.prescription_json),
        "prescription": prescription,
    }))
}

fn build_editor_data(conn: &Connection, record: &RevisionRecord) -> StoreResult<PlanEditorData> {
    let active = load_active_revision(conn, &record.plan_id)?;
    let active_ref = if record.status == crate::plan_draft::PlanRevisionStatus::Draft {
        active.as_ref()
    } else {
        None
    };
    let draft = match &record.document_json {
        Some(json) => serde_json::from_str(json)?,
        None => raw_from_prescription(&parse_prescription(record)?),
    };
    let source = match &record.source_revision_id {
        Some(id) => Some(load_revision(conn, id)?),
        None => None,
    };
    let baseline = source.as_ref().or(active_ref);
    let (prescription, mut issues, occurrences) =
        if record.status == crate::plan_draft::PlanRevisionStatus::Draft {
            let (prescription, issues) = compile_draft(conn, &draft, true)?;
            let occurrences = prescription
                .as_ref()
                .map(|p| {
                    p.expand()
                        .map(|list| list.iter().map(PlanOccurrence::from).collect())
                })
                .transpose()?
                .unwrap_or_default();
            (prescription, issues, occurrences)
        } else {
            let prescription = parse_prescription(record)?;
            let occurrences = parse_occurrences(&record)?
                .iter()
                .map(PlanOccurrence::from)
                .collect();
            (Some(prescription), Vec::new(), occurrences)
        };
    let diff = prescription
        .as_ref()
        .map(|after| {
            let before = baseline.map(parse_prescription).transpose()?;
            Ok::<_, StoreError>(diff_prescriptions(before.as_ref(), after))
        })
        .transpose()?
        .unwrap_or_default();
    if record.draft_kind == Some(DraftKind::Upgrade) && prescription.is_some() && diff.is_empty() {
        issues.push(PlanIssue::warning(
            "NO_CHANGES",
            "plan",
            None,
            None,
            "当前升级草稿与启用版本没有差异；仅修改变更理由不构成升级。",
        ));
    }
    let summary = to_list_item(record, active_ref);
    Ok(PlanEditorData {
        version_label: summary.version_label.clone(),
        active_revision_id: summary.active_revision_id.clone(),
        summary,
        draft,
        issues,
        diff,
        occurrences,
        original_file_name: record.original_file_name.clone(),
    })
}
fn format_ts(now: DateTime<Utc>) -> String {
    now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn evaluate_draft(
    conn: &Connection,
    record: &RevisionRecord,
    draft: &RawPlanDraft,
) -> StoreResult<(PlanPreview, Option<Prescription>, Option<RevisionRecord>)> {
    let kind = record.draft_kind.unwrap_or(DraftKind::New);
    let source = match &record.source_revision_id {
        Some(id) => {
            let active = load_active_revision(conn, &record.plan_id)?;
            match active {
                Some(active) if active.id == *id => Some(active),
                _ => None,
            }
        }
        None => None,
    };
    let (prescription, mut issues) = compile_draft(conn, draft, true)?;
    if kind == DraftKind::Upgrade && source.is_none() {
        issues.push(PlanIssue::error(
            "SOURCE_SUPERSEDED",
            "plan",
            None,
            None,
            "源版本已不再是当前启用版本，请重新基于最新启用版创建升级。",
        ));
    }
    let diff = match &prescription {
        Some(after) => {
            let before = source.as_ref().map(parse_prescription).transpose()?;
            diff_prescriptions(before.as_ref(), after)
        }
        None => Vec::new(),
    };
    if kind == DraftKind::Upgrade && prescription.is_some() && diff.is_empty() {
        issues.push(PlanIssue::warning(
            "NO_CHANGES",
            "plan",
            None,
            None,
            "当前升级草稿与启用版本没有差异；仅修改变更理由不构成升级。",
        ));
    }
    let (base_number, plan_code) = match kind {
        DraftKind::Upgrade => source
            .as_ref()
            .and_then(|s| s.meta)
            .and_then(|meta| {
                next_upgrade_parts(meta.structural, meta.dose, &diff).map(|(s, d)| {
                    (
                        Some(meta.base_number),
                        Some(version_string(meta.base_number, s, d)),
                    )
                })
            })
            .unwrap_or((
                record.meta.map(|m| m.base_number),
                record.public_version.clone(),
            )),
        _ => match record.meta {
            Some(meta) => (Some(meta.base_number), record.public_version.clone()),
            None if prescription.is_some() => {
                let next: i64 = conn.query_row(
                    "SELECT COALESCE(MAX(base_number), 0) + 1 FROM plan_number",
                    [],
                    |row| row.get(0),
                )?;
                if next <= 999 {
                    (Some(next as u32), Some(version_string(next as u32, 1, 0)))
                } else {
                    (None, None)
                }
            }
            None => (None, None),
        },
    };
    let occurrences = prescription
        .as_ref()
        .map(|p| {
            p.expand()
                .map(|list| list.iter().map(PlanOccurrence::from).collect())
        })
        .transpose()?
        .unwrap_or_default();
    let token = preview_token(record, draft, source.as_ref(), prescription.as_ref())?;
    if conn.query_row("SELECT EXISTS(SELECT 1 FROM training_plan_revision WHERE plan_id<>?1 AND status='active' AND trim(name)=trim(?2))",params![record.plan_id, draft.name], |row| row.get::<_,bool>(0))? {
        issues.push(PlanIssue::error("NAME_CONFLICT","name",None,Some("name"),"已有同名启用计划，请更换名称。"));
    }
    let has_errors = issues
        .iter()
        .any(|issue| issue.severity == IssueSeverity::Error);
    let can_activate = !has_errors && (kind != DraftKind::Upgrade || !diff.is_empty());
    let preview = PlanPreview {
        revision_id: record.id.clone(),
        edit_version: record.edit_version,
        preview_token: token,
        name: draft.name.clone(),
        base_number,
        plan_code,
        can_activate,
        issues,
        diff,
        occurrences,
    };
    Ok((preview, prescription, source))
}

impl Store {
    /// Lightweight home cards: expanded step count and body areas extracted by SQLite JSON
    /// functions, never reading occurrences_json into Rust or deserializing guidance pins.
    pub fn home_plan_summaries(&self) -> StoreResult<Vec<(String, String, usize, Vec<String>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.name, \
                    (SELECT COUNT(*) FROM json_each(r.occurrences_json)) AS step_count \
             FROM training_plan_revision r \
             WHERE r.status = 'active' \
             ORDER BY r.activated_at DESC, r.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)? as usize,
            ))
        })?;
        let mut summaries = Vec::new();
        for row in rows {
            summaries.push(row?);
        }

        let mut area_stmt = self.conn.prepare(
            "SELECT r.id, area.value \
             FROM training_plan_revision r \
             JOIN json_each(r.occurrences_json) AS step \
             JOIN json_each(json_extract(step.value, '$.exercise.bodyAreas')) AS area \
             WHERE r.status = 'active' \
               AND typeof(area.value) = 'text' \
               AND trim(area.value) <> '' \
             ORDER BY r.id, CAST(step.key AS INTEGER), CAST(area.key AS INTEGER)",
        )?;
        let area_rows = area_stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut areas_by_id = std::collections::HashMap::<String, Vec<String>>::new();
        for row in area_rows {
            let (id, area) = row?;
            let entry = areas_by_id.entry(id).or_default();
            if !entry.iter().any(|existing| existing == &area) {
                entry.push(area);
            }
        }

        Ok(summaries
            .into_iter()
            .map(|(id, name, step_count)| {
                let areas = areas_by_id.remove(&id).unwrap_or_default();
                (id, name, step_count, areas)
            })
            .collect())
    }

    /// Active revisions for the training home selector: (revision_id, name, public_version).
    pub fn active_plans(&self) -> StoreResult<Vec<(String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.name, m.public_version \
             FROM training_plan_revision r \
             JOIN plan_revision_meta m ON m.revision_id = r.id \
             WHERE r.status = 'active' \
             ORDER BY r.activated_at DESC, r.name",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    /// One row per plan: the pending draft when present (never duplicated with the old
    /// active snapshot), otherwise the active revision.
    pub fn list_plans(&self) -> StoreResult<Vec<PlanListItem>> {
        let mut stmt = self.conn.prepare(&format!("{LIST_SELECT}
            WHERE r.status='draft' OR (r.status='active' AND NOT EXISTS (
                SELECT 1 FROM training_plan_revision pending WHERE pending.plan_id=r.plan_id AND pending.status='draft'))
            ORDER BY COALESCE(d.updated_at, p.updated_at) DESC, r.name"))?;
        Ok(stmt.query_map([], summary_row)?.collect::<Result<_, _>>()?)
    }

    pub fn list_plan_revisions(&self, plan_id: &str) -> StoreResult<Vec<PlanListItem>> {
        let mut stmt = self.conn.prepare(&format!(
            "{LIST_SELECT} WHERE r.plan_id=?1 ORDER BY r.revision_number DESC"
        ))?;
        Ok(stmt
            .query_map([plan_id], summary_row)?
            .collect::<Result<_, _>>()?)
    }

    pub fn get_plan(&self, revision_id: &str) -> StoreResult<PlanEditorData> {
        let record = load_revision(&self.conn, revision_id)?;
        build_editor_data(&self.conn, &record)
    }

    pub fn create_plan(
        &self,
        draft: &RawPlanDraft,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        let tx = self.begin_immediate()?;
        let plan_id = Uuid::new_v4().to_string();
        let revision_id = Uuid::new_v4().to_string();
        insert_new_plan_rows(
            &tx,
            &plan_id,
            &revision_id,
            DraftKind::New,
            None,
            None,
            &draft,
            now,
        )?;
        let record = load_revision(&tx, &revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    /// Persists the raw editing document verbatim, even when incomplete or invalid,
    /// and refreshes the normalized prescription only when the draft compiles cleanly.
    pub fn save_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        draft: &RawPlanDraft,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        if draft.items.len() > crate::prescription::MAX_PLAN_ITEMS {
            return Err(StoreError::Domain(
                "计划中的动作和动作组数量超过上限，请拆分计划。",
            ));
        }
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let (prescription, mut issues) = compile_draft(&tx, draft, true)?;
        let is_complete = prescription.is_some();
        let kind = record.draft_kind.unwrap_or(DraftKind::New);
        match kind {
            DraftKind::New | DraftKind::Copy if is_complete => {
                let base = match record.meta {
                    Some(meta) => meta.base_number,
                    None => allocate_base_number(&tx, record.requested_base_number)?,
                };
                upsert_meta(&tx, revision_id, &record.plan_id, base, 1, 0, now)?;
            }
            DraftKind::Upgrade if is_complete => {
                let source = load_active_revision(&tx, &record.plan_id)?;
                match (source, record.source_revision_id.as_deref()) {
                    (Some(source), Some(source_id)) if source.id == source_id => {
                        let before = parse_prescription(&source)?;
                        let changes =
                            diff_prescriptions(Some(&before), prescription.as_ref().unwrap());
                        if let Some(meta) = source.meta {
                            if let Some((s, d)) =
                                next_upgrade_parts(meta.structural, meta.dose, &changes)
                            {
                                upsert_meta(
                                    &tx,
                                    revision_id,
                                    &record.plan_id,
                                    meta.base_number,
                                    s,
                                    d,
                                    now,
                                )?;
                            } else {
                                tx.execute(
                                    "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                                    [revision_id],
                                )?;
                                issues.push(PlanIssue::warning(
                                    "NO_CHANGES",
                                    "plan",
                                    None,
                                    None,
                                    "当前升级草稿与启用版本没有差异；仅修改变更理由不构成升级。",
                                ));
                            }
                        }
                    }
                    _ => {
                        tx.execute(
                            "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                            [revision_id],
                        )?;
                        issues.push(PlanIssue::error(
                            "SOURCE_SUPERSEDED",
                            "plan",
                            None,
                            None,
                            "源版本已不再是当前启用版本，请重新基于最新启用版创建升级。",
                        ));
                    }
                }
            }
            DraftKind::Upgrade => {
                tx.execute(
                    "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                    [revision_id],
                )?;
            }
            _ => {}
        }
        let (prescription_json, occurrences_json, occurrence_count) = match &prescription {
            Some(p) => {
                let expanded = p.expand()?;
                let count = expanded.len();
                (
                    serde_json::to_string(p)?,
                    serde_json::to_string(&expanded)?,
                    count,
                )
            }
            None => ("{}".to_owned(), "[]".to_owned(), 0),
        };
        let issue_count = issues
            .iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .count();
        let affected = tx.execute(
            "UPDATE training_plan_revision \
             SET name = ?1, prescription_json = ?2, occurrences_json = ?3, edit_version = edit_version + 1 \
             WHERE id = ?4 AND status = 'draft' AND edit_version = ?5",
            params![draft.name, prescription_json, occurrences_json, revision_id, expected_edit_version as i64],
        )?;
        if affected != 1 {
            return Err(StoreError::StaleTarget);
        }
        tx.execute(
            "UPDATE plan_draft \
             SET format_version = ?1, document_json = ?2, is_complete = ?3, issue_count = ?4, occurrence_count = ?5, updated_at = ?6 \
             WHERE revision_id = ?7",
            params![
                draft.format_version,
                serde_json::to_string(draft)?,
                is_complete as i64,
                issue_count as i64,
                occurrence_count as i64,
                format_ts(now),
                revision_id,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![format_ts(now), record.plan_id],
        )?;
        let updated = load_revision(&tx, revision_id)?;
        let data = build_editor_data(&tx, &updated)?;
        tx.commit()?;
        Ok(data)
    }

    /// Read-only preview of the saved draft (or an optional unsaved in-memory draft).
    pub fn preview_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        draft: Option<&RawPlanDraft>,
    ) -> StoreResult<PlanPreview> {
        let record = load_revision(&self.conn, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let owned;
        let draft = match draft {
            Some(draft) => draft,
            None => {
                owned = serde_json::from_str(
                    record
                        .document_json
                        .as_deref()
                        .ok_or(StoreError::Domain("草稿缺少可编辑文档，请重新保存。"))?,
                )?;
                &owned
            }
        };
        evaluate_draft(&self.conn, &record, draft).map(|(preview, _, _)| preview)
    }

    /// Re-compiles the latest saved draft, verifies the preview token and source active
    /// revision, freezes every referenced exercise pin, and atomically replaces the active revision.
    pub fn activate_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        expected_preview_token: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanListItem> {
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let draft: RawPlanDraft = serde_json::from_str(
            record
                .document_json
                .as_deref()
                .ok_or(StoreError::Domain("草稿缺少可编辑文档，请重新保存。"))?,
        )?;
        let (preview, prescription, _) = evaluate_draft(&tx, &record, &draft)?;
        if preview.preview_token != expected_preview_token {
            return Err(StoreError::StaleTarget);
        }
        if !preview.can_activate {
            return Err(StoreError::Domain(
                "草稿尚未完善或与启用版本无差异，请根据问题清单修正后再启用。",
            ));
        }
        let mut prescription =
            prescription.ok_or(StoreError::Domain("草稿尚未形成有效处方，无法启用。"))?;
        for item in &mut prescription.items {
            match item {
                PlanItem::Action(action) => {
                    action.exercise = eligible_pin(&tx, &action.exercise.content.sha256, true)?;
                }
                PlanItem::Group(group) => {
                    for member in &mut group.members {
                        member.exercise = eligible_pin(&tx, &member.exercise.content.sha256, true)?;
                    }
                }
            }
        }
        prescription.validate_for_activation()?;
        let occurrences = prescription.expand()?;
        if occurrences.is_empty() {
            return Err(StoreError::Domain("计划至少需要一个可执行动作才能启用。"));
        }
        if record.draft_kind != Some(DraftKind::Upgrade) && record.meta.is_none() {
            let base = allocate_base_number(&tx, record.requested_base_number)?;
            upsert_meta(&tx, revision_id, &record.plan_id, base, 1, 0, now)?;
        }
        let timestamp = format_ts(now);
        tx.execute(
            "UPDATE training_plan_revision SET status = 'superseded' WHERE plan_id = ?1 AND status = 'active'",
            [&record.plan_id],
        )?;
        let affected = tx.execute(
            "UPDATE training_plan_revision \
             SET status = 'active', name = ?1, prescription_json = ?2, occurrences_json = ?3, activated_at = ?4 \
             WHERE id = ?5 AND status = 'draft' AND edit_version = ?6",
            params![
                prescription.name,
                serde_json::to_string(&prescription)?,
                serde_json::to_string(&occurrences)?,
                timestamp,
                revision_id,
                expected_edit_version as i64,
            ],
        )?;
        if affected != 1 {
            return Err(StoreError::StaleTarget);
        }
        tx.execute(
            "UPDATE plan_draft SET is_complete = 1, issue_count = 0, occurrence_count = ?1, updated_at = ?2 WHERE revision_id = ?3",
            params![occurrences.len() as i64, timestamp, revision_id],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, record.plan_id],
        )?;
        let activated = load_revision(&tx, revision_id)?;
        let summary = to_list_item(&activated, None);
        tx.commit()?;
        Ok(summary)
    }

    /// Copies any revision into an independent new plan with a unique name and fresh node IDs.
    pub fn copy_plan(&self, revision_id: &str, now: DateTime<Utc>) -> StoreResult<PlanEditorData> {
        let tx = self.begin_immediate()?;
        let source = load_revision(&tx, revision_id)?;
        let mut draft = match &source.document_json {
            Some(json) => serde_json::from_str(json)?,
            None => raw_from_prescription(&parse_prescription(&source)?),
        };
        regenerate_ids(&mut draft);
        draft.name = unique_copy_name(&tx, &draft.name)?;
        draft.rationale = String::new();
        let plan_id = Uuid::new_v4().to_string();
        let new_revision_id = Uuid::new_v4().to_string();
        insert_new_plan_rows(
            &tx,
            &plan_id,
            &new_revision_id,
            DraftKind::Copy,
            None,
            None,
            &draft,
            now,
        )?;
        let record = load_revision(&tx, &new_revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    /// Creates an upgrade draft from the plan's latest active revision, or returns the
    /// existing draft so editing continues without creating a second draft.
    pub fn upgrade_plan(&self, plan_id: &str, now: DateTime<Utc>) -> StoreResult<PlanEditorData> {
        if is_builtin_plan_id(plan_id) {
            return Err(StoreError::Domain(
                "内置计划不能直接升级，请先复制为独立草稿。",
            ));
        }
        let tx = self.begin_immediate()?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM training_plan_revision WHERE plan_id = ?1 AND status = 'draft'",
                [plan_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(revision_id) = existing {
            let record = load_revision(&tx, &revision_id)?;
            let data = build_editor_data(&tx, &record)?;
            tx.commit()?;
            return Ok(data);
        }
        let source = load_active_revision(&tx, plan_id)?
            .ok_or(StoreError::Domain("该计划还没有已启用版本，无法修改计划。"))?;
        let prescription = parse_prescription(&source)?;
        let draft = raw_from_prescription(&prescription);
        let revision_id = Uuid::new_v4().to_string();
        let next_number: i64 = tx.query_row(
            "SELECT COALESCE(MAX(revision_number), 0) + 1 FROM training_plan_revision WHERE plan_id = ?1",
            [plan_id],
            |row| row.get(0),
        )?;
        let timestamp = format_ts(now);
        tx.execute(
            "INSERT INTO training_plan_revision \
             (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at) \
             VALUES (?1, ?2, ?3, 'draft', ?4, ?5, ?6, 1, ?7)",
            params![
                revision_id,
                plan_id,
                next_number,
                prescription.name,
                source.prescription_json,
                source.occurrences_json,
                timestamp,
            ],
        )?;
        tx.execute(
            "INSERT INTO plan_draft (revision_id, kind, source_revision_id, format_version, document_json, is_complete, occurrence_count, created_at, updated_at) \
             VALUES (?1, 'upgrade', ?2, ?3, ?4, 1, ?5, ?6, ?6)",
            params![
                revision_id,
                source.id,
                DRAFT_FORMAT_VERSION,
                serde_json::to_string(&draft)?,
                source.occurrence_count as i64,
                timestamp,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, plan_id],
        )?;
        let record = load_revision(&tx, &revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    pub fn discard_plan(&self, revision_id: &str, expected_edit_version: u64) -> StoreResult<()> {
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let referenced: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_session WHERE plan_revision_id = ?1) OR EXISTS(SELECT 1 FROM plan_draft WHERE revision_id = ?1 AND original_bytes IS NOT NULL)",
            [revision_id],
            |row| row.get(0),
        )?;
        if referenced {
            return Err(StoreError::Domain(
                "该计划已被引用或保留导入原件，不能删除。",
            ));
        }
        tx.execute(
            "DELETE FROM plan_draft WHERE revision_id = ?1",
            [revision_id],
        )?;
        tx.execute(
            "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
            [revision_id],
        )?;
        tx.execute(
            "DELETE FROM training_plan_revision WHERE id = ?1 AND status = 'draft'",
            [revision_id],
        )?;
        let remaining: i64 = tx.query_row(
            "SELECT count(*) FROM training_plan_revision WHERE plan_id = ?1",
            [&record.plan_id],
            |row| row.get(0),
        )?;
        if remaining == 0 {
            tx.execute("DELETE FROM training_plan WHERE id = ?1", [&record.plan_id])?;
        }
        tx.commit()?;
        Ok(())
    }
}

fn canonical_builtin_active(conn: &Connection, plan_id: &str) -> StoreResult<Option<String>> {
    conn.query_row(
        "SELECT id FROM training_plan_revision WHERE plan_id = ?1 AND status = 'active'",
        [plan_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(StoreError::from)
}

// Compare immutable import identities, never names or the user's edited draft.
fn original_item_ids(bytes: &[u8]) -> Vec<String> {
    #[derive(Deserialize)]
    struct OriginalEnvelope {
        plan: OriginalBody,
    }
    #[derive(Deserialize)]
    struct OriginalBody {
        items: Vec<OriginalItem>,
    }
    #[derive(Deserialize)]
    struct OriginalItem {
        id: String,
    }
    let mut ids = serde_json::from_slice::<OriginalEnvelope>(bytes)
        .map(|envelope| {
            envelope
                .plan
                .items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    ids.sort();
    ids
}

fn legacy_builtin_active_exists(
    conn: &Connection,
    template: &BuiltinTemplate,
) -> StoreResult<bool> {
    let mut stmt = conn.prepare(
        "SELECT d.original_sha256, d.original_bytes \
         FROM plan_draft d \
         JOIN training_plan_revision r ON r.id = d.revision_id \
         WHERE r.status IN ('active', 'draft') \
           AND d.original_bytes IS NOT NULL \
           AND r.plan_id NOT IN (?1, ?2)",
    )?;
    let mut rows = stmt.query(params![
        BUILTIN_PLAN_SPECS[0].plan_id,
        BUILTIN_PLAN_SPECS[1].plan_id
    ])?;
    while let Some(row) = rows.next()? {
        if row.get_ref(0)?.as_str().ok() == Some(template.sha256.as_str())
            || original_item_ids(
                row.get_ref(1)?
                    .as_blob()
                    .map_err(|_| StoreError::Domain("计划原件格式错误。"))?,
            ) == template.item_ids
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn install_builtin_plan(
    tx: &Transaction<'_>,
    spec: &BuiltinPlanSpec,
    template: &BuiltinTemplate,
    now: DateTime<Utc>,
) -> StoreResult<()> {
    let (prescription, issues) = compile_draft(tx, &template.draft, true)?;
    let mut prescription = prescription
        .filter(|_| !issues.iter().any(|i| i.severity == IssueSeverity::Error))
        .ok_or(StoreError::Domain("内置计划处方校验未通过，无法启用。"))?;
    for item in &mut prescription.items {
        match item {
            PlanItem::Action(action) => {
                action.exercise = eligible_pin(&tx, &action.exercise.content.sha256, true)?;
            }
            PlanItem::Group(group) => {
                for member in &mut group.members {
                    member.exercise = eligible_pin(&tx, &member.exercise.content.sha256, true)?;
                }
            }
        }
    }
    prescription.validate_for_activation()?;
    let occurrences = prescription.expand()?;
    if occurrences.is_empty() {
        return Err(StoreError::Domain("内置计划没有可执行动作，无法启用。"));
    }

    let plan_exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
        [spec.plan_id],
        |row| row.get(0),
    )?;
    let timestamp = format_ts(now);
    let base = if plan_exists {
        let existing_base: Option<u32> = tx
            .query_row(
                "SELECT base_number FROM plan_number WHERE plan_id = ?1",
                [spec.plan_id],
                |row| row.get(0),
            )
            .optional()?;
        match existing_base {
            Some(base) => base,
            None => allocate_base_number(&tx, None)?,
        }
    } else {
        tx.execute(
            "INSERT INTO training_plan (id, created_at, updated_at) VALUES (?1, ?2, ?2)",
            params![spec.plan_id, timestamp],
        )?;
        allocate_base_number(&tx, None)?
    };
    let structural: u32 = tx.query_row(
        "SELECT COALESCE(MAX(structural), 0) + 1 FROM plan_revision_meta WHERE base_number = ?1",
        [base],
        |row| row.get(0),
    )?;
    let next_number: i64 = tx.query_row(
        "SELECT COALESCE(MAX(revision_number), 0) + 1 FROM training_plan_revision WHERE plan_id = ?1",
        [spec.plan_id],
        |row| row.get(0),
    )?;
    let revision_id = Uuid::new_v4().to_string();
    let prescription_json = serde_json::to_string(&prescription)?;
    let occurrences_json = serde_json::to_string(&occurrences)?;
    tx.execute(
        "INSERT INTO training_plan_revision \
         (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at, activated_at) \
         VALUES (?1, ?2, ?3, 'active', ?4, ?5, ?6, 1, ?7, ?7)",
        params![
            revision_id,
            spec.plan_id,
            next_number,
            prescription.name,
            prescription_json,
            occurrences_json,
            timestamp,
        ],
    )?;
    tx.execute(
        "INSERT INTO plan_draft \
         (revision_id, kind, format_version, document_json, is_complete, issue_count, occurrence_count, created_at, updated_at) \
         VALUES (?1, 'new', ?2, ?3, 1, 0, ?4, ?5, ?5)",
        params![
            revision_id,
            template.draft.format_version,
            serde_json::to_string(&template.draft)?,
            occurrences.len() as i64,
            timestamp,
        ],
    )?;
    upsert_meta(&tx, &revision_id, spec.plan_id, base, structural, 0, now)?;
    tx.execute(
        "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
        params![timestamp, spec.plan_id],
    )?;
    Ok(())
}

impl Store {
    /// Installs missing built-in Pilates plans once per root. A canonical plan row left
    /// behind with only superseded revisions is a removal tombstone and is never revived
    /// automatically. Number exhaustion or legacy duplicates never block plan listing.
    pub fn ensure_builtin_plans(&mut self) -> StoreResult<()> {
        let mut missing = Vec::new();
        for (index, spec) in BUILTIN_PLAN_SPECS.iter().enumerate() {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
                [spec.plan_id],
                |row| row.get(0),
            )?;
            if !exists {
                missing.push((index, spec));
            }
        }
        if missing.is_empty() {
            return Ok(());
        }
        let tx = self.begin_immediate()?;
        let templates = builtin_templates()?;
        let now = Utc::now();
        for (index, spec) in missing {
            let still_missing: bool = tx.query_row(
                "SELECT NOT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
                [spec.plan_id],
                |row| row.get(0),
            )?;
            if !still_missing || legacy_builtin_active_exists(&tx, &templates[index])? {
                continue;
            }
            let next_base: i64 = tx.query_row(
                "SELECT COALESCE(MAX(base_number), 0) + 1 FROM plan_number",
                [],
                |row| row.get(0),
            )?;
            if next_base > 999 {
                continue;
            }
            install_builtin_plan(&tx, spec, &templates[index], now)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn builtin_plans(&self) -> StoreResult<Vec<BuiltinPlan>> {
        let templates = builtin_templates()?;
        let mut result = Vec::with_capacity(BUILTIN_PLAN_SPECS.len());
        for (index, spec) in BUILTIN_PLAN_SPECS.iter().enumerate() {
            let active_id = canonical_builtin_active(&self.conn, spec.plan_id)?;
            let (revision_id, added) = match active_id {
                Some(revision_id) => (Some(revision_id), true),
                None => {
                    let legacy = legacy_builtin_active_exists(&self.conn, &templates[index])?;
                    (None, legacy)
                }
            };
            result.push(BuiltinPlan {
                key: spec.key.to_owned(),
                name: templates[index].draft.name.clone(),
                revision_id,
                added,
            });
        }
        Ok(result)
    }

    pub fn set_builtin_plan(&mut self, key: &str, revision_id: Option<&str>) -> StoreResult<()> {
        let (index, spec) = BUILTIN_PLAN_SPECS
            .iter()
            .enumerate()
            .find(|(_, spec)| spec.key == key)
            .ok_or(StoreError::Domain("未知的内置计划。"))?;
        let tx = self.begin_immediate()?;
        let now = Utc::now();
        match revision_id {
            Some(revision_id) => {
                let changed = tx.execute(
                    "UPDATE training_plan_revision SET status = 'superseded' \
                     WHERE id = ?1 AND plan_id = ?2 AND status = 'active'",
                    params![revision_id, spec.plan_id],
                )?;
                if changed != 1 {
                    return Err(StoreError::StaleTarget);
                }
                tx.execute(
                    "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
                    params![format_ts(now), spec.plan_id],
                )?;
            }
            None => {
                let templates = builtin_templates()?;
                let template = &templates[index];
                if canonical_builtin_active(&tx, spec.plan_id)?.is_none()
                    && !legacy_builtin_active_exists(&tx, template)?
                {
                    install_builtin_plan(&tx, spec, template, now)?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn insert_new_plan_rows(
    tx: &Transaction<'_>,
    plan_id: &str,
    revision_id: &str,
    kind: DraftKind,
    source_revision_id: Option<&str>,
    requested_base_number: Option<u32>,
    draft: &RawPlanDraft,
    now: DateTime<Utc>,
) -> StoreResult<()> {
    let timestamp = format_ts(now);
    let (prescription, issues) = compile_draft(tx, draft, true)?;
    let (prescription_json, occurrences_json, occurrence_count) = match &prescription {
        Some(p) => {
            let expanded = p.expand()?;
            let count = expanded.len();
            (
                serde_json::to_string(p)?,
                serde_json::to_string(&expanded)?,
                count,
            )
        }
        None => ("{}".to_owned(), "[]".to_owned(), 0),
    };
    let issue_count = issues
        .iter()
        .filter(|i| i.severity == IssueSeverity::Error)
        .count();
    tx.execute(
        "INSERT INTO training_plan (id, created_at, updated_at) VALUES (?1, ?2, ?2)",
        params![plan_id, timestamp],
    )?;
    tx.execute(
        "INSERT INTO training_plan_revision \
         (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at) \
         VALUES (?1, ?2, 1, 'draft', ?3, ?4, ?5, 1, ?6)",
        params![revision_id, plan_id, draft.name, prescription_json, occurrences_json, timestamp],
    )?;
    tx.execute(
        "INSERT INTO plan_draft \
         (revision_id, kind, source_revision_id, requested_base_number, format_version, document_json, is_complete, issue_count, occurrence_count, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            revision_id,
            kind.as_str(),
            source_revision_id,
            requested_base_number,
            draft.format_version,
            serde_json::to_string(draft)?,
            prescription.is_some() as i64,
            issue_count as i64,
            occurrence_count as i64,
            timestamp,
        ],
    )?;
    if prescription.is_some() {
        let base = allocate_base_number(tx, requested_base_number)?;
        upsert_meta(tx, revision_id, plan_id, base, 1, 0, now)?;
    }
    Ok(())
}
// ---------------------------------------------------------------------------
// PH10 standalone import/export (Rust Store API only; Exchange owns wire IPC)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
struct StandalonePlanFile {
    #[serde(rename = "schema")]
    _schema: String,
    #[serde(rename = "schema_version")]
    _schema_version: u32,
    #[serde(default)]
    source_version: Option<String>,
    intent: ImportIntent,
    #[serde(default)]
    target_base_number: Option<u32>,
    #[serde(default)]
    plan_code: Option<String>,
    #[serde(default)]
    change_description: Option<String>,
    plan: StandalonePlanBody,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ImportIntent {
    New,
    Upgrade,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StandalonePlanBody {
    #[serde(default = "crate::plan_draft::default_format_version")]
    format_version: u32,
    name: String,
    #[serde(default)]
    purpose: String,
    #[serde(default)]
    rationale: String,
    #[serde(default)]
    items: Vec<RawPlanItem>,
}

struct ParsedStandalone {
    diff: Vec<PlanDiffEntry>,
    occurrences: Vec<PlanOccurrence>,
    intent: DraftKind,
    target_base_number: Option<u32>,
    draft: RawPlanDraft,
    issues: Vec<PlanIssue>,
    warnings: Vec<PlanIssue>,
}

fn parse_base_from_code(code: &str) -> Option<u32> {
    let rest = code.strip_prefix("plan-")?;
    let mut parts = rest.split('.');
    let base = parts.next()?.parse::<u32>().ok()?;
    let major = parts.next()?;
    let minor = parts.next()?;
    if parts.next().is_some()
        || base == 0
        || major.is_empty()
        || minor.is_empty()
        || !major.bytes().all(|b| b.is_ascii_digit())
        || !minor.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some(base)
}

fn parse_standalone(conn: &Connection, bytes: &[u8]) -> StoreResult<ParsedStandalone> {
    let value = parse_strict_json(bytes).map_err(StoreError::Domain)?;
    match value.get("schema").and_then(Value::as_str) {
        Some(PLAN_SCHEMA) => {}
        _ => {
            return Err(StoreError::Domain(
                "不是受支持的 TrainingFeedback 计划文件。",
            ));
        }
    }
    match value.get("schema_version").and_then(Value::as_u64) {
        Some(version) if version == u64::from(EXCHANGE_SCHEMA_VERSION) => {}
        Some(2..=5) => {
            return Err(StoreError::Domain(
                "这是旧版应用的计划文件格式，当前版本不支持直接导入。",
            ));
        }
        _ => {
            return Err(StoreError::Domain(
                "计划文件格式版本不受支持，请使用当前版本导出的计划文件。",
            ));
        }
    }
    let file: StandalonePlanFile = serde_json::from_value(value)
        .map_err(|_| StoreError::Domain("计划文件字段缺失或类型不正确。"))?;
    if file
        .target_base_number
        .is_some_and(|n| !(1..=999).contains(&n))
    {
        return Err(StoreError::Domain("计划基础编号必须在 001 到 999 之间。"));
    }
    if file
        .source_version
        .as_deref()
        .is_some_and(|v| parse_base_from_code(v).is_none())
    {
        return Err(StoreError::Domain("计划来源版本格式无效。"));
    }
    let baseline = match file.intent {
        ImportIntent::New => {
            if file.plan_code.is_some() || file.target_base_number.is_some() {
                return Err(StoreError::Domain(
                    "新建计划不能指定目标编号或替代现有版本。",
                ));
            }
            None
        }
        ImportIntent::Upgrade => {
            let code = file
                .plan_code
                .as_deref()
                .ok_or(StoreError::Domain("升级需要指定原计划版本。"))?;
            let (id, plan_id): (String, String) = conn.query_row(
                "SELECT r.id, r.plan_id FROM training_plan_revision r JOIN plan_revision_meta m ON m.revision_id=r.id
                 WHERE r.status='active' AND m.public_version=?1 AND m.base_number=?2
                 AND NOT EXISTS(SELECT 1 FROM training_plan_revision d WHERE d.plan_id=r.plan_id AND d.status='draft')",
                params![code,file.target_base_number], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(StoreError::Domain("升级目标不是当前启用版或已有草稿，请重新核对计划。"))?;
            if is_builtin_plan_id(&plan_id) {
                return Err(StoreError::Domain(
                    "内置计划不支持升级导入，请改用新建或复制计划。",
                ));
            }
            Some(parse_prescription(&load_revision(conn, &id)?)?)
        }
    };
    let rationale = if file.plan.rationale.trim().is_empty() {
        file.change_description.unwrap_or_default()
    } else {
        file.plan.rationale
    };
    let draft = RawPlanDraft {
        format_version: file.plan.format_version,
        name: file.plan.name,
        purpose: file.plan.purpose,
        rationale,
        items: file.plan.items,
    };
    for item in &draft.items {
        let check = |reference: Option<&str>, name: &str, sets: &[RawDose]| -> StoreResult<()> {
            if let Some(reference) = reference {
                let pin = eligible_pin(conn, reference, false)?;
                if !name.is_empty() && pin.name != name {
                    return Err(StoreError::Domain(
                        "文件中的动作名与指定动作版本不符，请核对后重试。",
                    ));
                }
            }
            let mut ids = HashSet::new();
            for (index, dose) in sets.iter().enumerate() {
                if dose
                    .id
                    .as_deref()
                    .is_some_and(|id| !is_stable_key(id) || !ids.insert(id))
                    || dose.order.is_some_and(|order| order as usize != index + 1)
                {
                    return Err(StoreError::Domain(
                        "同一动作的剂量组编号重复或顺序与文件不符。",
                    ));
                }
            }
            Ok(())
        };
        match item {
            RawPlanItem::Action(a) => check(a.exercise_ref.as_deref(), &a.exercise_name, &a.sets)?,
            RawPlanItem::Group(g) => {
                for m in &g.members {
                    check(m.exercise_ref.as_deref(), &m.exercise_name, &m.sets)?;
                }
            }
        }
    }
    let (prescription, issues) = compile_draft(conn, &draft, true)?;
    let mut diff = Vec::new();
    let mut occurrences = Vec::new();
    if let Some(plan) = prescription.as_ref() {
        diff = diff_prescriptions(baseline.as_ref(), plan);
        if baseline.is_some() && diff.is_empty() {
            return Err(StoreError::Domain("升级文件未改变处方。"));
        }
        occurrences = plan.expand()?.iter().map(PlanOccurrence::from).collect();
    }
    let mut warnings = Vec::new();
    if prescription.is_some() && issues.is_empty() {
        warnings.push(PlanIssue::warning(
            "READY_TO_IMPORT",
            "plan",
            None,
            None,
            "处方结构完整，可导入为草稿；导入不会启用计划。",
        ));
    }
    let intent = match file.intent {
        ImportIntent::New => DraftKind::New,
        ImportIntent::Upgrade => DraftKind::Upgrade,
    };
    Ok(ParsedStandalone {
        diff,
        occurrences,
        intent,
        target_base_number: file.target_base_number,
        draft,
        issues,
        warnings,
    })
}

impl Store {
    /// Validates a standalone UTF-8 plan file without writing anything to the root.
    pub fn validate_standalone_plan(&self, bytes: &[u8]) -> StoreResult<StandalonePlanPreview> {
        match parse_standalone(&self.conn, bytes) {
            Ok(parsed) => {
                let valid = !parsed
                    .issues
                    .iter()
                    .any(|i| i.severity == IssueSeverity::Error)
                    && !parsed.draft.name.trim().is_empty();
                Ok(StandalonePlanPreview {
                    file_name: None,
                    valid,
                    name: parsed.draft.name,
                    intent: parsed.intent,
                    issues: parsed.issues,
                    warnings: parsed.warnings,
                    diff: parsed.diff,
                    occurrences: parsed.occurrences,
                })
            }
            Err(error) => Ok(StandalonePlanPreview {
                file_name: None,
                valid: false,
                name: String::new(),
                intent: DraftKind::New,
                issues: vec![PlanIssue::error(
                    "IMPORT_INVALID",
                    "file",
                    None,
                    None,
                    error.message(),
                )],
                warnings: Vec::new(),
                diff: Vec::new(),
                occurrences: Vec::new(),
            }),
        }
    }

    /// Re-validates a standalone plan file and stores it as a draft together with the
    /// untouched original bytes in the same immediate transaction.
    pub fn import_plan_draft(
        &self,
        file_name: Option<&str>,
        bytes: &[u8],
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        let tx = self.begin_immediate()?;
        let parsed = parse_standalone(&tx, bytes)?;
        if parsed
            .issues
            .iter()
            .any(|i| i.severity == IssueSeverity::Error)
            || parsed.draft.name.trim().is_empty()
        {
            return Err(StoreError::Domain("计划文件校验未通过，尚未保存计划。"));
        }
        if file_name.is_some_and(|name| name.len() > 512) {
            return Err(StoreError::Domain("导入文件名过长。"));
        }
        let plan_id = Uuid::new_v4().to_string();
        let revision_id = Uuid::new_v4().to_string();
        let sha256 = hex_sha256(bytes);
        match parsed.intent {
            DraftKind::Copy => return Err(StoreError::Domain("不支持从外部文件复制内部草稿。")),
            DraftKind::New => {
                insert_new_plan_rows(
                    &tx,
                    &plan_id,
                    &revision_id,
                    DraftKind::New,
                    None,
                    parsed.target_base_number,
                    &parsed.draft,
                    now,
                )?;
            }
            DraftKind::Upgrade => {
                let base = parsed
                    .target_base_number
                    .ok_or(StoreError::Domain("升级导入需要填写目标基础编号。"))?;
                let target: Option<(String, String)> = tx
                    .query_row(
                        "SELECT r.plan_id, r.id FROM training_plan_revision r \
                         JOIN plan_revision_meta m ON m.revision_id = r.id \
                         WHERE m.base_number = ?1 AND r.status = 'active'",
                        [base],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;
                let (target_plan_id, source_id) =
                    target.ok_or(StoreError::Domain("找不到该基础编号对应的已启用计划。"))?;
                let existing: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM training_plan_revision WHERE plan_id = ?1 AND status = 'draft')",
                    [&target_plan_id],
                    |row| row.get(0),
                )?;
                if existing {
                    return Err(StoreError::Domain(
                        "该计划已有草稿，请先完成或放弃现有草稿。",
                    ));
                }
                let source = load_revision(&tx, &source_id)?;
                let next_number: i64 = tx.query_row(
                    "SELECT COALESCE(MAX(revision_number), 0) + 1 FROM training_plan_revision WHERE plan_id = ?1",
                    [&target_plan_id],
                    |row| row.get(0),
                )?;
                let timestamp = format_ts(now);
                let (prescription, _) = compile_draft(&tx, &parsed.draft, true)?;
                let prescription =
                    prescription.ok_or(StoreError::Domain("升级草稿处方不完整，无法导入。"))?;
                let occurrences = prescription.expand()?;
                let changes =
                    diff_prescriptions(Some(&parse_prescription(&source)?), &prescription);
                let meta = source
                    .meta
                    .ok_or(StoreError::Domain("源启用版本缺少计划编号记录。"))?;
                let (s, d) = next_upgrade_parts(meta.structural, meta.dose, &changes)
                    .ok_or(StoreError::Domain("导入的升级计划与当前启用版本没有差异。"))?;
                tx.execute(
                    "INSERT INTO training_plan_revision \
                     (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at) \
                     VALUES (?1, ?2, ?3, 'draft', ?4, ?5, ?6, 1, ?7)",
                    params![
                        revision_id,
                        target_plan_id,
                        next_number,
                        parsed.draft.name,
                        serde_json::to_string(&prescription)?,
                        serde_json::to_string(&occurrences)?,
                        timestamp,
                    ],
                )?;
                tx.execute(
                    "INSERT INTO plan_draft \
                     (revision_id, kind, source_revision_id, format_version, document_json, is_complete, occurrence_count, created_at, updated_at) \
                     VALUES (?1, 'upgrade', ?2, ?3, ?4, 1, ?5, ?6, ?6)",
                    params![
                        revision_id,
                        source_id,
                        DRAFT_FORMAT_VERSION,
                        serde_json::to_string(&parsed.draft)?,
                        occurrences.len() as i64,
                        timestamp,
                    ],
                )?;
                upsert_meta(
                    &tx,
                    &revision_id,
                    &target_plan_id,
                    meta.base_number,
                    s,
                    d,
                    now,
                )?;
                tx.execute(
                    "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
                    params![timestamp, target_plan_id],
                )?;
            }
        }
        tx.execute(
            "UPDATE plan_draft SET original_file_name = ?2, original_bytes = ?3, original_sha256 = ?4 WHERE revision_id = ?1",
            params![revision_id, file_name, bytes, sha256],
        )?;
        let record = load_revision(&tx, &revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    /// Returns the normalized prescription and preserved original bytes for export (PH10).
    pub fn get_plan_export(&self, revision_id: &str) -> StoreResult<PlanExportData> {
        let record = load_revision(&self.conn, revision_id)?;
        if record.status == crate::plan_draft::PlanRevisionStatus::Draft && !record.is_complete {
            return Err(StoreError::Domain(
                "草稿尚未完善，不能导出计划文件；请先补全并保存。",
            ));
        }
        if record.status == crate::plan_draft::PlanRevisionStatus::Draft {
            let raw: RawPlanDraft = serde_json::from_str(
                record
                    .document_json
                    .as_deref()
                    .ok_or(StoreError::StaleTarget)?,
            )?;
            let (preview, _, _) = evaluate_draft(&self.conn, &record, &raw)?;
            if !preview.can_activate {
                return Err(StoreError::Domain("计划当前无法启用，请修正后再导出。"));
            }
        }
        let original: Option<(Option<String>, Option<Vec<u8>>)> = self
            .conn
            .query_row(
                "SELECT original_file_name, original_bytes FROM plan_draft WHERE revision_id = ?1",
                [revision_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let (file_name, bytes) = original.unwrap_or((None, None));
        Ok(PlanExportData {
            revision_id: record.id.clone(),
            plan_id: record.plan_id.clone(),
            status: record.status,
            plan_code: record.public_version.clone().ok_or(StoreError::Domain(
                "该草稿尚未分配正式计划编号，请先保存完整草稿或启用。",
            ))?,
            name: record.name.clone(),
            prescription: parse_prescription(&record)?,
            original_file_name: file_name,
            original_bytes: bytes,
        })
    }
}
