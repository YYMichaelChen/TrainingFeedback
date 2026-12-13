use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Store;
use crate::prescription::{Occurrence, Prescription, Side, Unit};
use crate::session::{
    AbortReason, ActualDoseInput, ActualSet, Clock, DoseProvenance, ExerciseResult, FeedbackArea,
    FeedbackAreaInput, FeedbackValue, NextDayFeedback, NoteTarget, OccurrenceResult,
    RecordingScope, RetractionTarget, RoundPreview, Session, SessionBatch, SessionChange,
    SessionController, SessionEvent, SessionEventKind, SessionOccurrence, SessionSnapshot,
    SessionStatus,
};

const PLAN_SUMMARY_SELECT: &str = "\
    SELECT id, plan_id, revision_number, status, name, edit_version, \
    COALESCE(json_array_length(occurrences_json), 0), created_at, activated_at \
    FROM training_plan_revision";

#[derive(Debug)]
pub enum StoreError {
    Domain(&'static str),
    StaleTarget,
    NotFound(&'static str),
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
}

impl StoreError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::StaleTarget => "STALE_TARGET",
            Self::Domain(_) | Self::NotFound(_) => "INVALID_INPUT",
            Self::Sqlite(_) | Self::Json(_) => "IO_FAILED",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Domain(message) | Self::NotFound(message) => message,
            Self::StaleTarget => "目标状态已发生变化，请刷新后重试。",
            Self::Sqlite(_) => "数据库读写失败，请检查数据目录后重试。",
            Self::Json(_) => "训练数据格式损坏，无法读取记录。",
        }
    }
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<&'static str> for StoreError {
    fn from(message: &'static str) -> Self {
        Self::Domain(message)
    }
}

pub type StoreResult<T> = Result<T, StoreError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanRevisionStatus {
    Draft,
    Active,
    Superseded,
}

