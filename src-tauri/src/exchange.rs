//! Phase 10 external handoff contracts (plan v1 and evidence v1).
//!
//! Pure serialization, Markdown projection and stored-ZIP packaging. All facts
//! come from immutable plan/session pins and root-local review rows; this module
//! never infers approvals, performance or missing images.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::prescription::{Occurrence, Prescription};
use crate::session::{
    AbortReason, NextDayFeedback, OccurrenceResult, SessionBatch, SessionEvent, SessionStatus,
};
use crate::storage::library::ExerciseReviewRecord;
use crate::storage::plans::RawPlanDraft;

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
    pub status: crate::storage::training::PlanRevisionStatus,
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
    use crate::prescription::{Phase, Unit};
    use crate::storage::plans::{ExecutionMode, RawAction, RawDose, RawPlanItem};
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

pub fn render_plan_markdown(
    envelope: &StandalonePlanEnvelope,
    status: Option<crate::storage::training::PlanRevisionStatus>,
    original_file_name: Option<&str>,
    original_sha256: Option<&str>,
    images: &[EvidenceAsset],
    warnings: &[String],
) -> String {
    use crate::storage::plans::RawPlanItem;
    let mut out = String::from("# 训练计划交接\n\n");
    out.push_str(&format!(
        "- 合同：`{}` v{}\n- 导出意图：`{}`\n",
        envelope.schema,
        envelope.schema_version,
        match envelope.intent {
            PlanExportIntent::New => "new（导入为新草稿）",
            PlanExportIntent::Upgrade => "upgrade（导入为升级草稿）",
        }
    ));
    if let Some(status) = status {
        out.push_str(&format!("- 源版本状态：`{}`\n", status_label(status)));
    }
    if let Some(code) = &envelope.source_version {
        out.push_str(&format!("- 来源版本：`{code}`\n"));
    }
    if let Some(base) = envelope.target_base_number {
        out.push_str(&format!("- 目标基础编号：`{base:03}`\n"));
    }
    if let Some(code) = &envelope.plan_code {
        out.push_str(&format!("- 目标启用版本：`{code}`\n"));
    }
    if let Some(change) = &envelope.change_description {
        out.push_str(&format!("- 变更说明：{change}\n"));
    }
    match (original_file_name, original_sha256) {
        (Some(name), Some(hash)) => out.push_str(&format!(
            "- 随附原件：`original/{}`（SHA-256 `{hash}`）\n",
            safe_leaf_name(name).unwrap_or_else(|| "original.json".to_owned())
        )),
        _ => out.push_str("- 随附原件：无（非文件导入或原件未保留）\n"),
    }
    out.push_str("- 计划内容：仅保存为草稿，不代表已启用、已审核或已执行。\n\n");
    if !warnings.is_empty() {
        out.push_str("## 警告\n\n");
        for warning in warnings {
            out.push_str(&format!("- {warning}\n"));
        }
        out.push('\n');
    }
    out.push_str(&format!("## {}\n\n", envelope.plan.name));
    if !envelope.plan.purpose.is_empty() {
        out.push_str(&format!("**训练目标**：{}\n\n", envelope.plan.purpose));
    }
    if !envelope.plan.rationale.is_empty() {
        out.push_str(&format!("**编排理由**：{}\n\n", envelope.plan.rationale));
    }
    out.push_str(
        "| 序号 | 类型 | 动作/组名 | 阶段 | 处方摘要 |\n| --- | --- | --- | --- | --- |\n",
    );
    for (index, item) in envelope.plan.items.iter().enumerate() {
        match item {
            RawPlanItem::Action(action) => {
                let sets = action
                    .sets
                    .iter()
                    .map(|set| format!("{} {}", set.value, unit_label(action.unit)))
                    .collect::<Vec<_>>()
                    .join(" / ");
                out.push_str(&format!(
                    "| {} | 独立动作 | {} | {} | {} 组（{}）· 组后休息 {} 秒 |\n",
                    index + 1,
                    markdown_cell(&action.exercise_name),
                    phase_label(action.phase),
                    action.sets.len(),
                    markdown_cell(&sets),
                    action.rest_after_seconds
                ));
            }
            RawPlanItem::Group(group) => {
                let members = group
                    .members
                    .iter()
                    .map(|member| format!("{}（{} 组）", member.exercise_name, member.sets.len()))
                    .collect::<Vec<_>>()
                    .join("、");
                out.push_str(&format!(
                    "| {} | 动作组 | {} | {} | {} 轮 · {} |\n",
                    index + 1,
                    markdown_cell(&group.name),
                    phase_label(group.phase),
                    group.round_count,
                    markdown_cell(&members)
                ));
            }
        }
    }
    out.push('\n');
    if !images.is_empty() {
        out.push_str("## 引用图片\n\n");
        push_asset_table(&mut out, images);
    }
    out
}

