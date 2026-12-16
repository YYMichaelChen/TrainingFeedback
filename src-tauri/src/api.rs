use std::sync::Mutex;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tauri::{
    AppHandle, State,
    ipc::{InvokeBody, Request},
};
use training_feedback_desktop::{
    application::{Desktop, Preferences, RootState},
    catalog::{CatalogError, Size},
    storage::{Mode, RootError, training::StoreError},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Select {
    mode: Mode,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    expected_root_token: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "outcome", rename_all = "lowercase")]
pub enum Selection {
    Cancelled,
    Selected { root: RootState },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    app_version: String,
    platform: &'static str,
}

#[derive(Serialize)]
pub struct CommandError {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
}

impl From<RootError> for CommandError {
    fn from(error: RootError) -> Self {
        let (code, message) = match error {
            RootError::Invalid => ("INVALID_INPUT", "请求格式不正确，请重新选择。"),
            RootError::Empty => ("ROOT_INCOMPLETE", "该目录为空。请明确选择新建数据目录。"),
            RootError::NotEmpty => (
                "ROOT_NOT_EMPTY",
                "此目录非空，原文件已保留。请另选空目录新建，或打开已有数据目录。",
            ),
            RootError::Legacy => (
                "ROOT_LEGACY",
                "这是旧版数据目录，原数据已保留。请另选空目录新建。",
            ),
            RootError::Unsupported => (
                "ROOT_UNSUPPORTED",
                "无法确认此数据格式受支持，原数据已保留。请另选目录。",
            ),
            RootError::Incomplete => (
                "ROOT_INCOMPLETE",
                "数据目录不完整或未正常关闭，原数据已保留。请另选目录。",
            ),
            RootError::UnsafeLocation => (
                "ROOT_UNSUPPORTED",
                "此位置不适合保存训练数据，请另选独立目录。",
            ),
            RootError::Stale => ("STALE_TARGET", "数据目录已变化，请刷新后重新选择。"),
            RootError::Busy => (
                "ROOT_BUSY",
                "请先暂停训练、处理未保存的编辑，或关闭占用该目录的应用。",
            ),
            RootError::Io => (
                "IO_FAILED",
                "无法读写数据目录或应用配置。请检查权限或另选目录。",
            ),
        };
        Self {
            code,
            message: message.into(),
            field: matches!(error, RootError::Invalid).then_some("request"),
        }
    }
}

impl From<StoreError> for CommandError {
    fn from(error: StoreError) -> Self {
        Self {
            code: error.code(),
            message: error.message().into(),
            field: None,
        }
    }
}

impl CommandError {
    pub(crate) fn io(message: impl Into<String>) -> Self {
        Self {
            code: "IO_FAILED",
            message: message.into(),
            field: None,
        }
    }

    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: "INVALID_INPUT",
            message: message.into(),
            field: None,
        }
    }
}

pub(crate) fn decode<T: DeserializeOwned>(request: &Request<'_>) -> Result<T, CommandError> {
    let InvokeBody::Json(body) = request.body() else {
        return Err(RootError::Invalid.into());
    };
    let payload = body
        .get("request")
        .filter(|v| v.is_object())
        .ok_or(RootError::Invalid)?;
    T::deserialize(payload).map_err(|_| RootError::Invalid.into())
}

#[tauri::command]
pub fn get_app_info(app: AppHandle, request: Request<'_>) -> Result<AppInfo, CommandError> {
    decode::<Empty>(&request)?;
    Ok(AppInfo {
        app_version: app.package_info().version.to_string(),
        platform: std::env::consts::OS,
    })
}

#[tauri::command]
pub fn get_preferences(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Preferences, CommandError> {
    decode::<Empty>(&request)?;
    Ok(state.lock().map_err(|_| RootError::Io)?.preferences()?)
}

#[tauri::command]
pub fn save_preferences(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<(), CommandError> {
    let prefs: Preferences = decode(&request)?;
    Ok(state
        .lock()
        .map_err(|_| RootError::Io)?
        .save_preferences(&prefs)?)
}

#[tauri::command]
pub fn get_root_state(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<RootState, CommandError> {
    decode::<Empty>(&request)?;
    Ok(state.lock().map_err(|_| RootError::Io)?.root_state()?)
}

#[tauri::command]
pub async fn select_root(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Selection, CommandError> {
    let Select {
        mode,
        expected_root_token,
    } = decode(&request)?;
    let expected = expected_root_token.as_deref();
    state
        .lock()
        .map_err(|_| RootError::Io)?
        .check_switch(expected)?;
    let title = match mode {
        Mode::Create => "选择已有的空目录以新建训练数据",
        Mode::Open => "打开训练数据目录",
    };
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_title(title)
        .pick_folder()
        .await
    else {
        return Ok(Selection::Cancelled);
    };
    let root = state
        .lock()
        .map_err(|_| RootError::Io)?
        .select(folder.path(), mode, expected)?;
    Ok(Selection::Selected { root })
}

impl From<CatalogError> for CommandError {
    fn from(error: CatalogError) -> Self {
        let (code, message) = match error {
            CatalogError::Invalid => ("INVALID_INPUT", "每页请读取 1 至 50 个动作。"),
            CatalogError::Stale => ("STALE_TARGET", "动作版本或查询条件已变化，请重新选择。"),
            CatalogError::Unavailable => ("IMAGE_UNAVAILABLE", "示意图不可用，仍可阅读文字指导。"),
        };
        Self {
            code,
            message: message.into(),
            field: None,
        }
    }
}

// Only built-in keys can cross this root-independent boundary, never a path or user handle.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum PackageImage {
    Bundled { key: String, size: Size },
}

#[tauri::command]
pub fn get_exercise_image(request: Request<'_>) -> Result<tauri::ipc::Response, CommandError> {
    let PackageImage::Bundled { key, size } = decode(&request)?;
    let catalog = training_feedback_desktop::catalog::bundled().ok_or(CatalogError::Unavailable)?;
    Ok(tauri::ipc::Response::new(
        catalog.image(&key, size)?.to_vec(),
    ))
}