impl PlanRevisionStatus {
    fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "draft" => Ok(Self::Draft),
            "active" => Ok(Self::Active),
            "superseded" => Ok(Self::Superseded),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRevisionSummary {
    pub id: String,
    pub plan_id: String,
    pub revision_number: u32,
    pub status: PlanRevisionStatus,
    pub name: String,
    pub edit_version: u64,
    pub occurrence_count: usize,
    pub created_at: DateTime<Utc>,
    pub activated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRevisionDetail {
    pub summary: PlanRevisionSummary,
    pub prescription: Prescription,
    pub occurrences: Vec<Occurrence>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartPreview {
    pub plan_revision_id: String,
    pub plan_name: String,
    pub training_date: NaiveDate,
    pub occurrences: Vec<Occurrence>,
    pub unreviewed_exercises: Vec<String>,
    pub token: String,
}

/// Lightweight history/home selector row; never loads occurrences or actual sets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: String,
    pub plan_name: String,
    pub training_date: NaiveDate,
    pub status: SessionStatus,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

impl Store {
    /// Switch-root guard: only an actively running session blocks switching;
    /// a paused session survives restart and can be resumed from any root state.
    pub fn has_open_session(&self) -> rusqlite::Result<bool> {
        self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_session WHERE status = 'open')",
            [],
            |row| row.get(0),
        )
    }

    pub fn has_unfinished_session(&self) -> rusqlite::Result<bool> {
        self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_session WHERE status IN ('open', 'paused'))",
            [],
            |row| row.get(0),
        )
    }

    pub fn create_plan_draft(
        &self,
        prescription: &Prescription,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanRevisionSummary> {
        let tx = self.begin_immediate()?;
        let plan_id = Uuid::new_v4().to_string();
        let revision_id = Uuid::new_v4().to_string();
        let timestamp = format_ts(now);
        tx.execute(
            "INSERT INTO training_plan (id, created_at, updated_at) VALUES (?1, ?2, ?2)",
            params![plan_id, timestamp],
        )?;
        tx.execute(
            "INSERT INTO training_plan_revision \
             (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at) \
             VALUES (?1, ?2, 1, 'draft', ?3, ?4, '[]', 1, ?5)",
            params![
                revision_id,
                plan_id,
                prescription.name,
                serde_json::to_string(prescription)?,
                timestamp,
            ],
        )?;
        let summary = load_plan_summary(&tx, &revision_id)?;
        tx.commit()?;
        Ok(summary)
    }

    pub fn save_plan_draft(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        prescription: &Prescription,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanRevisionSummary> {
        let tx = self.begin_immediate()?;
        let summary = load_plan_summary(&tx, revision_id)?;
        if summary.status != PlanRevisionStatus::Draft
            || summary.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let timestamp = format_ts(now);
        tx.execute(
            "UPDATE training_plan_revision \
             SET name = ?1, prescription_json = ?2, occurrences_json = '[]', edit_version = edit_version + 1 \
             WHERE id = ?3 AND status = 'draft' AND edit_version = ?4",
            params![
                prescription.name,
                serde_json::to_string(prescription)?,
                revision_id,
                expected_edit_version as i64,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, summary.plan_id],
        )?;
        let updated = load_plan_summary(&tx, revision_id)?;
        tx.commit()?;
        Ok(updated)
    }

    /// Compiles and validates the latest draft, supersedes the previously active
    /// revision of the same plan, and activates the target in one transaction.
    pub fn activate_plan_revision(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanRevisionSummary> {
        let tx = self.begin_immediate()?;
        let summary = load_plan_summary(&tx, revision_id)?;
        if summary.status != PlanRevisionStatus::Draft
            || summary.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let prescription: Prescription = serde_json::from_str(&tx.query_row(
            "SELECT prescription_json FROM training_plan_revision WHERE id = ?1",
            [revision_id],
            |row| row.get::<_, String>(0),
        )?)?;
        prescription.validate_for_activation()?;
        let occurrences = prescription.expand()?;
        if occurrences.is_empty() {
            return Err(StoreError::Domain("计划至少需要一个可执行动作才能启用。"));
        }
        let timestamp = format_ts(now);
        tx.execute(
            "UPDATE training_plan_revision SET status = 'superseded' \
             WHERE plan_id = ?1 AND status = 'active'",
            [&summary.plan_id],
        )?;
        tx.execute(
            "UPDATE training_plan_revision \
             SET status = 'active', prescription_json = ?1, occurrences_json = ?2, activated_at = ?3 \
             WHERE id = ?4 AND status = 'draft' AND edit_version = ?5",
            params![
                serde_json::to_string(&prescription)?,
                serde_json::to_string(&occurrences)?,
                timestamp,
                revision_id,
                expected_edit_version as i64,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, summary.plan_id],
        )?;
        let activated = load_plan_summary(&tx, revision_id)?;
        tx.commit()?;
        Ok(activated)
    }

    pub fn list_plan_revisions(&self, plan_id: &str) -> StoreResult<Vec<PlanRevisionSummary>> {
        let mut stmt = self.conn.prepare(&format!(
            "{PLAN_SUMMARY_SELECT} WHERE plan_id = ?1 ORDER BY revision_number DESC"
        ))?;
        let rows = stmt.query_map([plan_id], map_plan_summary_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    pub fn get_plan_revision(&self, revision_id: &str) -> StoreResult<Option<PlanRevisionDetail>> {
        self.conn
            .query_row(
                "SELECT id, plan_id, revision_number, status, name, edit_version, prescription_json, occurrences_json, created_at, activated_at \
                 FROM training_plan_revision WHERE id = ?1",
                [revision_id],
                |row| {
                    let status: String = row.get(3)?;
                    let occurrences_json: String = row.get(7)?;
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)? as u32,
                        PlanRevisionStatus::from_db(&status)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, i64>(5)? as u64,
                        row.get::<_, String>(6)?,
                        occurrences_json,
                        row.get::<_, String>(8)?,
                        row.get::<_, Option<String>>(9)?,
                    ))
                },
            )
            .optional()?
            .map(
                |(
                    id,
                    plan_id,
                    revision_number,
                    status,
                    name,
                    edit_version,
                    prescription_json,
                    occurrences_json,
                    created_at,
                    activated_at,
                )| {
                    let prescription = serde_json::from_str(&prescription_json)?;
                    let occurrences: Vec<Occurrence> = serde_json::from_str(&occurrences_json)?;
                    Ok(PlanRevisionDetail {
                        summary: PlanRevisionSummary {
                            id,
                            plan_id,
                            revision_number,
                            status,
                            name,
                            edit_version,
                            occurrence_count: occurrences.len(),
                            created_at: parse_ts(&created_at)?,
                            activated_at: activated_at.map(|v| parse_ts(&v)).transpose()?,
                        },
                        prescription,
                        occurrences,
                    })
                },
            )
            .transpose()
    }

    pub fn get_unfinished_session_summary(&self) -> StoreResult<Option<SessionSummary>> {
        self.conn
            .query_row(
                &format!("{SESSION_SUMMARY_SELECT} WHERE status IN ('open', 'paused') LIMIT 1"),
                [],
                map_session_summary_row,
            )
            .optional()
            .map_err(StoreError::from)
    }

    pub fn list_session_summaries(
        &self,
        limit: u32,
        offset: u32,
    ) -> StoreResult<Vec<SessionSummary>> {
        let limit = limit.clamp(1, 100);
        let mut stmt = self.conn.prepare(&format!(
            "{SESSION_SUMMARY_SELECT} ORDER BY training_date DESC, started_at DESC, id DESC LIMIT ?1 OFFSET ?2"
        ))?;
        let rows = stmt.query_map(params![limit, offset], map_session_summary_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    pub fn get_session(&self, session_id: &str) -> StoreResult<Option<Session>> {
        load_session(&self.conn, session_id)
    }

    pub fn preview_session_start(
        &self,
        plan_revision_id: &str,
        clock: &dyn Clock,
    ) -> StoreResult<SessionStartPreview> {
        build_start_preview(&self.conn, plan_revision_id, clock).map(|(preview, _)| preview)
    }

    /// Freezes the prescription, expanded occurrences, and review facts observed
    /// at start time into a single open session inside one immediate transaction.
    pub fn create_session(
        &self,
        plan_revision_id: &str,
        expected_token: &str,
        clock: &dyn Clock,
    ) -> StoreResult<Session> {
        let tx = self.begin_immediate()?;
        let (preview, prescription) = build_start_preview(&tx, plan_revision_id, clock)?;
        if preview.token != expected_token {
            return Err(StoreError::StaleTarget);
        }
        let unfinished: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_session WHERE status IN ('open', 'paused'))",
            [],
            |row| row.get(0),
        )?;
        if unfinished {
            return Err(StoreError::Domain(
                "已有未结束的训练会话，请先恢复或结束该会话。",
            ));
        }
        let snapshot = SessionSnapshot {
            execution_version: 1,
            plan_name: preview.plan_name,
            prescription,
            unreviewed_exercises: preview.unreviewed_exercises,
        };
        let (session, changes) =
            SessionController::start(snapshot, preview.occurrences, plan_revision_id, clock)
                .into_parts();
        if session.training_date != preview.training_date {
            return Err(StoreError::StaleTarget);
        }
        tx.execute(
            "INSERT INTO training_session \
             (id, plan_revision_id, plan_name, training_date, status, position, version, snapshot_json, started_at) \
             VALUES (?1, ?2, ?3, ?4, 'open', 0, ?5, ?6, ?7)",
            params![
                session.id,
                session.plan_revision_id,
                session.plan_name,
                session.training_date.to_string(),
                session.version as i64,
                serde_json::to_string(&session.snapshot)?,
                format_ts(session.started_at),
            ],
        )?;
        for occurrence in &session.occurrences {
            insert_occurrence(&tx, &session.id, occurrence)?;
        }
        for change in changes {
            apply_change(&tx, &session.id, change)?;
        }
        tx.commit()?;
        Ok(session)
    }

    pub fn navigate_session(
        &self,
        session_id: &str,
        expected_version: u64,
        position: u32,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.navigate(position, now)
        })
    }

    pub fn navigate_next_unfinished(
        &self,
        session_id: &str,
        expected_version: u64,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.navigate_next_unfinished(now)
        })
    }

    pub fn record_occurrence(
        &self,
        session_id: &str,
        expected_version: u64,
        occurrence_id: &str,
        outcome: ExerciseResult,
        actual: &[ActualDoseInput],
        note: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.record(occurrence_id, outcome, actual, note, now)
        })
    }

    pub fn preview_round(&self, session_id: &str) -> StoreResult<RoundPreview> {
        let controller =
            SessionController::from_session(load_session(&self.conn, session_id)?.ok_or(
                StoreError::NotFound("找不到指定的训练会话，请刷新历史列表。"),
            )?);
        Ok(controller.preview_round()?)
    }

    pub fn complete_round(
        &self,
        session_id: &str,
        expected_version: u64,
        preview_token: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.complete_round(preview_token, now)
        })
    }

    pub fn retract_result(
        &self,
        session_id: &str,
        expected_version: u64,
        target: RetractionTarget,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.retract(target, now)
        })
    }

    pub fn pause_session(
        &self,
        session_id: &str,
        expected_version: u64,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.pause(now)
        })
    }

    pub fn resume_session(
        &self,
        session_id: &str,
        expected_version: u64,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.resume(now)
        })
    }

    pub fn finish_session(
        &self,
        session_id: &str,
        expected_version: u64,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.finish(now)
        })
    }

    pub fn abort_session(
        &self,
        session_id: &str,
        expected_version: u64,
        reason: AbortReason,
        note: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.abort(reason, note, now)
        })
    }

    pub fn correct_session_note(
        &self,
        session_id: &str,
        expected_version: u64,
        target: NoteTarget,
        expected_note: &str,
        new_note: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.correct_note(target, expected_note, new_note, now)
        })
    }

    pub fn submit_feedback(
        &self,
        session_id: &str,
        expected_version: u64,
        values: &[FeedbackAreaInput],
        overall_note: Option<&str>,
        now: DateTime<Utc>,
    ) -> StoreResult<Session> {
        self.with_session_tx(session_id, expected_version, now, |controller, now| {
            controller.submit_feedback(values, overall_note, now)
        })
    }

    pub(super) fn begin_immediate(&self) -> StoreResult<Transaction<'_>> {
        Ok(Transaction::new_unchecked(
            &self.conn,
            TransactionBehavior::Immediate,
        )?)
    }

    /// Loads the frozen session, verifies the optimistic version, applies pure
    /// domain transitions, and persists only the queued delta before commit.
    fn with_session_tx<F>(
        &self,
        session_id: &str,
        expected_version: u64,
        now: DateTime<Utc>,
        mutate: F,
    ) -> StoreResult<Session>
    where
        F: FnOnce(&mut SessionController, DateTime<Utc>) -> Result<(), &'static str>,
    {
        let tx = self.begin_immediate()?;
        let session = load_session(&tx, session_id)?.ok_or(StoreError::NotFound(
            "找不到指定的训练会话，请刷新历史列表。",
        ))?;
        if session.version != expected_version {
            return Err(StoreError::StaleTarget);
        }
        let mut controller = SessionController::from_session(session);
        mutate(&mut controller, now)?;
        let (updated, changes) = controller.into_parts();
        if !changes.is_empty() {
            let affected = tx.execute(
                "UPDATE training_session \
                 SET status = ?1, position = ?2, version = ?3, paused_at = ?4, ended_at = ?5, abort_reason = ?6, abort_note = ?7 \
                 WHERE id = ?8 AND version = ?9",
                params![
                    updated.status.as_str(),
                    updated.position,
                    updated.version as i64,
                    updated.paused_at.map(format_ts),
                    updated.ended_at.map(format_ts),
                    updated.abort_reason.map(|r| r.as_str()),
                    updated.abort_note,
                    updated.id,
                    expected_version as i64,
                ],
            )?;
            if affected != 1 {
                return Err(StoreError::StaleTarget);
            }
            for change in changes {
                apply_change(&tx, &updated.id, change)?;
            }
        }
        tx.commit()?;
        Ok(updated)
    }
}

