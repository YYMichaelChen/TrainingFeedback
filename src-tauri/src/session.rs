use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::prescription::{Mode, Occurrence, Phase, Prescription, Side, Unit};

pub const DAY_BOUNDARY: NaiveTime = NaiveTime::from_hms_opt(2, 0, 0).expect("02:00 is valid");

pub trait Clock {
    fn now(&self) -> DateTime<Local>;

    fn today(&self) -> NaiveDate {
        self.now().date_naive()
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Local> {
        Local::now()
    }
}

/// At or after 02:00 local time, an unfinished session started before today is
/// labeled as previous-day training without ever rewriting its stored date.
pub fn has_previous_day_label(
    training_date: NaiveDate,
    status: SessionStatus,
    now: NaiveDateTime,
) -> bool {
    status.is_unfinished() && now.time() >= DAY_BOUNDARY && training_date < now.date()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Open,
    Paused,
    Completed,
    Partial,
    Aborted,
}

impl SessionStatus {
    pub fn is_unfinished(self) -> bool {
        matches!(self, Self::Open | Self::Paused)
    }

    pub fn is_terminal(self) -> bool {
        !self.is_unfinished()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Partial => "partial",
            Self::Aborted => "aborted",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "open" => Ok(Self::Open),
            "paused" => Ok(Self::Paused),
            "completed" => Ok(Self::Completed),
            "partial" => Ok(Self::Partial),
            "aborted" => Ok(Self::Aborted),
            _ => Err("训练会话状态无法识别，请重新打开应用。"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseResult {
    Exceeded,
    Completed,
    Partial,
    NotCompleted,
}

impl ExerciseResult {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exceeded => "exceeded",
            Self::Completed => "completed",
            Self::Partial => "partial",
            Self::NotCompleted => "not_completed",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "exceeded" => Ok(Self::Exceeded),
            "completed" => Ok(Self::Completed),
            "partial" => Ok(Self::Partial),
            "not_completed" => Ok(Self::NotCompleted),
            _ => Err("训练结果状态无法识别，请重新打开应用。"),
        }
    }

    fn was_performed(self) -> bool {
        matches!(self, Self::Completed | Self::Exceeded | Self::Partial)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbortReason {
    Discomfort,
    PainOrInjury,
    UrgentInterruption,
    InsufficientTime,
    Other,
}

impl AbortReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discomfort => "discomfort",
            Self::PainOrInjury => "pain_or_injury",
            Self::UrgentInterruption => "urgent_interruption",
            Self::InsufficientTime => "insufficient_time",
            Self::Other => "other",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "discomfort" => Ok(Self::Discomfort),
            "pain_or_injury" => Ok(Self::PainOrInjury),
            "urgent_interruption" => Ok(Self::UrgentInterruption),
            "insufficient_time" => Ok(Self::InsufficientTime),
            "other" => Ok(Self::Other),
            _ => Err("中止原因无法识别，请重新打开应用。"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackValue {
    SignificantSoreness,
    SomeSoreness,
    NoObviousSensation,
    DiscomfortOrInjury,
}

impl FeedbackValue {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SignificantSoreness => "significant_soreness",
            Self::SomeSoreness => "some_soreness",
            Self::NoObviousSensation => "no_obvious_sensation",
            Self::DiscomfortOrInjury => "discomfort_or_injury",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "significant_soreness" => Ok(Self::SignificantSoreness),
            "some_soreness" => Ok(Self::SomeSoreness),
            "no_obvious_sensation" => Ok(Self::NoObviousSensation),
            "discomfort_or_injury" => Ok(Self::DiscomfortOrInjury),
            _ => Err("反馈取值无法识别，请重新打开应用。"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordingScope {
    Total,
    Sides,
}

impl RecordingScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Total => "total",
            Self::Sides => "sides",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "total" => Ok(Self::Total),
            "sides" => Ok(Self::Sides),
            _ => Err("交替记录口径无法识别，请重新打开应用。"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoseProvenance {
    PrescriptionConfirmed,
    UserEntered,
}

impl DoseProvenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PrescriptionConfirmed => "prescription_confirmed",
            Self::UserEntered => "user_entered",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "prescription_confirmed" => Ok(Self::PrescriptionConfirmed),
            "user_entered" => Ok(Self::UserEntered),
            _ => Err("剂量来源无法识别，请重新打开应用。"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEventKind {
    Started,
    Navigated,
    ResultRecorded,
    RoundCompleted,
    ResultRetracted,
    Paused,
    Resumed,
    Finished,
    Aborted,
    NoteCorrected,
}

impl SessionEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Navigated => "navigated",
            Self::ResultRecorded => "result_recorded",
            Self::RoundCompleted => "round_completed",
            Self::ResultRetracted => "result_retracted",
            Self::Paused => "paused",
            Self::Resumed => "resumed",
            Self::Finished => "finished",
            Self::Aborted => "aborted",
            Self::NoteCorrected => "note_corrected",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "started" => Ok(Self::Started),
            "navigated" => Ok(Self::Navigated),
            "result_recorded" => Ok(Self::ResultRecorded),
            "round_completed" => Ok(Self::RoundCompleted),
            "result_retracted" => Ok(Self::ResultRetracted),
            "paused" => Ok(Self::Paused),
            "resumed" => Ok(Self::Resumed),
            "finished" => Ok(Self::Finished),
            "aborted" => Ok(Self::Aborted),
            "note_corrected" => Ok(Self::NoteCorrected),
            _ => Err("训练审计事件无法识别，请重新打开应用。"),
        }
    }
}

/// User-entered actual work for partial or exceeded outcomes. Alternating work
/// also supplies `planned_set_order` and `recording_scope`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActualDoseInput {
    pub value: Option<f64>,
    pub unit: Unit,
    pub side: Option<Side>,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_set_order: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_scope: Option<RecordingScope>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActualSet {
    pub order: u32,
    pub value: Option<f64>,
    pub unit: Unit,
    pub side: Option<Side>,
    pub note: String,
    pub provenance: DoseProvenance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_set_order: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_scope: Option<RecordingScope>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OccurrenceResult {
    pub outcome: ExerciseResult,
    pub actual_sets: Vec<ActualSet>,
    pub note: String,
    pub recorded_at: DateTime<Utc>,
    pub batch_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOccurrence {
    pub id: String,
    pub position: u32,
    pub frozen: Occurrence,
    pub result: Option<OccurrenceResult>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionBatch {
    pub id: String,
    pub preview_token: String,
    pub occurrence_ids: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEvent {
    pub id: String,
    pub kind: SessionEventKind,
    pub occurred_at: DateTime<Utc>,
    pub facts: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    pub execution_version: u32,
    pub plan_name: String,
    pub prescription: Prescription,
    pub unreviewed_exercises: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackAreaInput {
    pub area: String,
    pub value: Option<FeedbackValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackArea {
    pub area: String,
    pub value: Option<FeedbackValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextDayFeedback {
    pub overall_note: Option<String>,
    pub submitted_at: DateTime<Utc>,
    pub areas: Vec<FeedbackArea>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetractionTarget {
    Occurrence(String),
    Batch(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteTarget {
    Occurrence(String),
    OverallFeedback,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundPreview {
    pub session_id: String,
    pub version: u64,
    pub position: u32,
    pub occurrence_ids: Vec<String>,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub plan_revision_id: String,
    pub plan_name: String,
    pub snapshot: SessionSnapshot,
    pub training_date: NaiveDate,
    pub status: SessionStatus,
    pub position: u32,
    pub version: u64,
    pub started_at: DateTime<Utc>,
    pub paused_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub abort_reason: Option<AbortReason>,
    pub abort_note: Option<String>,
    pub occurrences: Vec<SessionOccurrence>,
    pub batches: Vec<SessionBatch>,
    pub events: Vec<SessionEvent>,
    pub feedback: Option<NextDayFeedback>,
}

impl Session {
    pub fn is_previous_day(&self, clock: &dyn Clock) -> bool {
        has_previous_day_label(self.training_date, self.status, clock.now().naive_local())
    }

    pub fn feedback_areas(&self) -> Vec<String> {
        let mut areas = Vec::new();
        for occurrence in &self.occurrences {
            if occurrence.frozen.phase != Phase::Main || occurrence.frozen.exercise.supporting {
                continue;
            }
            let performed = occurrence
                .result
                .as_ref()
                .is_some_and(|result| result.outcome.was_performed());
            if !performed {
                continue;
            }
            for area in &occurrence.frozen.exercise.body_areas {
                if !areas.contains(area) {
                    areas.push(area.clone());
                }
            }
        }
        areas
    }

    pub fn can_submit_feedback(&self, today: NaiveDate) -> bool {
        self.status.is_terminal()
            && self.training_date < today
            && self.feedback.is_none()
            && !self.feedback_areas().is_empty()
    }

    /// Applies an audited note correction overlay without mutating stored facts.
    pub fn apply_note_correction(&mut self, facts: &serde_json::Value) {
        let Some(new_note) = facts.get("newNote").and_then(|v| v.as_str()) else {
            return;
        };
        match facts.get("target").and_then(|v| v.as_str()) {
            Some("overall_feedback") => {
                if let Some(feedback) = &mut self.feedback {
                    feedback.overall_note = Some(new_note.to_owned());
                }
            }
            Some("occurrence") => {
                if let Some(id) = facts.get("occurrenceId").and_then(|v| v.as_str()) {
                    let result = self
                        .occurrences
                        .iter_mut()
                        .find(|row| row.id == id)
                        .and_then(|row| row.result.as_mut());
                    if let Some(result) = result {
                        result.note = new_note.to_owned();
                    }
                }
            }
            _ => {}
        }
    }
}

/// Pure domain mutations queued for transactional persistence by the store.
#[derive(Debug)]
pub enum SessionChange {
    Record {
        occurrence_id: String,
        result: OccurrenceResult,
    },
    Retract {
        occurrence_ids: Vec<String>,
    },
    AddBatch(SessionBatch),
    AppendEvent(SessionEvent),
    SaveFeedback(NextDayFeedback),
}

#[derive(Debug)]
pub struct SessionController {
    session: Session,
    changes: Vec<SessionChange>,
}

impl SessionController {
    /// Consumes the exact validated execution preview, never expanding again on resume.
    pub(crate) fn start(
        snapshot: SessionSnapshot,
        expanded: Vec<Occurrence>,
        plan_revision_id: &str,
        clock: &dyn Clock,
    ) -> Self {
        let occurrences = expanded
            .into_iter()
            .enumerate()
            .map(|(position, frozen)| SessionOccurrence {
                id: Uuid::new_v4().to_string(),
                position: position as u32,
                frozen,
                result: None,
            })
            .collect::<Vec<_>>();
        let local = clock.now();
        let now = local.with_timezone(&Utc);
        let mut controller = Self {
            session: Session {
                id: Uuid::new_v4().to_string(),
                plan_revision_id: plan_revision_id.to_owned(),
                plan_name: snapshot.plan_name.clone(),
                snapshot,
                training_date: local.date_naive(),
                status: SessionStatus::Open,
                position: 0,
                version: 1,
                started_at: now,
                paused_at: None,
                ended_at: None,
                abort_reason: None,
                abort_note: None,
                occurrences,
                batches: Vec::new(),
                events: Vec::new(),
                feedback: None,
            },
            changes: Vec::new(),
        };
        controller.push_event(SessionEventKind::Started, now, json!({ "position": 0 }));
        controller
    }

    pub fn from_session(session: Session) -> Self {
        Self {
            session,
            changes: Vec::new(),
        }
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub(crate) fn into_parts(self) -> (Session, Vec<SessionChange>) {
        (self.session, self.changes)
    }

    pub fn current(&self) -> Option<&SessionOccurrence> {
        self.session.occurrences.get(self.session.position as usize)
    }

    pub fn next_occurrence(&self) -> Option<&SessionOccurrence> {
        self.session
            .occurrences
            .get(self.session.position as usize + 1)
    }

    pub fn unfinished(&self) -> impl Iterator<Item = &SessionOccurrence> {
        self.session
            .occurrences
            .iter()
            .filter(|row| row.result.is_none())
    }

    pub fn navigate(&mut self, position: u32, now: DateTime<Utc>) -> Result<(), &'static str> {
        self.require_open()?;
        if position as usize >= self.session.occurrences.len() {
            return Err("训练位置超出范围，请重新选择。");
        }
        if self.session.position != position {
            self.session.position = position;
            self.session.version += 1;
            self.push_event(
                SessionEventKind::Navigated,
                now,
                json!({ "position": position }),
            );
        }
        Ok(())
    }

    pub fn navigate_next_unfinished(&mut self, now: DateTime<Utc>) -> Result<(), &'static str> {
        self.require_open()?;
        let current = self.session.position;
        let target = self
            .session
            .occurrences
            .iter()
            .find(|row| row.result.is_none() && row.position > current)
            .or_else(|| {
                self.session
                    .occurrences
                    .iter()
                    .find(|row| row.result.is_none())
            })
            .map(|row| row.position)
            .ok_or("所有训练动作均已记录结果，可以结束训练。")?;
        self.navigate(target, now)
    }

    pub fn record(
        &mut self,
        occurrence_id: &str,
        outcome: ExerciseResult,
        actual: &[ActualDoseInput],
        note: &str,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        self.require_open()?;
        let position = self.session.position;
        let occurrence = self
            .session
            .occurrences
            .get_mut(position as usize)
            .filter(|row| row.id == occurrence_id)
            .ok_or("只能记录当前显示的训练动作。")?;
        if occurrence.result.is_some() {
            return Err("该训练动作已有结果；如需修改请先撤回。");
        }
        let actual_sets = build_actual_sets(&occurrence.frozen, outcome, actual)?;
        let result = OccurrenceResult {
            outcome,
            actual_sets,
            note: note.to_owned(),
            recorded_at: now,
            batch_id: None,
        };
        let occurrence_id = occurrence.id.clone();
        occurrence.result = Some(result.clone());
        self.session.version += 1;
        self.changes.push(SessionChange::Record {
            occurrence_id: occurrence_id.clone(),
            result,
        });
        self.push_event(
            SessionEventKind::ResultRecorded,
            now,
            json!({ "occurrenceId": occurrence_id, "outcome": outcome.as_str() }),
        );
        Ok(())
    }

    pub fn preview_round(&self) -> Result<RoundPreview, &'static str> {
        self.require_open()?;
        let current = self.current().ok_or("当前没有可执行的训练动作。")?;
        if current.frozen.group_id.is_none() {
            return Err("当前动作不是动作组成员，无法整轮确认。");
        }
        let occurrence_ids: Vec<_> = self
            .session
            .occurrences
            .iter()
            .filter(|row| row.result.is_none() && current.frozen.same_round_batch(&row.frozen))
            .map(|row| row.id.clone())
            .collect();
        if occurrence_ids.is_empty() {
            return Err("本轮没有尚未记录的动作。");
        }
        let token = round_token(&self.session, &occurrence_ids);
        Ok(RoundPreview {
            session_id: self.session.id.clone(),
            version: self.session.version,
            position: self.session.position,
            occurrence_ids,
            token,
        })
    }

    pub fn complete_round(
        &mut self,
        expected_token: &str,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        let preview = self.preview_round()?;
        if preview.token != expected_token {
            return Err("整轮确认预览已变化，请重新核对后再确认。");
        }
        let batch = SessionBatch {
            id: Uuid::new_v4().to_string(),
            preview_token: preview.token,
            occurrence_ids: preview.occurrence_ids,
            created_at: now,
        };
        let mut recorded = Vec::new();
        for occurrence in &mut self.session.occurrences {
            if batch.occurrence_ids.contains(&occurrence.id) {
                let actual_sets =
                    build_actual_sets(&occurrence.frozen, ExerciseResult::Completed, &[])?;
                let result = OccurrenceResult {
                    outcome: ExerciseResult::Completed,
                    actual_sets,
                    note: String::new(),
                    recorded_at: now,
                    batch_id: Some(batch.id.clone()),
                };
                occurrence.result = Some(result.clone());
                recorded.push((occurrence.id.clone(), result));
            }
        }
        self.session.batches.push(batch.clone());
        self.changes.push(SessionChange::AddBatch(batch.clone()));
        for (occurrence_id, result) in recorded {
            self.changes.push(SessionChange::Record {
                occurrence_id,
                result,
            });
        }
        self.session.version += 1;
        self.push_event(
            SessionEventKind::RoundCompleted,
            now,
            json!({ "batchId": &batch.id, "occurrenceIds": &batch.occurrence_ids }),
        );
        Ok(())
    }

    pub fn retract(
        &mut self,
        target: RetractionTarget,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        self.require_open()?;
        let ids = match target {
            RetractionTarget::Occurrence(id) => {
                let occurrence = self.find_occurrence(&id)?;
                let result = occurrence
                    .result
                    .as_ref()
                    .ok_or("该训练动作尚未记录结果，无需撤回。")?;
                if result.batch_id.is_some() {
                    return Err("该结果来自整轮确认，请按整批撤回。");
                }
                vec![id]
            }
            RetractionTarget::Batch(batch_id) => {
                if !self
                    .session
                    .batches
                    .iter()
                    .any(|batch| batch.id == batch_id)
                {
                    return Err("整批记录不存在或不属于当前会话。");
                }
                let ids = self
                    .session
                    .occurrences
                    .iter()
                    .filter(|row| {
                        row.result.as_ref().and_then(|r| r.batch_id.as_deref()) == Some(&batch_id)
                    })
                    .map(|row| row.id.clone())
                    .collect::<Vec<_>>();
                if ids.is_empty() {
                    return Err("该整批结果已撤回，不能重复撤回。");
                }
                ids
            }
        };
        let archived = ids
            .iter()
            .filter_map(|id| {
                self.session
                    .occurrences
                    .iter()
                    .find(|row| &row.id == id)
                    .and_then(|row| row.result.as_ref().map(|result| (id, result)))
            })
            .collect::<Vec<_>>();
        let facts = json!({ "occurrenceIds": &ids, "before": archived });
        for occurrence in &mut self.session.occurrences {
            if ids.contains(&occurrence.id) {
                occurrence.result = None;
            }
        }
        self.session.version += 1;
        self.changes.push(SessionChange::Retract {
            occurrence_ids: ids.clone(),
        });
        self.push_event(SessionEventKind::ResultRetracted, now, facts);
        Ok(())
    }

    pub fn pause(&mut self, now: DateTime<Utc>) -> Result<(), &'static str> {
        self.require_open()?;
        self.session.status = SessionStatus::Paused;
        self.session.paused_at = Some(now);
        self.session.version += 1;
        self.push_event(
            SessionEventKind::Paused,
            now,
            json!({ "position": self.session.position }),
        );
        Ok(())
    }

    pub fn resume(&mut self, now: DateTime<Utc>) -> Result<(), &'static str> {
        match self.session.status {
            SessionStatus::Open => Ok(()),
            SessionStatus::Paused => {
                self.session.status = SessionStatus::Open;
                self.session.paused_at = None;
                self.session.version += 1;
                self.push_event(
                    SessionEventKind::Resumed,
                    now,
                    json!({ "position": self.session.position }),
                );
                Ok(())
            }
            _ => Err("已结束的会话不能恢复训练。"),
        }
    }

    pub fn proposed_status(&self) -> Result<SessionStatus, &'static str> {
        if self.session.occurrences.is_empty()
            || self
                .session
                .occurrences
                .iter()
                .any(|row| row.result.is_none())
        {
            return Err("所有训练动作都有保存的结果后才能结束训练。");
        }
        let all_complete = self.session.occurrences.iter().all(|row| {
            matches!(
                row.result.as_ref().map(|r| r.outcome),
                Some(ExerciseResult::Completed | ExerciseResult::Exceeded)
            )
        });
        Ok(if all_complete {
            SessionStatus::Completed
        } else {
            SessionStatus::Partial
        })
    }

    pub fn finish(&mut self, now: DateTime<Utc>) -> Result<(), &'static str> {
        self.require_open()?;
        let status = self.proposed_status()?;
        self.session.status = status;
        self.session.ended_at = Some(now);
        self.session.version += 1;
        self.push_event(
            SessionEventKind::Finished,
            now,
            json!({ "status": status.as_str() }),
        );
        Ok(())
    }

    pub fn abort(
        &mut self,
        reason: AbortReason,
        note: &str,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        if self.session.status.is_terminal() {
            return Err("已结束的会话不能再次中止。");
        }
        self.session.status = SessionStatus::Aborted;
        self.session.ended_at = Some(now);
        self.session.abort_reason = Some(reason);
        self.session.abort_note = Some(note.to_owned());
        self.session.version += 1;
        self.push_event(
            SessionEventKind::Aborted,
            now,
            json!({
                "position": self.session.position,
                "reason": reason.as_str(),
                "note": note,
            }),
        );
        Ok(())
    }

    pub fn correct_note(
        &mut self,
        target: NoteTarget,
        expected_note: &str,
        new_note: &str,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        if !self.session.status.is_terminal() {
            return Err("只有已结束的会话才能修正备注。");
        }
        let facts = match target {
            NoteTarget::Occurrence(id) => {
                let occurrence = self.find_occurrence(&id)?;
                let result = occurrence
                    .result
                    .as_ref()
                    .ok_or("未记录结果的动作没有可修正的备注。")?;
                if result.note != expected_note {
                    return Err("备注已发生变化，请刷新后重试。");
                }
                json!({
                    "target": "occurrence",
                    "occurrenceId": id,
                    "oldNote": expected_note,
                    "newNote": new_note,
                })
            }
            NoteTarget::OverallFeedback => {
                let feedback = self
                    .session
                    .feedback
                    .as_ref()
                    .ok_or("该会话尚未提交次日反馈。")?;
                let old = feedback.overall_note.as_deref().unwrap_or("");
                if old != expected_note {
                    return Err("备注已发生变化，请刷新后重试。");
                }
                json!({
                    "target": "overall_feedback",
                    "oldNote": expected_note,
                    "newNote": new_note,
                })
            }
        };
        self.session.apply_note_correction(&facts);
        self.session.version += 1;
        self.push_event(SessionEventKind::NoteCorrected, now, facts);
        Ok(())
    }

    pub fn submit_feedback(
        &mut self,
        values: &[FeedbackAreaInput],
        overall_note: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        if !self.session.status.is_terminal() {
            return Err("训练结束后才能提交次日反馈。");
        }
        if self.session.feedback.is_some() {
            return Err("次日反馈已提交，不能重复提交。");
        }
        if self.session.training_date >= now.with_timezone(&Local).date_naive() {
            return Err("次日反馈请在训练结束后的次日填写。");
        }
        let expected = self.session.feedback_areas();
        if expected.is_empty() {
            return Err("本次训练没有需要填写次日反馈的主要部位。");
        }
        let provided = values
            .iter()
            .map(|row| row.area.as_str())
            .collect::<HashSet<_>>();
        if provided.len() != values.len()
            || provided.len() != expected.len()
            || expected
                .iter()
                .any(|area| !provided.contains(area.as_str()))
        {
            return Err("反馈部位必须与本次训练实际执行的主要部位一致。");
        }
        let feedback = NextDayFeedback {
            overall_note: overall_note.map(str::to_owned),
            submitted_at: now,
            areas: expected
                .into_iter()
                .map(|area| FeedbackArea {
                    value: values
                        .iter()
                        .find(|row| row.area == area)
                        .and_then(|row| row.value),
                    area,
                })
                .collect(),
        };
        self.session.feedback = Some(feedback.clone());
        self.session.version += 1;
        self.changes.push(SessionChange::SaveFeedback(feedback));
        Ok(())
    }

    fn require_open(&self) -> Result<(), &'static str> {
        if self.session.status == SessionStatus::Open {
            Ok(())
        } else if self.session.status == SessionStatus::Paused {
            Err("会话已暂停，请先恢复训练。")
        } else {
            Err("已结束的会话不能修改训练结果。")
        }
    }

    fn find_occurrence(&self, id: &str) -> Result<&SessionOccurrence, &'static str> {
        self.session
            .occurrences
            .iter()
            .find(|row| row.id == id)
            .ok_or("该训练动作不属于当前会话。")
    }

    fn push_event(
        &mut self,
        kind: SessionEventKind,
        occurred_at: DateTime<Utc>,
        facts: serde_json::Value,
    ) {
        let event = SessionEvent {
            id: Uuid::new_v4().to_string(),
            kind,
            occurred_at,
            facts,
        };
        self.session.events.push(event.clone());
        self.changes.push(SessionChange::AppendEvent(event));
    }
}

/// Builds validated actual sets without inventing work or defaults.
/// `completed` confirms the frozen prescription; `not_completed` records no dose;
/// `partial` and `exceeded` require explicit user-entered work.
pub fn build_actual_sets(
    occurrence: &Occurrence,
    outcome: ExerciseResult,
    actual: &[ActualDoseInput],
) -> Result<Vec<ActualSet>, &'static str> {
    match outcome {
        ExerciseResult::Completed => {
            if !actual.is_empty() {
                return Err("按计划完成只需确认处方，不能附带手工填写的实际剂量。");
            }
            let mut sets = Vec::new();
            match occurrence.mode {
                Mode::Alternating { per_side: true, .. } => {
                    for dose in &occurrence.sets {
                        for side in [Side::Left, Side::Right] {
                            sets.push(ActualSet {
                                order: sets.len() as u32 + 1,
                                value: dose.value,
                                unit: Unit::Reps,
                                side: Some(side),
                                note: dose.note.clone(),
                                provenance: DoseProvenance::PrescriptionConfirmed,
                                planned_set_order: Some(dose.order),
                                recording_scope: Some(RecordingScope::Sides),
                            });
                        }
                    }
                }
                Mode::Alternating {
                    per_side: false, ..
                } => {
                    for dose in &occurrence.sets {
                        sets.push(ActualSet {
                            order: sets.len() as u32 + 1,
                            value: dose.value,
                            unit: Unit::Reps,
                            side: None,
                            note: dose.note.clone(),
                            provenance: DoseProvenance::PrescriptionConfirmed,
                            planned_set_order: Some(dose.order),
                            recording_scope: Some(RecordingScope::Total),
                        });
                    }
                }
                Mode::Whole | Mode::SeparateSides => {
                    for dose in &occurrence.sets {
                        sets.push(ActualSet {
                            order: dose.order,
                            value: dose.value,
                            unit: occurrence.unit,
                            side: occurrence.side,
                            note: dose.note.clone(),
                            provenance: DoseProvenance::PrescriptionConfirmed,
                            planned_set_order: None,
                            recording_scope: None,
                        });
                    }
                }
            }
            Ok(sets)
        }
        ExerciseResult::NotCompleted => {
            if actual.is_empty() {
                Ok(Vec::new())
            } else {
                Err("未完成不能填写实际剂量，请留空或选择部分完成。")
            }
        }
        ExerciseResult::Exceeded | ExerciseResult::Partial => {
            if actual.is_empty() {
                return Err("部分完成或超额完成需要填写实际完成的剂量。");
            }
            if matches!(occurrence.mode, Mode::Alternating { .. }) {
                build_alternating_actual(occurrence, actual)
            } else {
                build_scoped_actual(occurrence, actual)
            }
        }
    }
}

fn build_scoped_actual(
    occurrence: &Occurrence,
    actual: &[ActualDoseInput],
) -> Result<Vec<ActualSet>, &'static str> {
    let mut sets = Vec::with_capacity(actual.len());
    for dose in actual {
        if dose.planned_set_order.is_some() || dose.recording_scope.is_some() {
            return Err("非交替动作不能填写交替计划组号或记录口径。");
        }
        if dose.unit != occurrence.unit {
            return Err("实际剂量的单位必须与该动作的处方单位一致。");
        }
        if dose.side != occurrence.side {
            return Err("实际侧别必须与当前动作一致，另一侧请在对应动作中记录。");
        }
        validate_value_and_note(dose.value, dose.unit, &dose.note)?;
        sets.push(ActualSet {
            order: sets.len() as u32 + 1,
            value: dose.value,
            unit: dose.unit,
            side: dose.side,
            note: dose.note.clone(),
            provenance: DoseProvenance::UserEntered,
            planned_set_order: None,
            recording_scope: None,
        });
    }
    Ok(sets)
}

fn build_alternating_actual(
    occurrence: &Occurrence,
    actual: &[ActualDoseInput],
) -> Result<Vec<ActualSet>, &'static str> {
    let planned_orders = occurrence
        .sets
        .iter()
        .map(|dose| dose.order)
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut scopes = HashMap::new();
    let mut sets = Vec::with_capacity(actual.len());
    for dose in actual {
        let order = dose
            .planned_set_order
            .ok_or("交替实际记录需要选择计划剂量组。")?;
        if !planned_orders.contains(&order) {
            return Err("所选计划剂量组不属于当前动作。");
        }
        let scope = dose
            .recording_scope
            .ok_or("请选择只记总次数或分别记左右。")?;
        let side_valid = match scope {
            RecordingScope::Total => dose.side.is_none(),
            RecordingScope::Sides => dose.side.is_some(),
        };
        if !side_valid {
            return Err("只记总次数时不填侧别；分别记左右时必须明确所记一侧。");
        }
        if !seen.insert((order, dose.side)) {
            return Err("同一计划组的同一侧不能重复记录。");
        }
        if let Some(previous) = scopes.insert(order, scope) {
            if previous != scope {
                return Err("同一计划组不能同时记录总次数和左右次数。");
            }
        }
        if dose.unit != Unit::Reps {
            return Err("交替动作的实际剂量只能记录次数。");
        }
        let value = dose.value.ok_or("交替实际次数不能为空。")?;
        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
            return Err("交替实际次数必须是非负整数。");
        }
        sets.push(ActualSet {
            order: sets.len() as u32 + 1,
            value: Some(value),
            unit: Unit::Reps,
            side: dose.side,
            note: dose.note.clone(),
            provenance: DoseProvenance::UserEntered,
            planned_set_order: Some(order),
            recording_scope: Some(scope),
        });
    }
    Ok(sets)
}

fn validate_value_and_note(value: Option<f64>, unit: Unit, note: &str) -> Result<(), &'static str> {
    match value {
        Some(value) if value.is_finite() && value >= 0.0 => Ok(()),
        Some(_) => Err("实际剂量必须是有限且非负的数值。"),
        None if unit == Unit::Free && !note.trim().is_empty() => Ok(()),
        None => Err("实际剂量不能为空；自由剂量需要填写说明。"),
    }
}

fn round_token(session: &Session, occurrence_ids: &[String]) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    session.id.hash(&mut hasher);
    session.version.hash(&mut hasher);
    session.position.hash(&mut hasher);
    occurrence_ids.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
