use std::collections::HashSet;
use std::sync::Mutex;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{State, ipc::Request};
use training_feedback_desktop::{
    application::Desktop,
    catalog::ImageRef,
    prescription::{ExercisePin, GuidancePin, Occurrence},
    session::{
        AbortReason, ActualDoseInput, ExerciseResult, RetractionTarget, SessionController,
        SystemClock,
    },
    storage::{
        RootError,
        training::{StoreError, StoreResult},
    },
};

use crate::api::{CommandError, decode};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TrainingRequest {
    root_token: String,
    action: Action,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Action {
    Home,
    Preview {
        revision: String,
    },
    Start {
        revision: String,
        token: String,
    },
    Update {
        id: String,
        version: u64,
        change: Change,
    },
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Change {
    Navigate {
        position: u32,
    },
    Next,
    Record {
        occurrence: String,
        outcome: ExerciseResult,
        actual: Vec<ActualDoseInput>,
        note: String,
    },
    PreviewRound,
    ConfirmRound {
        token: String,
    },
    Retract {
        occurrence: String,
    },
    RetractBatch {
        batch: String,
    },
    Pause,
    Resume,
    Finish,
    Abort {
        reason: AbortReason,
        note: String,
    },
}

/// Frozen, path-free guidance projection shared by active training and history.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FrozenGuidance<'a> {
    exercise_ref: &'a str,
    name: &'a str,
    counting: &'a str,
    original: ImageRef,
    caption: &'a str,
    #[serde(flatten)]
    guidance: &'a GuidancePin,
}

pub(crate) fn frozen_detail(pin: &ExercisePin) -> FrozenGuidance<'_> {
    let asset = pin.assets.iter().find(|asset| asset.is_usable());
    FrozenGuidance {
        exercise_ref: &pin.content.sha256,
        name: &pin.name,
        counting: &pin.counting,
        original: asset.map_or_else(ImageRef::unavailable, |a| ImageRef::Frozen {
            handle: a.sha256.clone(),
        }),
        caption: asset.map_or("历史图片不可用", |a| a.caption.as_str()),
        guidance: &pin.guidance,
    }
}

pub(crate) fn step(occurrence: &Occurrence) -> Value {
    json!({
        "position": occurrence.position,
        "name": occurrence.exercise.name,
        "phase": occurrence.phase,
        "group": occurrence.group_name,
        "round": occurrence.round,
        "side": occurrence.side,
        "mode": occurrence.mode,
        "unit": occurrence.unit,
        "sets": occurrence.sets,
        "note": occurrence.note,
        "rest": occurrence.rest_after_seconds,
        "boundary": occurrence.rest_boundary,
        "transition": occurrence.transition,
    })
}