const SESSION_SUMMARY_SELECT: &str =
    "SELECT id, plan_name, training_date, status, started_at, ended_at FROM training_session";

fn load_plan_summary(conn: &Connection, revision_id: &str) -> StoreResult<PlanRevisionSummary> {
    conn.query_row(
        &format!("{PLAN_SUMMARY_SELECT} WHERE id = ?1"),
        [revision_id],
        map_plan_summary_row,
    )
    .map_err(|error| match error {
        rusqlite::Error::QueryReturnedNoRows => {
            StoreError::NotFound("找不到指定的计划版本，请刷新计划列表。")
        }
        other => StoreError::from(other),
    })
}

fn map_plan_summary_row(row: &Row<'_>) -> rusqlite::Result<PlanRevisionSummary> {
    let status: String = row.get(3)?;
    Ok(PlanRevisionSummary {
        id: row.get(0)?,
        plan_id: row.get(1)?,
        revision_number: row.get::<_, i64>(2)? as u32,
        status: PlanRevisionStatus::from_db(&status)?,
        name: row.get(4)?,
        edit_version: row.get::<_, i64>(5)? as u64,
        occurrence_count: row.get::<_, i64>(6)? as usize,
        created_at: parse_ts(&row.get::<_, String>(7)?)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        activated_at: row
            .get::<_, Option<String>>(8)?
            .map(|value| parse_ts(&value).map_err(|_| rusqlite::Error::InvalidQuery))
            .transpose()?,
    })
}

