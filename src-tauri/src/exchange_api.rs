use std::sync::Mutex;

use chrono::Utc;
use serde::Deserialize;
use tauri::{State, ipc::Request};
use training_feedback_desktop::{
    application::Desktop,
    exchange::{EvidencePreview, PlanExportIntent, PlanExportPreview},
    storage::{
        RootError,
        plans::{PlanEditorData, StandalonePlanPreview},
    },
};

use crate::api::{CommandError, decode};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ImportPreview {
    root_token: String,
    file_name: String,
    bytes: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ImportConfirm {
    root_token: String,
    #[serde(default)]
    file_name: Option<String>,
    bytes: Vec<u8>,
    expected_sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanExportTarget {
    root_token: String,
    revision_id: String,
    intent: PlanExportIntent,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanExportConfirm {
    root_token: String,
    revision_id: String,
    intent: PlanExportIntent,
    preview_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TemplateRequest {
    root_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EvidenceExportTarget {
    root_token: String,
    session_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EvidenceExportConfirm {
    root_token: String,
    session_ids: Vec<String>,
    preview_token: String,
}

#[tauri::command]
pub fn preview_plan_import(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<StandalonePlanPreview, CommandError> {
    let input = decode::<ImportPreview>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.preview_plan_import(&input.file_name, &input.bytes)?)
}

#[tauri::command]
pub fn confirm_plan_import(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let input = decode::<ImportConfirm>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.confirm_plan_import(
        input.file_name.as_deref(),
        &input.bytes,
        &input.expected_sha256,
        Utc::now(),
    )?)
}

#[tauri::command]
pub fn preview_plan_export(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanExportPreview, CommandError> {
    let input = decode::<PlanExportTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.preview_plan_export(&input.revision_id, input.intent, Utc::now())?)
}

#[tauri::command]
pub fn export_plan_bundle(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<tauri::ipc::Response, CommandError> {
    let input = decode::<PlanExportConfirm>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    let bytes = store.export_plan_bundle(
        &input.revision_id,
        input.intent,
        &input.preview_token,
        Utc::now(),
    )?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub fn get_plan_template(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanExportPreview, CommandError> {
    let input = decode::<TemplateRequest>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.plan_template(Utc::now())?)
}

#[tauri::command]
pub fn preview_evidence_export(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<EvidencePreview, CommandError> {
    let input = decode::<EvidenceExportTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.preview_evidence_export(&input.session_ids, Utc::now())?)
}

#[tauri::command]
pub fn export_evidence_bundle(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<tauri::ipc::Response, CommandError> {
    let input = decode::<EvidenceExportConfirm>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    let bytes =
        store.export_evidence_bundle(&input.session_ids, &input.preview_token, Utc::now())?;
    Ok(tauri::ipc::Response::new(bytes))
}
