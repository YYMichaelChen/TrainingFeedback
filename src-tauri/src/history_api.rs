use crate::{
    api::{CommandError, decode},
    training_api::{frozen_detail, step},
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Mutex;
use tauri::{State, ipc::Request};
use training_feedback_desktop::{
    application::Desktop,
    session::{Clock, FeedbackAreaInput, NoteTarget, Session, SessionEventKind, SystemClock},
    storage::{RootError, training::StoreError},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HistoryRequest {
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
    List {
        offset: u32,
        pending: bool,
    },
    Detail {
        id: String,
    },
    Guidance {
        id: String,
        occurrence: String,
    },
    Correct {
        id: String,
        version: u64,
        occurrence: Option<String>,
        expected: String,
        note: String,
    },
    Feedback {
        id: String,
        version: u64,
        areas: Vec<FeedbackAreaInput>,
        note: Option<String>,
    },
}

fn detail(session: Session) -> Value {
    let rows = session
        .occurrences
        .iter()
        .map(|row| json!({"id":row.id,"step":step(&row.frozen),"result":row.result}))
        .collect::<Vec<_>>();
    let corrections=session.events.iter().filter(|e|e.kind==SessionEventKind::NoteCorrected).map(|e|json!({
        "at":e.occurred_at,"old":e.facts["oldNote"],"note":e.facts["newNote"],"occurrence":e.facts["occurrenceId"]
    })).collect::<Vec<_>>();
    json!({"id":session.id,"name":session.plan_name,"date":session.training_date,"status":session.status,
        "version":session.version,"rows":rows,"corrections":corrections,"feedback":session.feedback,
        "areas":session.can_submit_feedback(SystemClock.today()).then(||session.feedback_areas()),
        "abortReason":session.abort_reason,"abortNote":session.abort_note,"startedAt":session.started_at,"endedAt":session.ended_at})
}

#[tauri::command]
pub fn history(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Value, CommandError> {
    let HistoryRequest { root_token, action } = decode(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&root_token)?;
    let session = match action {
        Action::List { offset, pending } => {
            let mut rows = store.history_page(pending, SystemClock.today(), offset)?;
            let more = rows.len() > 20;
            rows.truncate(20);
            return Ok(json!({"items":rows,"more":more}));
        }
        Action::Detail { id } => store
            .get_session(&id)?
            .filter(|s| s.status.is_terminal())
            .ok_or(StoreError::StaleTarget)?,
        Action::Guidance { id, occurrence } => {
            let session = store
                .get_session(&id)?
                .filter(|s| s.status.is_terminal())
                .ok_or(StoreError::StaleTarget)?;
            let row = session
                .occurrences
                .iter()
                .find(|o| o.id == occurrence)
                .ok_or(StoreError::StaleTarget)?;
            return Ok(json!(frozen_detail(&row.frozen.exercise)));
        }
        Action::Correct {
            id,
            version,
            occurrence,
            expected,
            note,
        } => {
            let target = occurrence
                .map(NoteTarget::Occurrence)
                .unwrap_or(NoteTarget::OverallFeedback);
            store.correct_session_note(&id, version, target, &expected, &note, Utc::now())?
        }
        Action::Feedback {
            id,
            version,
            areas,
            note,
        } => store.submit_feedback(&id, version, &areas, note.as_deref(), Utc::now())?,
    };
    Ok(detail(session))
}