fn map_session_summary_row(row: &Row<'_>) -> rusqlite::Result<SessionSummary> {
    let status: String = row.get(3)?;
    let training_date: String = row.get(2)?;
    let started_at: String = row.get(4)?;
    Ok(SessionSummary {
        id: row.get(0)?,
        plan_name: row.get(1)?,
        training_date: parse_date(&training_date).map_err(|_| rusqlite::Error::InvalidQuery)?,
        status: SessionStatus::from_db(&status).map_err(|_| rusqlite::Error::InvalidQuery)?,
        started_at: parse_ts(&started_at).map_err(|_| rusqlite::Error::InvalidQuery)?,
        ended_at: row
            .get::<_, Option<String>>(5)?
            .map(|value| parse_ts(&value).map_err(|_| rusqlite::Error::InvalidQuery))
            .transpose()?,
    })
}

fn build_start_preview(
    conn: &Connection,
    plan_revision_id: &str,
    clock: &dyn Clock,
) -> StoreResult<(SessionStartPreview, Prescription)> {
    let (status, name, edit_version, prescription_json) = conn
        .query_row(
            "SELECT status, name, edit_version, prescription_json FROM training_plan_revision WHERE id = ?1",
            [plan_revision_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .optional()?
        .ok_or(StoreError::NotFound("找不到指定的计划版本，请刷新计划列表。"))?;
    if PlanRevisionStatus::from_db(&status)? != PlanRevisionStatus::Active {
        return Err(StoreError::Domain("只能使用已启用的计划版本开始训练。"));
    }
    let prescription: Prescription = serde_json::from_str(&prescription_json)?;
    prescription.validate_for_activation()?;
    let occurrences = prescription.expand()?;
    if occurrences.is_empty() {
        return Err(StoreError::Domain(
            "计划至少需要一个可执行动作才能开始训练。",
        ));
    }
    let mut unreviewed_exercises = Vec::new();
    for occurrence in &occurrences {
        if !occurrence.exercise.reviewed
            && !unreviewed_exercises.contains(&occurrence.exercise.name)
        {
            unreviewed_exercises.push(occurrence.exercise.name.clone());
        }
    }
    let training_date = clock.today();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    plan_revision_id.hash(&mut hasher);
    edit_version.hash(&mut hasher);
    prescription_json.hash(&mut hasher);
    training_date.hash(&mut hasher);
    let token = format!("{:016x}", hasher.finish());
    Ok((
        SessionStartPreview {
            plan_revision_id: plan_revision_id.to_owned(),
            plan_name: name,
            training_date,
            occurrences,
            unreviewed_exercises,
            token,
        },
        prescription,
    ))
}

fn insert_occurrence(
    tx: &Transaction<'_>,
    session_id: &str,
    occurrence: &SessionOccurrence,
) -> StoreResult<()> {
    tx.execute(
        "INSERT INTO training_occurrence \
         (id, session_id, position, action_id, group_id, round, side, batch_side, snapshot_json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            occurrence.id,
            session_id,
            occurrence.position,
            occurrence.frozen.action_id,
            occurrence.frozen.group_id,
            occurrence.frozen.round,
            side_str(occurrence.frozen.side),
            side_str(occurrence.frozen.batch_side),
            serde_json::to_string(&occurrence.frozen)?,
        ],
    )?;
    Ok(())
}

fn apply_change(tx: &Transaction<'_>, session_id: &str, change: SessionChange) -> StoreResult<()> {
    match change {
        SessionChange::Record {
            occurrence_id,
            result,
        } => {
            tx.execute(
                "INSERT INTO training_occurrence_result \
                 (occurrence_id, outcome, note, recorded_at, batch_id) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    occurrence_id,
                    result.outcome.as_str(),
                    result.note,
                    format_ts(result.recorded_at),
                    result.batch_id,
                ],
            )?;
            let mut stmt = tx.prepare(
                "INSERT INTO training_actual_set \
                 (occurrence_id, set_order, planned_set_order, recording_scope, value, unit, side, note, provenance) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for set in &result.actual_sets {
                stmt.execute(params![
                    occurrence_id,
                    set.order,
                    set.planned_set_order,
                    set.recording_scope.map(RecordingScope::as_str),
                    set.value,
                    unit_str(set.unit),
                    side_str(set.side),
                    set.note,
                    set.provenance.as_str(),
                ])?;
            }
        }
        SessionChange::Retract { occurrence_ids } => {
            let mut clear_sets =
                tx.prepare("DELETE FROM training_actual_set WHERE occurrence_id = ?1")?;
            let mut clear_result =
                tx.prepare("DELETE FROM training_occurrence_result WHERE occurrence_id = ?1")?;
            for id in occurrence_ids {
                clear_sets.execute([&id])?;
                clear_result.execute([&id])?;
            }
        }
        SessionChange::AddBatch(batch) => {
            tx.execute(
                "INSERT INTO training_batch (id, session_id, preview_token, occurrence_ids_json, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    batch.id,
                    session_id,
                    batch.preview_token,
                    serde_json::to_string(&batch.occurrence_ids)?,
                    format_ts(batch.created_at),
                ],
            )?;
        }
        SessionChange::AppendEvent(event) => {
            tx.execute(
                "INSERT INTO training_session_event (id, session_id, kind, occurred_at, facts_json) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    event.id,
                    session_id,
                    event.kind.as_str(),
                    format_ts(event.occurred_at),
                    serde_json::to_string(&event.facts)?,
                ],
            )?;
        }
        SessionChange::SaveFeedback(feedback) => {
            tx.execute(
                "INSERT INTO training_session_feedback (session_id, overall_note, submitted_at) \
                 VALUES (?1, ?2, ?3)",
                params![
                    session_id,
                    feedback.overall_note,
                    format_ts(feedback.submitted_at)
                ],
            )?;
            let mut stmt = tx.prepare(
                "INSERT INTO training_session_feedback_area (session_id, area_name, value) \
                 VALUES (?1, ?2, ?3)",
            )?;
            for area in &feedback.areas {
                stmt.execute(params![
                    session_id,
                    area.area,
                    area.value.map(|v| v.as_str()),
                ])?;
            }
        }
    }
    Ok(())
}