fn current(controller: &SessionController) -> StoreResult<Value> {
    let session = controller.session();
    if session.status.is_terminal() {
        let outcome_count = |target: ExerciseResult| {
            session
                .occurrences
                .iter()
                .filter(|row| row.result.as_ref().is_some_and(|r| r.outcome == target))
                .count()
        };
        let recorded_count = session
            .occurrences
            .iter()
            .filter(|row| row.result.is_some())
            .count();
        return Ok(json!({
            "kind":"ended",
            "status":session.status,
            "name":session.plan_name,
            "date":session.training_date,
            "totalSteps":session.occurrences.len(),
            "recordedCount":recorded_count,
            "completedCount":outcome_count(ExerciseResult::Completed),
            "exceededCount":outcome_count(ExerciseResult::Exceeded),
            "partialCount":outcome_count(ExerciseResult::Partial),
            "notCompletedCount":outcome_count(ExerciseResult::NotCompleted),
            "startedAt":session.started_at,
            "endedAt":session.ended_at,
            "abortReason":session.abort_reason,
        }));
    }
    let proposed = controller.proposed_status().ok();
    let row = session
        .occurrences
        .get(session.position as usize)
        .ok_or(StoreError::StaleTarget)?;
    let progress = session
        .occurrences
        .iter()
        .map(|occurrence| {
            json!({
                "position": occurrence.position,
                "name": occurrence.frozen.exercise.name,
                "side": occurrence.frozen.side,
                "round": occurrence.frozen.round,
                "outcome": occurrence.result.as_ref().map(|result| result.outcome),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "kind": "session",
        "id": session.id,
        "version": session.version,
        "status": session.status,
        "name": session.plan_name,
        "date": session.training_date,
        "previous": session.is_previous_day(&SystemClock),
        "step": step(&row.frozen),
        "occurrence": row.id,
        "result": row.result,
        "progress": progress,
        "guidance": frozen_detail(&row.frozen.exercise),
        "pausedAt": session.paused_at,
        "proposed": proposed,
    }))
}

#[tauri::command]
pub fn training(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Value, CommandError> {
    let TrainingRequest { root_token, action } = decode(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&root_token)?;
    let now = Utc::now();

    let session = match action {
        Action::Home => {
            if let Some(summary) = store.get_unfinished_session_summary()? {
                store
                    .get_session(&summary.id)?
                    .ok_or(StoreError::StaleTarget)?
            } else {
                store.ensure_builtin_plans()?;
                let plans = store
                    .home_plan_summaries()?
                    .into_iter()
                    .map(|(revision, name, step_count, body_areas)| {
                        json!({"revision":revision,"name":name,"stepCount":step_count,"bodyAreas":body_areas})
                    })
                    .collect::<Vec<_>>();
                return Ok(json!({"kind":"home","plans":plans}));
            }
        }
        Action::Preview { revision } => {
            if store.has_unfinished_session().map_err(StoreError::from)? {
                return Err(
                    StoreError::Domain("已有未结束的训练会话，请先恢复或结束该会话。").into(),
                );
            }
            let preview = store.preview_session_start(&revision, &SystemClock)?;
            return Ok(json!({
                "kind": "preview",
                "revision": revision,
                "name": preview.plan_name,
                "date": preview.training_date,
                "token": preview.token,
                "steps": preview.occurrences.iter().map(step).collect::<Vec<_>>(),
            }));
        }
        Action::Start { revision, token } => {
            store.create_session(&revision, &token, &SystemClock)?
        }
        Action::Update {
            id,
            version,
            change,
        } => match change {
            Change::Navigate { position } => store.navigate_session(&id, version, position, now)?,
            Change::Next => store.navigate_next_unfinished(&id, version, now)?,
            Change::Record {
                occurrence,
                outcome,
                actual,
                note,
            } => {
                store.record_occurrence(&id, version, &occurrence, outcome, &actual, &note, now)?
            }
            Change::PreviewRound => {
                let session = store.get_session(&id)?.ok_or(StoreError::StaleTarget)?;
                if session.version != version {
                    return Err(StoreError::StaleTarget.into());
                }
                let controller = SessionController::from_session(session);
                let preview = controller.preview_round().map_err(CommandError::invalid)?;
                let ids = preview
                    .occurrence_ids
                    .iter()
                    .map(String::as_str)
                    .collect::<HashSet<_>>();
                let steps = controller
                    .session()
                    .occurrences
                    .iter()
                    .filter(|occurrence| ids.contains(occurrence.id.as_str()))
                    .map(|occurrence| step(&occurrence.frozen))
                    .collect::<Vec<_>>();
                return Ok(json!({"kind":"round","token":preview.token,"steps":steps}));
            }
            Change::ConfirmRound { token } => store.complete_round(&id, version, &token, now)?,
            Change::Retract { occurrence } => {
                store.retract_result(&id, version, RetractionTarget::Occurrence(occurrence), now)?
            }
            Change::RetractBatch { batch } => {
                store.retract_result(&id, version, RetractionTarget::Batch(batch), now)?
            }
            Change::Pause => store.pause_session(&id, version, now)?,
            Change::Resume => store.resume_session(&id, version, now)?,
            Change::Finish => store.finish_session(&id, version, now)?,
            Change::Abort { reason, note } => {
                store.abort_session(&id, version, reason, &note, now)?
            }
        },
    };
    let controller = SessionController::from_session(session);
    let response = current(&controller)?;
    store.remember_running(controller.into_session());
    Ok(response)
}
