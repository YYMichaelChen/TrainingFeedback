use std::sync::Mutex;

use serde::Deserialize;
use tauri::{
    State,
    ipc::{Request, Response},
};
use training_feedback_desktop::{
    application::Desktop,
    catalog::{Detail, Page, Search, Size},
    storage::{
        RootError,
        library::{
            self, AuditExportFormat, CustomExerciseInput, CustomImageInput, ExerciseFacets,
            ExerciseReviewList, ExerciseReviewRecord, ExerciseVersions, LibraryActionKind,
            LibraryAuditExport, LibraryAuditPage, LibraryRequestDetail, LibraryRequestPage,
            LibraryRequestStatus, RemovalPreview, ReviewAttachmentInput, ReviewConclusion,
            ReviewInput,
        },
    },
};

use crate::api::{CommandError, decode};

fn original_size() -> Size {
    Size::Original
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RootOnly {
    root_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExerciseTarget {
    root_token: String,
    exercise_ref: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetEnabled {
    root_token: String,
    exercise_ref: String,
    enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveCustomExercise {
    expected_ref: Option<String>,
    root_token: String,
    exercise_key: Option<String>,
    name: String,
    aliases: Vec<String>,
    category: training_feedback_desktop::catalog::ExerciseCategory,
    primary_areas: Vec<String>,
    secondary_areas: Vec<String>,
    family_key: Option<String>,
    family_name: Option<String>,
    variant_role: training_feedback_desktop::prescription::VariantRole,
    parent_exercise_ref: Option<training_feedback_desktop::prescription::ExerciseRef>,
    starting_position_class: training_feedback_desktop::prescription::StartingPosition,
    guidance: training_feedback_desktop::prescription::GuidancePin,
    counting: String,
    images: Vec<CustomImageInput>,
}

impl From<SaveCustomExercise> for CustomExerciseInput {
    fn from(request: SaveCustomExercise) -> Self {
        Self {
            expected_ref: request.expected_ref,
            exercise_key: request.exercise_key,
            name: request.name,
            aliases: request.aliases,
            category: request.category,
            primary_areas: request.primary_areas,
            secondary_areas: request.secondary_areas,
            family_key: request.family_key,
            family_name: request.family_name,
            variant_role: request.variant_role,
            parent_exercise_ref: request.parent_exercise_ref,
            starting_position_class: request.starting_position_class,
            guidance: request.guidance,
            counting: request.counting,
            images: request.images,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AliasChange {
    root_token: String,
    exercise_ref: String,
    alias: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LibraryImageRequest {
    root_token: String,
    kind: String,
    handle: String,
    #[serde(default = "original_size")]
    size: Size,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ActionPreview {
    root_token: String,
    action: LibraryActionKind,
    exercise_refs: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ActionRequest {
    root_token: String,
    action: LibraryActionKind,
    exercise_refs: Vec<String>,
    reason: String,
    occurred_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestTransition {
    root_token: String,
    request_id: String,
    note: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestApply {
    root_token: String,
    request_id: String,
    expected_impact_hash: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestList {
    root_token: String,
    #[serde(default)]
    status: Option<LibraryRequestStatus>,
    #[serde(default)]
    cursor: Option<String>,
    limit: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestGet {
    root_token: String,
    request_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveReview {
    root_token: String,
    exercise_ref: String,
    conclusion: ReviewConclusion,
    reviewer: String,
    occurred_at: Option<String>,
    response_text: String,
    attachment: Option<ReviewAttachmentInput>,
}

impl From<SaveReview> for ReviewInput {
    fn from(request: SaveReview) -> Self {
        Self {
            exercise_ref: request.exercise_ref,
            conclusion: request.conclusion,
            reviewer: request.reviewer,
            occurred_at: request.occurred_at,
            response_text: request.response_text,
            attachment: request.attachment,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RevokeReview {
    root_token: String,
    review_id: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AuditList {
    root_token: String,
    #[serde(default)]
    exercise_ref: Option<String>,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    cursor: Option<String>,
    limit: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AuditExport {
    root_token: String,
    format: AuditExportFormat,
}

#[tauri::command]
pub fn list_exercises(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Page, CommandError> {
    let search = decode::<Search>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&search.root_token)?;
    Ok(library::list_exercises(store, &search)?)
}

#[tauri::command]
pub fn get_exercise(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Detail, CommandError> {
    let target = decode::<ExerciseTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::detail(store, &target.exercise_ref)?)
}

#[tauri::command]
pub fn list_exercise_facets(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<ExerciseFacets, CommandError> {
    let target = decode::<RootOnly>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::list_exercise_facets(store)?)
}

#[tauri::command]
pub fn save_custom_exercise(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Detail, CommandError> {
    let input = decode::<SaveCustomExercise>(&request)?;
    let root_token = input.root_token.clone();
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&root_token)?;
    Ok(library::save_custom_exercise(
        store,
        input.into(),
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn set_exercise_enabled(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Detail, CommandError> {
    let target = decode::<SetEnabled>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::set_exercise_enabled(
        store,
        &target.exercise_ref,
        target.enabled,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn list_exercise_versions(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<ExerciseVersions, CommandError> {
    let target = decode::<ExerciseTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::list_exercise_versions(
        store,
        &target.exercise_ref,
    )?)
}

#[tauri::command]
pub fn add_exercise_alias(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Detail, CommandError> {
    let change = decode::<AliasChange>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&change.root_token)?;
    Ok(library::add_exercise_alias(
        store,
        &change.exercise_ref,
        &change.alias,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn remove_exercise_alias(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Detail, CommandError> {
    let change = decode::<AliasChange>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&change.root_token)?;
    Ok(library::remove_exercise_alias(
        store,
        &change.exercise_ref,
        &change.alias,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn get_library_image(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Response, CommandError> {
    let target = decode::<LibraryImageRequest>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    let bytes = library::library_image(store, &target.kind, &target.handle, target.size)?;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub fn preview_exercise_action(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<RemovalPreview, CommandError> {
    let preview = decode::<ActionPreview>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&preview.root_token)?;
    Ok(library::preview_exercise_action(
        store,
        preview.action,
        &preview.exercise_refs,
    )?)
}

#[tauri::command]
pub fn request_exercise_action(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<ActionRequest>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::request_exercise_action(
        store,
        input.action,
        &input.exercise_refs,
        &input.reason,
        input.occurred_at.as_deref(),
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn review_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<RequestTransition>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::review_library_request(
        store,
        &input.request_id,
        &input.note,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn approve_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<RequestTransition>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::approve_library_request(
        store,
        &input.request_id,
        &input.note,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn apply_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<RequestApply>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::apply_library_request(
        store,
        &input.request_id,
        &input.expected_impact_hash,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn reject_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<RequestTransition>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::reject_library_request(
        store,
        &input.request_id,
        &input.note,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn cancel_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let input = decode::<RequestTransition>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::cancel_library_request(
        store,
        &input.request_id,
        &input.note,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn list_library_requests(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestPage, CommandError> {
    let query = decode::<RequestList>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&query.root_token)?;
    Ok(library::list_library_requests(
        store,
        query.status,
        query.cursor.as_deref(),
        query.limit,
    )?)
}

#[tauri::command]
pub fn get_library_request(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryRequestDetail, CommandError> {
    let query = decode::<RequestGet>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&query.root_token)?;
    Ok(library::get_library_request(store, &query.request_id)?)
}

#[tauri::command]
pub fn save_exercise_review(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<ExerciseReviewRecord, CommandError> {
    let input = decode::<SaveReview>(&request)?;
    let root_token = input.root_token.clone();
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&root_token)?;
    Ok(library::save_exercise_review(
        store,
        input.into(),
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn revoke_exercise_review(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<ExerciseReviewRecord, CommandError> {
    let input = decode::<RevokeReview>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    Ok(library::revoke_exercise_review(
        store,
        &input.review_id,
        &input.reason,
        chrono::Utc::now(),
    )?)
}

#[tauri::command]
pub fn list_exercise_reviews(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<ExerciseReviewList, CommandError> {
    let target = decode::<ExerciseTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::list_exercise_reviews(store, &target.exercise_ref)?)
}

#[tauri::command]
pub fn list_library_audit(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryAuditPage, CommandError> {
    let query = decode::<AuditList>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&query.root_token)?;
    Ok(library::list_library_audit(
        store,
        query.exercise_ref.as_deref(),
        query.action.as_deref(),
        query.cursor.as_deref(),
        query.limit,
    )?)
}

#[tauri::command]
pub fn export_library_audit(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<LibraryAuditExport, CommandError> {
    let query = decode::<AuditExport>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&query.root_token)?;
    Ok(library::export_library_audit(
        store,
        query.format,
        chrono::Utc::now(),
    )?)
}
