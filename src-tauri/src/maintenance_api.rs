use crate::api::{CommandError, decode};
use serde::Deserialize;
use std::sync::Mutex;
use tauri::{State, ipc::Request};
use training_feedback_desktop::{application::Desktop, storage::RootError};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Target {
    root_token: String,
}

#[tauri::command]
pub async fn backup_root(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<bool, CommandError> {
    let target: Target = decode(&request)?;
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_title("选择独立的空目录保存完整备份")
        .pick_folder()
        .await
    else {
        return Ok(false);
    };
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    desktop
        .backup(&target.root_token, folder.path())
        .map_err(|e| match e {
            RootError::Io | RootError::Incomplete => {
                CommandError::invalid("备份未完成。源目录未改变，请检查磁盘空间并另选空目录。")
            }
            _ => e.into(),
        })?;
    Ok(true)
}

#[tauri::command]
pub fn open_releases() -> Result<(), CommandError> {
    #[cfg(windows)]
    {
        let windows = std::env::var_os("SystemRoot").ok_or(RootError::Io)?;
        std::process::Command::new(std::path::PathBuf::from(windows).join("explorer.exe"))
            .arg("https://github.com/YYMichaelChen/TrainingFeedback/releases")
            .spawn()
            .map_err(|_| {
                CommandError::invalid("无法打开发布页，请使用浏览器访问项目的 GitHub Releases。")
            })?;
        Ok(())
    }
    #[cfg(not(windows))]
    Err(CommandError::invalid(
        "请使用浏览器访问项目的 GitHub Releases。",
    ))
}
