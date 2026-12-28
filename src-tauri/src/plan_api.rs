use std::sync::Mutex;

use chrono::Utc;
use serde::Deserialize;
use tauri::{State, ipc::Request};
use training_feedback_desktop::{
    application::Desktop,
    storage::{
        RootError,
        plans::{BuiltinPlan, PlanEditorData, PlanListItem, PlanPreview, RawPlanDraft},
    },
};

use crate::api::{CommandError, decode};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RootOnly {
    root_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanTarget {
    root_token: String,
    revision_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanListTarget {
    root_token: String,
    plan_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SavePlan {
    root_token: String,
    revision_id: String,
    edit_version: u64,
    draft: RawPlanDraft,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewPlan {
    root_token: String,
    revision_id: String,
    edit_version: u64,
    #[serde(default)]
    draft: Option<RawPlanDraft>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ActivatePlan {
    root_token: String,
    revision_id: String,
    edit_version: u64,
    preview_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanVersionTarget {
    root_token: String,
    revision_id: String,
    edit_version: u64,
}

#[tauri::command]
pub fn list_plans(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Vec<PlanListItem>, CommandError> {
    let target = decode::<RootOnly>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    store.ensure_builtin_plans()?;
    Ok(store.list_plans()?)
}

#[tauri::command]
pub fn list_builtin_plans(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Vec<BuiltinPlan>, CommandError> {
    let target = decode::<RootOnly>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    store.ensure_builtin_plans()?;
    Ok(store.builtin_plans()?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BuiltinTarget {
    root_token: String,
    key: String,
    revision_id: Option<String>,
}

#[tauri::command]
pub fn set_builtin_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<(), CommandError> {
    let target = decode::<BuiltinTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.set_builtin_plan(&target.key, target.revision_id.as_deref())?)
}

#[tauri::command]
pub fn get_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let target = decode::<PlanTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.get_plan(&target.revision_id)?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Create {
    root_token: String,
    draft: RawPlanDraft,
}

#[tauri::command]
pub fn create_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let target = decode::<Create>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.create_plan(&target.draft, Utc::now())?)
}

#[tauri::command]
pub fn save_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let input = decode::<SavePlan>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.save_plan(
        &input.revision_id,
        input.edit_version,
        &input.draft,
        Utc::now(),
    )?)
}

#[tauri::command]
pub fn preview_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanPreview, CommandError> {
    let input = decode::<PreviewPlan>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.preview_plan(&input.revision_id, input.edit_version, input.draft.as_ref())?)
}

#[tauri::command]
pub fn activate_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanListItem, CommandError> {
    let input = decode::<ActivatePlan>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.activate_plan(
        &input.revision_id,
        input.edit_version,
        &input.preview_token,
        Utc::now(),
    )?)
}

#[tauri::command]
pub fn copy_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let target = decode::<PlanTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.copy_plan(&target.revision_id, Utc::now())?)
}

#[tauri::command]
pub fn upgrade_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanEditorData, CommandError> {
    let target = decode::<PlanListTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.upgrade_plan(&target.plan_id, Utc::now())?)
}

#[tauri::command]
pub fn discard_plan(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<(), CommandError> {
    let input = decode::<PlanVersionTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(store.discard_plan(&input.revision_id, input.edit_version)?)
}

#[tauri::command]
pub fn list_plan_revisions(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Vec<PlanListItem>, CommandError> {
    let target = decode::<PlanListTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(store.list_plan_revisions(&target.plan_id)?)
}