fn status_label(status: crate::storage::training::PlanRevisionStatus) -> &'static str {
    match status {
        crate::storage::training::PlanRevisionStatus::Draft => "draft",
        crate::storage::training::PlanRevisionStatus::Active => "active",
        crate::storage::training::PlanRevisionStatus::Superseded => "superseded",
    }
}

fn phase_label(phase: Option<crate::prescription::Phase>) -> &'static str {
    match phase {
        Some(crate::prescription::Phase::Preparation) => "准备",
        Some(crate::prescription::Phase::Main) => "主训练",
        Some(crate::prescription::Phase::Cooldown) => "放松",
        None => "未指定",
    }
}

fn unit_label(unit: Option<crate::prescription::Unit>) -> &'static str {
    use crate::prescription::Unit;
    match unit {
        Some(Unit::Reps) => "次",
        Some(Unit::Seconds) => "秒",
        Some(Unit::Minutes) => "分钟",
        Some(Unit::Breaths) => "呼吸",
        Some(Unit::Free) => "自由",
        None => "未指定",
    }
}

fn side_label(side: Option<crate::prescription::Side>) -> &'static str {
    match side {
        Some(crate::prescription::Side::Left) => "左侧",
        Some(crate::prescription::Side::Right) => "右侧",
        None => "双侧/整体",
    }
}

fn session_status_label(status: SessionStatus) -> &'static str {
    match status {
        SessionStatus::Open => "进行中",
        SessionStatus::Paused => "已暂停",
        SessionStatus::Completed => "已完成",
        SessionStatus::Partial => "部分完成",
        SessionStatus::Aborted => "已中止",
    }
}

fn outcome_label(outcome: crate::session::ExerciseResult) -> &'static str {
    match outcome {
        crate::session::ExerciseResult::Exceeded => "超额完成",
        crate::session::ExerciseResult::Completed => "按计划完成",
        crate::session::ExerciseResult::Partial => "部分完成",
        crate::session::ExerciseResult::NotCompleted => "未完成",
    }
}

fn abort_label(reason: AbortReason) -> &'static str {
    match reason {
        AbortReason::Discomfort => "身体不适",
        AbortReason::PainOrInjury => "疼痛或受伤",
        AbortReason::UrgentInterruption => "临时急事",
        AbortReason::InsufficientTime => "时间不足",
        AbortReason::Other => "其他",
    }
}

fn feedback_label(value: Option<crate::session::FeedbackValue>) -> &'static str {
    match value {
        Some(crate::session::FeedbackValue::SignificantSoreness) => "明显酸痛",
        Some(crate::session::FeedbackValue::SomeSoreness) => "轻微酸痛",
        Some(crate::session::FeedbackValue::NoObviousSensation) => "无明显感觉",
        Some(crate::session::FeedbackValue::DiscomfortOrInjury) => "不适或受伤",
        None => "明确提交未知",
    }
}