fn load_session(conn: &Connection, session_id: &str) -> StoreResult<Option<Session>> {
    let header = conn
        .query_row(
            "SELECT id, plan_revision_id, plan_name, training_date, status, position, version, started_at, paused_at, ended_at, abort_reason, abort_note, snapshot_json \
             FROM training_session WHERE id = ?1",
            [session_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, Option<String>>(10)?,
                    row.get::<_, Option<String>>(11)?,
                    row.get::<_, String>(12)?,
                ))
            },
        )
        .optional()?;
    let Some((
        id,
        plan_revision_id,
        plan_name,
        training_date,
        status,
        position,
        version,
        started_at,
        paused_at,
        ended_at,
        abort_reason,
        abort_note,
        snapshot_json,
    )) = header
    else {
        return Ok(None);
    };
    let snapshot: SessionSnapshot = serde_json::from_str(&snapshot_json)?;

    let mut actual_sets_by_occurrence: HashMap<String, Vec<ActualSet>> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT s.occurrence_id, s.set_order, s.planned_set_order, s.recording_scope, s.value, s.unit, s.side, s.note, s.provenance \
             FROM training_actual_set s \
             JOIN training_occurrence o ON o.id = s.occurrence_id \
             WHERE o.session_id = ?1 ORDER BY s.occurrence_id, s.set_order",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            let scope = row.get::<_, Option<String>>(3)?;
            let unit: String = row.get(5)?;
            let side = row.get::<_, Option<String>>(6)?;
            let provenance: String = row.get(8)?;
            Ok((
                row.get::<_, String>(0)?,
                ActualSet {
                    order: row.get::<_, u32>(1)?,
                    planned_set_order: row.get(2)?,
                    recording_scope: scope
                        .map(|s| RecordingScope::from_db(&s))
                        .transpose()
                        .map_err(|_| rusqlite::Error::InvalidQuery)?,
                    value: row.get(4)?,
                    unit: parse_unit(&unit).map_err(|_| rusqlite::Error::InvalidQuery)?,
                    side: parse_side(side).map_err(|_| rusqlite::Error::InvalidQuery)?,
                    note: row.get(7)?,
                    provenance: DoseProvenance::from_db(&provenance)
                        .map_err(|_| rusqlite::Error::InvalidQuery)?,
                },
            ))
        })?;
        for row in rows {
            let (occurrence_id, set) = row?;
            actual_sets_by_occurrence
                .entry(occurrence_id)
                .or_default()
                .push(set);
        }
    }

    let mut occurrences = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT o.id, o.position, o.snapshot_json, r.outcome, r.note, r.recorded_at, r.batch_id \
             FROM training_occurrence o \
             LEFT JOIN training_occurrence_result r ON r.occurrence_id = o.id \
             WHERE o.session_id = ?1 ORDER BY o.position",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            let outcome = row.get::<_, Option<String>>(3)?;
            let recorded_at = row.get::<_, Option<String>>(5)?;
            let note = row.get::<_, Option<String>>(4)?;
            let batch_id = row.get::<_, Option<String>>(6)?;
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, String>(2)?,
                outcome.zip(recorded_at).map(|(outcome, recorded_at)| {
                    (outcome, note.unwrap_or_default(), recorded_at, batch_id)
                }),
            ))
        })?;
        for row in rows {
            let (occurrence_id, position, snapshot_json, raw_result) = row?;
            let result = raw_result
                .map(|(outcome, note, recorded_at, batch_id)| {
                    let outcome = ExerciseResult::from_db(&outcome)?;
                    let recorded_at = parse_ts(&recorded_at)?;
                    Ok::<OccurrenceResult, &'static str>(OccurrenceResult {
                        outcome,
                        actual_sets: actual_sets_by_occurrence
                            .remove(&occurrence_id)
                            .unwrap_or_default(),
                        note,
                        recorded_at,
                        batch_id,
                    })
                })
                .transpose()?;
            occurrences.push(SessionOccurrence {
                id: occurrence_id,
                position,
                frozen: serde_json::from_str(&snapshot_json)?,
                result,
            });
        }
    }

    let mut batches = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, preview_token, occurrence_ids_json, created_at \
             FROM training_batch WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (batch_id, preview_token, ids_json, created_at) = row?;
            batches.push(SessionBatch {
                id: batch_id,
                preview_token,
                occurrence_ids: serde_json::from_str(&ids_json)?,
                created_at: parse_ts(&created_at)?,
            });
        }
    }

    let mut events = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, kind, occurred_at, facts_json FROM training_session_event \
             WHERE session_id = ?1 ORDER BY occurred_at, rowid",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (event_id, kind, occurred_at, facts_json) = row?;
            events.push(SessionEvent {
                id: event_id,
                kind: SessionEventKind::from_db(&kind)?,
                occurred_at: parse_ts(&occurred_at)?,
                facts: serde_json::from_str(&facts_json)?,
            });
        }
    }

    let feedback = load_feedback(conn, session_id)?;
    let mut session = Session {
        id,
        plan_revision_id,
        plan_name,
        snapshot,
        training_date: parse_date(&training_date)?,
        status: SessionStatus::from_db(&status)?,
        position,
        version: version as u64,
        started_at: parse_ts(&started_at)?,
        paused_at: paused_at.map(|v| parse_ts(&v)).transpose()?,
        ended_at: ended_at.map(|v| parse_ts(&v)).transpose()?,
        abort_reason: abort_reason.map(|v| AbortReason::from_db(&v)).transpose()?,
        abort_note,
        occurrences,
        batches,
        events,
        feedback,
    };
    let events = std::mem::take(&mut session.events);
    for event in &events {
        if event.kind == SessionEventKind::NoteCorrected {
            session.apply_note_correction(&event.facts);
        }
    }
    session.events = events;
    Ok(Some(session))
}

