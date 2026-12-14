use std::{fs::File, io::Read, path::Path, sync::Mutex};

use serde::Deserialize;
use tauri::{
    State,
    ipc::{Request, Response},
};
use training_feedback_desktop::{
    application::Desktop,
    catalog::{Detail, Page, Search, Size},
    exercise_file,
    storage::{
        RootError,
        library::{self, ExerciseFacets},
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
struct ExerciseTarget {
    root_token: String,
    exercise_ref: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LibraryImageRequest {
    root_token: String,
    kind: String,
    handle: String,
    size: Option<Size>,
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
pub fn get_library_image(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Response, CommandError> {
    let target = decode::<LibraryImageRequest>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    let bytes = library::library_image(
        store,
        &target.kind,
        &target.handle,
        target.size.unwrap_or(Size::Original),
    )?;
    Ok(Response::new(bytes))
}

fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>, CommandError> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| CommandError::invalid("无法读取所选文件，请检查文件及读取权限。"))?;
    Ok(bytes)
}

#[tauri::command]
pub fn delete_exercise(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<(), CommandError> {
    let target = decode::<ExerciseTarget>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(library::delete_exercise(store, &target.exercise_ref)?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ImportTarget {
    root_token: String,
    replace_ref: Option<String>,
}

#[tauri::command]
pub async fn import_exercise(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Option<String>, CommandError> {
    let target = decode::<ImportTarget>(&request)?;
    state
        .lock()
        .map_err(|_| RootError::Io)?
        .store(&target.root_token)?;
    let Some(guide) = rfd::AsyncFileDialog::new()
        .set_title("第 1 步：选择动作指导")
        .add_filter("动作指导", &["json", "md", "markdown"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let extension = guide
        .path()
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let input = exercise_file::parse(
        &read_file(guide.path(), exercise_file::MAX_GUIDE_BYTES)?,
        &extension,
    )
    .map_err(CommandError::invalid)?;
    let action = if target.replace_ref.is_some() {
        "替换图文"
    } else {
        "导入"
    };
    let Some(image) = rfd::AsyncFileDialog::new()
        .set_title(format!("第 2 步：选择「{}」的示意图并{action}", input.name))
        .add_filter("动作示意图", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let bytes = read_file(image.path(), exercise_file::MAX_IMAGE_BYTES)?;
    let image = exercise_file::prepare_image(bytes).map_err(CommandError::invalid)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&target.root_token)?;
    Ok(Some(library::import_exercise(
        store,
        input,
        image,
        target.replace_ref.as_deref(),
    )?))
}