fn review_conclusion_label(value: &str) -> &'static str {
    match value {
        "approved" => "通过",
        "insufficient_information" => "信息不足",
        "rejected" => "未通过",
        "revoked" => "已撤回",
        _ => "未知",
    }
}

fn event_kind_label(kind: crate::session::SessionEventKind) -> &'static str {
    match kind {
        crate::session::SessionEventKind::Started => "开始训练",
        crate::session::SessionEventKind::Navigated => "切换位置",
        crate::session::SessionEventKind::ResultRecorded => "记录结果",
        crate::session::SessionEventKind::RoundCompleted => "整轮确认",
        crate::session::SessionEventKind::ResultRetracted => "撤回结果",
        crate::session::SessionEventKind::Paused => "暂停",
        crate::session::SessionEventKind::Resumed => "恢复",
        crate::session::SessionEventKind::Finished => "结束训练",
        crate::session::SessionEventKind::Aborted => "中止训练",
        crate::session::SessionEventKind::NoteCorrected => "修正备注",
    }
}

pub fn markdown_cell(value: &str) -> String {
    value.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn human_bytes(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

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

pub fn push_asset_table(out: &mut String, images: &[EvidenceAsset]) {
    out.push_str("| 相对路径 | SHA-256 | 大小 | 状态 | 说明 |\n| --- | --- | --- | --- | --- |\n");
    for asset in images {
        out.push_str(&format!(
            "| `{}` | `{}` | {} | {} | {} |\n",
            asset.path,
            asset.sha256,
            human_bytes(asset.bytes),
            asset.status,
            markdown_cell(&asset.captions.join("；"))
        ));
    }
    out.push('\n');
}

pub fn render_evidence_markdown(document: &EvidenceDocument) -> String {
    let mut out = String::from("# 训练证据交接\n\n");
    out.push_str(&format!(
        "- 合同：`{}` v{}\n- 导出时间：{}\n- 应用版本：`{}`\n- 数据根标识：`{}`\n- 导出范围：{} 场已结束训练\n- 包含内容：{}\n",
        document.schema,
        document.schema_version,
        document.exported_at,
        document.app_version,
        document.root_id,
        document.scope.session_count,
        document.scope.includes.join("、")
    ));
    out.push_str(
        "\n> 本文与 `evidence.json` 来自同一份冻结数据：区分指导、处方、实际结果、用户原话、审核与管理事件、撤回和外部理由。缺失图片与缺失版本如实标记，不用其他图片或默认值替代。\n\n",
    );
    if !document.warnings.is_empty() {
        out.push_str("## 警告\n\n");
        for warning in &document.warnings {
            out.push_str(&format!("- {warning}\n"));
        }
        out.push('\n');
    }

    out.push_str("## 文件清单\n\n");
    out.push_str("| 相对路径 | SHA-256 | 大小 |\n| --- | --- | --- |\n");
    for file in &document.files {
        out.push_str(&format!(
            "| `{}` | `{}` | {} |\n",
            file.path,
            file.sha256,
            human_bytes(file.bytes)
        ));
    }
    out.push('\n');

    out.push_str("## 可用与缺失图片\n\n");
    push_asset_table(&mut out, &document.assets);

    if !document.review_attachments.is_empty() {
        out.push_str("## 外部审核附件\n\n");
        out.push_str(
            "| 相对路径 | 原文件名 | SHA-256 | 大小 | 审核 ID |\n| --- | --- | --- | --- | --- |\n",
        );
        for attachment in &document.review_attachments {
            out.push_str(&format!(
                "| `{}` | {} | `{}` | {} | {} |\n",
                attachment.path,
                markdown_cell(&attachment.file_name),
                attachment.sha256,
                human_bytes(attachment.bytes),
                attachment.review_ids.join("、")
            ));
        }
        out.push('\n');
    }

    if !document.management_events.is_empty() {
        out.push_str("## 动作库管理与移除/恢复理由\n\n");
        out.push_str("| 时间 | 来源 | 动作 | 摘要 | 详情 |\n| --- | --- | --- | --- | --- |\n");
        for event in &document.management_events {
            out.push_str(&format!(
                "| {} | {} | {} | {} | `{}` |\n",
                event.occurred_at,
                event.source,
                markdown_cell(&event.action),
                markdown_cell(&event.summary),
                markdown_cell(&event.details.to_string())
            ));
        }
        out.push('\n');
    }

    for (index, session) in document.sessions.iter().enumerate() {
        out.push_str(&format!(
            "## {}. {} · {}\n\n",
            index + 1,
            session.training_date,
            session.plan_name
        ));
        out.push_str(&format!(
            "- 会话 ID：`{}`\n- 计划版本：{}\n- 状态：{}\n- 开始：{}\n- 结束：{}\n- 暂停于：{}\n",
            session.session_id,
            session
                .source_version
                .as_deref()
                .map(|v| format!("`{v}`"))
                .unwrap_or_else(|| "未记录（缺失）".to_owned()),
            session_status_label(session.status),
            session.started_at,
            session.ended_at.as_deref().unwrap_or("未记录"),
            session.paused_at.as_deref().unwrap_or("无"),
        ));
        if let Some(reason) = session.abort_reason {
            out.push_str(&format!(
                "- 中止原因：{}\n- 中止说明：{}\n",
                abort_label(reason),
                session.abort_note.as_deref().unwrap_or("（无）")
            ));
        }
        if !session.unreviewed_exercises.is_empty() {
            out.push_str(&format!(
                "- 开练时未通过外部审核的动作：{}\n",
                session.unreviewed_exercises.join("、")
            ));
        }

        out.push_str("\n### 冻结处方（计划目标，非实际结果）\n\n");
        if !session.prescription.purpose.is_empty() {
            out.push_str(&format!("- 训练目标：{}\n", session.prescription.purpose));
        }
        if !session.prescription.rationale.is_empty() {
            out.push_str(&format!("- 编排理由：{}\n", session.prescription.rationale));
        }
        for item in &session.prescription.items {
            match item {
                crate::prescription::PlanItem::Action(action) => {
                    out.push_str(&format!(
                        "- {}. {} · {} · {} 组\n",
                        action.order,
                        action.exercise.name,
                        phase_label(Some(action.phase)),
                        action.sets.len()
                    ));
                }
                crate::prescription::PlanItem::Group(group) => {
                    out.push_str(&format!(
                        "- {}. 动作组「{}」· {} 轮 · {} 名成员\n",
                        group.order,
                        group.name,
                        group.round_count,
                        group.members.len()
                    ));
                    if !group.transition.is_empty() {
                        out.push_str(&format!("  - 过渡：{}\n", group.transition));
                    }
                }
            }
        }

        out.push_str("\n### 执行位置与实际结果\n\n");
        for occurrence in &session.occurrences {
            let pin = &occurrence.frozen.exercise;
            out.push_str(&format!(
                "#### 位置 {} · {}\n\n",
                occurrence.position + 1,
                pin.name,
            ));
            out.push_str(&format!(
                "- 发生 ID：`{}`\n- 内容版本：`{}` v{}（SHA-256 `{}`）\n- 阶段：{} · 侧别：{} · 轮次：{}\n- 图片：{}\n",
                occurrence.id,
                pin.exercise_ref.key,
                pin.content.version,
                pin.content.sha256,
                phase_label(Some(occurrence.frozen.phase)),
                side_label(occurrence.frozen.side),
                occurrence
                    .frozen
                    .round
                    .map(|r| r.to_string())
                    .unwrap_or_else(|| "独立动作".to_owned()),
                if occurrence.image_paths.is_empty() {
                    "无可用图片".to_owned()
                } else {
                    occurrence
                        .image_paths
                        .iter()
                        .map(|p| format!("`{p}`"))
                        .collect::<Vec<_>>()
                        .join("、")
                }
            ));
            if !occurrence.frozen.sets.is_empty() {
                let planned = occurrence
                    .frozen
                    .sets
                    .iter()
                    .map(|set| {
                        format!(
                            "第 {} 组 {} {}{}",
                            set.order,
                            set.value
                                .map(format_number)
                                .unwrap_or_else(|| "自由".to_owned()),
                            unit_label(Some(occurrence.frozen.unit)),
                            if set.note.is_empty() {
                                String::new()
                            } else {
                                format!("（{}）", set.note)
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("；");
                out.push_str(&format!("- 处方剂量：{planned}\n"));
            }
            out.push_str(&format!(
                "- 组后休息：{} 秒\n",
                format_number(occurrence.frozen.rest_after_seconds)
            ));
            if !occurrence.frozen.note.is_empty() {
                out.push_str(&format!("- 处方备注：{}\n", occurrence.frozen.note));
            }
            if let Some(transition) = &occurrence.frozen.transition {
                out.push_str(&format!("- 过渡说明：{transition}\n"));
            }
            if let Some(result) = &occurrence.result {
                out.push_str(&format!(
                    "- 实际结果：**{}** · 记录于 {}\n",
                    outcome_label(result.outcome),
                    result.recorded_at
                ));
                if result.actual_sets.is_empty() {
                    out.push_str("  - 无实做剂量（未完成或未填写）\n");
                }
                for actual in &result.actual_sets {
                    out.push_str(&format!(
                        "  - 第 {} 组：{} {} · 侧别 {} · 口径 {} · 来源 {}\n",
                        actual.order,
                        actual
                            .value
                            .map(format_number)
                            .unwrap_or_else(|| "未知".to_owned()),
                        unit_label(Some(actual.unit)),
                        side_label(actual.side),
                        match actual.recording_scope {
                            Some(crate::session::RecordingScope::Total) => "总次数",
                            Some(crate::session::RecordingScope::Sides) => "分左右",
                            None => "未区分",
                        },
                        match actual.provenance {
                            crate::session::DoseProvenance::PrescriptionConfirmed => "处方确认",
                            crate::session::DoseProvenance::UserEntered => "用户实填",
                        }
                    ));
                    if !actual.note.is_empty() {
                        out.push_str(&format!("    - 本组原话：{}\n", actual.note));
                    }
                }
                if !result.note.is_empty() {
                    out.push_str(&format!("- 本次动作备注（当前）：{}\n", result.note));
                }
                if let Some(batch) = &result.batch_id {
                    out.push_str(&format!("- 整轮确认批次：`{batch}`\n"));
                }
            } else {
                out.push_str("- 实际结果：未记录\n");
            }
            let guidance = &pin.guidance;
            if !guidance.steps.is_empty() {
                out.push_str("- 动作步骤：\n");
                for step in &guidance.steps {
                    out.push_str(&format!("  {}. {}\n", step.order, step.text));
                }
            }
            if !guidance.breathing.is_empty() {
                out.push_str(&format!("- 呼吸：{}\n", guidance.breathing));
            }
            if !pin.counting.is_empty() {
                out.push_str(&format!("- 计数：{}\n", pin.counting));
            }
            if !guidance.stop_criteria.is_empty() {
                out.push_str(&format!(
                    "- 停止条件：{}\n",
                    guidance.stop_criteria.join("；")
                ));
            }
            if !guidance.cautions.is_empty() {
                out.push_str(&format!("- 注意事项：{}\n", guidance.cautions));
            }
            out.push('\n');
        }

        if !session.batches.is_empty() {
            out.push_str("### 整轮确认批次\n\n");
            for batch in &session.batches {
                out.push_str(&format!(
                    "- `{}` · {} · {} 个位置\n",
                    batch.id,
                    batch.created_at,
                    batch.occurrence_ids.len()
                ));
            }
            out.push('\n');
        }

        if !session.retractions.is_empty() {
            out.push_str("### 撤回记录（归档原结果后清空）\n\n");
            for retraction in &session.retractions {
                out.push_str(&format!(
                    "- 事件 `{}` · {} · 位置：{}\n",
                    retraction.event_id,
                    retraction.occurred_at,
                    retraction.occurrence_ids.join("、")
                ));
                for archived in &retraction.archived_results {
                    if let Some(result) = &archived.result {
                        out.push_str(&format!(
                            "  - 位置 `{}` 撤回前：{} · 备注「{}」\n",
                            archived.occurrence_id,
                            outcome_label(result.outcome),
                            result.note
                        ));
                    }
                }
            }
            out.push('\n');
        }

        if !session.note_corrections.is_empty() {
            out.push_str("### 备注修正审计（保留原文）\n\n");
            for correction in &session.note_corrections {
                out.push_str(&format!(
                    "- {} · 目标 `{}`{}\n  - 原文：{}\n  - 修正：{}\n",
                    correction.occurred_at,
                    correction.target,
                    correction
                        .occurrence_id
                        .as_deref()
                        .map(|id| format!(" · 位置 `{id}`"))
                        .unwrap_or_default(),
                    correction.old_note,
                    correction.new_note
                ));
            }
            out.push('\n');
        }

        out.push_str("### 次日反馈\n\n");
        if let Some(feedback) = &session.feedback {
            out.push_str(&format!("- 提交时间：{}\n", feedback.submitted_at));
            for area in &feedback.areas {
                out.push_str(&format!(
                    "- {}：{}\n",
                    area.area,
                    feedback_label(area.value)
                ));
            }
            if let Some(note) = &feedback.overall_note {
                out.push_str(&format!("- 整场备注：{note}\n"));
            }
        } else {
            out.push_str("- 尚未提交次日反馈。\n");
        }
        out.push('\n');

        if !session.reviews.is_empty() {
            out.push_str("### 外部审核与撤回记录\n\n");
            for review in &session.reviews {
                let record = &review.record;
                out.push_str(&format!(
                    "- `{}` · 动作版本 `{}` · 结论 {} · 状态 `{}`\n  - 审核来源：{} · 发生时间：{} · 确认时间：{}\n",
                    record.id,
                    record.exercise_ref,
                    review_conclusion_label(&record.conclusion),
                    review_conclusion_label(match record.status {
                        crate::storage::library::ReviewStatus::Approved => "approved",
                        crate::storage::library::ReviewStatus::InsufficientInformation => {
                            "insufficient_information"
                        }
                        crate::storage::library::ReviewStatus::Rejected => "rejected",
                        crate::storage::library::ReviewStatus::Revoked => "revoked",
                    }),
                    record.reviewer,
                    record.occurred_at.as_deref().unwrap_or("未注明"),
                    record.confirmed_at
                ));
                if let Some(path) = &review.attachment_path {
                    out.push_str(&format!("  - 附件：`{path}`\n"));
                }
                if let Some(revoked_at) = &record.revoked_at {
                    out.push_str(&format!(
                        "  - 撤回于 {revoked_at}：{}\n",
                        record.revoke_reason.as_deref().unwrap_or("未填写理由")
                    ));
                }
                out.push_str(&format!("  - 审核原文：{}\n", record.response_text));
                for event in &review.events {
                    out.push_str(&format!(
                        "  - 审核事件 `{}`（{}）：{}\n",
                        event.kind, event.occurred_at, event.note
                    ));
                }
            }
            out.push('\n');
        }

        out.push_str("### 会话事件日志\n\n");
        out.push_str("| 时间 | 事件 | 事实 |\n| --- | --- | --- |\n");
        for event in &session.events {
            out.push_str(&format!(
                "| {} | {} | `{}` |\n",
                event.occurred_at,
                event_kind_label(event.kind),
                markdown_cell(&event.facts.to_string())
            ));
        }
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// Stored (uncompressed) ZIP writer: deterministic, path-checked, bounded
// ---------------------------------------------------------------------------

pub struct ZipEntry {
    pub path: String,
    pub bytes: Vec<u8>,
}

fn valid_zip_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Stored ZIP: two names, local and central headers per entry, plus end record.
pub fn zip_size(entries: &[ZipEntry]) -> Result<usize, &'static str> {
    if entries.len() > MAX_ZIP_ENTRIES {
        return Err("导出文件数量超过上限。");
    }
    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        if !valid_zip_path(&entry.path) || !seen.insert(entry.path.as_str()) {
            return Err("导出包内文件路径无效或重复。");
        }
        if entry.path.len() > u16::MAX as usize {
            return Err("导出包内文件路径过长。");
        }
    }
    entries.iter().try_fold(22usize, |total, entry| {
        total
            .checked_add(76 + 2 * entry.path.len())
            .and_then(|n| n.checked_add(entry.bytes.len()))
            .filter(|size| *size <= MAX_BUNDLE_BYTES)
            .ok_or("导出包超过 128 MiB 上限，请减少训练场次或图片数量。")
    })
}

pub fn write_zip(
    writer: &mut impl std::io::Write,
    entries: &[ZipEntry],
    modified: chrono::DateTime<chrono::Utc>,
) -> std::io::Result<()> {
    zip_size(entries).map_err(std::io::Error::other)?;
    let year = chrono::Datelike::year(&modified).max(1980) as u32;
    let month = chrono::Datelike::month(&modified);
    let day_of_month = chrono::Datelike::day(&modified);
    let dos_date = (((year.clamp(1980, 2107) - 1980) << 9) | (month << 5) | day_of_month) as u16;
    let dos_time = ((chrono::Timelike::hour(&modified) << 11)
        | (chrono::Timelike::minute(&modified) << 5)
        | (chrono::Timelike::second(&modified) / 2)) as u16;

    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut offset = 0u32;
    for entry in entries {
        out.clear();
        let size = entry.bytes.len() as u32;
        let crc = crc32(&entry.bytes);
        let name = entry.path.as_bytes();

        push_u32(&mut out, 0x0403_4b50);
        push_u16(&mut out, 20);
        push_u16(&mut out, 0x0800);
        push_u16(&mut out, 0);
        push_u16(&mut out, dos_time);
        push_u16(&mut out, dos_date);
        push_u32(&mut out, crc);
        push_u32(&mut out, size);
        push_u32(&mut out, size);
        push_u16(&mut out, name.len() as u16);
        push_u16(&mut out, 0);
        out.extend_from_slice(name);
        writer.write_all(&out)?;
        writer.write_all(&entry.bytes)?;

        push_u32(&mut central, 0x0201_4b50);
        push_u16(&mut central, 20);
        push_u16(&mut central, 20);
        push_u16(&mut central, 0x0800);
        push_u16(&mut central, 0);
        push_u16(&mut central, dos_time);
        push_u16(&mut central, dos_date);
        push_u32(&mut central, crc);
        push_u32(&mut central, size);
        push_u32(&mut central, size);
        push_u16(&mut central, name.len() as u16);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, 0);
        push_u32(&mut central, offset);
        central.extend_from_slice(name);
        offset += out.len() as u32 + size;
    }
    let central_offset = offset;
    let central_size = central.len() as u32;
    writer.write_all(&central)?;
    out.clear();
    push_u32(&mut out, 0x0605_4b50);
    push_u16(&mut out, 0);
    push_u16(&mut out, 0);
    push_u16(&mut out, entries.len() as u16);
    push_u16(&mut out, entries.len() as u16);
    push_u32(&mut out, central_size);
    push_u32(&mut out, central_offset);
    push_u16(&mut out, 0);
    writer.write_all(&out)
}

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