fn load_feedback(conn: &Connection, session_id: &str) -> StoreResult<Option<NextDayFeedback>> {
    let header = conn
        .query_row(
            "SELECT overall_note, submitted_at FROM training_session_feedback WHERE session_id = ?1",
            [session_id],
            |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((overall_note, submitted_at)) = header else {
        return Ok(None);
    };
    let mut stmt = conn.prepare(
        "SELECT area_name, value FROM training_session_feedback_area \
         WHERE session_id = ?1 ORDER BY rowid",
    )?;
    let rows = stmt.query_map([session_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;
    let mut areas = Vec::new();
    for row in rows {
        let (area, value) = row?;
        areas.push(FeedbackArea {
            area,
            value: value.map(|v| FeedbackValue::from_db(&v)).transpose()?,
        });
    }
    Ok(Some(NextDayFeedback {
        overall_note,
        submitted_at: parse_ts(&submitted_at)?,
        areas,
    }))
}

fn format_ts(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn parse_ts(value: &str) -> Result<DateTime<Utc>, &'static str> {
    DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|_| "训练记录时间格式损坏，无法读取。")
}

fn parse_date(value: &str) -> Result<NaiveDate, &'static str> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| "训练日期格式损坏，无法读取。")
}

fn side_str(side: Option<Side>) -> Option<&'static str> {
    side.map(|side| match side {
        Side::Left => "left",
        Side::Right => "right",
    })
}

fn parse_side(value: Option<String>) -> Result<Option<Side>, &'static str> {
    match value.as_deref() {
        None => Ok(None),
        Some("left") => Ok(Some(Side::Left)),
        Some("right") => Ok(Some(Side::Right)),
        Some(_) => Err("训练记录侧别无法识别。"),
    }
}

fn unit_str(unit: Unit) -> &'static str {
    match unit {
        Unit::Reps => "reps",
        Unit::Seconds => "seconds",
        Unit::Minutes => "minutes",
        Unit::Breaths => "breaths",
        Unit::Free => "free",
    }
}

fn parse_unit(value: &str) -> Result<Unit, &'static str> {
    match value {
        "reps" => Ok(Unit::Reps),
        "seconds" => Ok(Unit::Seconds),
        "minutes" => Ok(Unit::Minutes),
        "breaths" => Ok(Unit::Breaths),
        "free" => Ok(Unit::Free),
        _ => Err("训练记录单位无法识别。"),
    }
}
