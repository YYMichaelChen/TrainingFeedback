use std::{
    io::{Error, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use chrono::Utc;
use serde::Deserialize;
use tauri::{State, WebviewWindow, ipc::Request};
use tempfile::NamedTempFile;
use training_feedback_desktop::{
    application::Desktop,
    exchange::{
        EvidencePreview, PlanExportIntent, PlanExportPreview, PlanTemplate, ZipEntry, safe_stem,
        write_zip,
    },
    storage::{
        RootError,
        plans::{PlanEditorData, StandalonePlanPreview},
        training::StoreError,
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
struct SavePlanFile {
    root_token: String,
    format: PlanFormat,
    plan: Option<PlanFileSource>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanFileSource {
    name: String,
    revision_id: String,
    intent: PlanExportIntent,
    preview_token: String,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum PlanFormat {
    Json,
    Md,
    Zip,
}

#[derive(Default)]
pub struct LastPlanFile(Mutex<Option<PathBuf>>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedFile {
    path: String,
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
    format: PlanFormat,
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
pub fn get_plan_template(
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<PlanTemplate, CommandError> {
    let input = decode::<TemplateRequest>(&request)?;
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    Ok(desktop.store(&input.root_token)?.plan_template()?)
}

fn save_error(error: Error) -> CommandError {
    CommandError::io(match error.kind() {
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            "保存失败：没有写入权限或文件被占用。请关闭占用文件的程序或另选文件夹。"
        }
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => {
            "保存失败：磁盘空间不足。请清理空间或另选磁盘。"
        }
        ErrorKind::NotFound | ErrorKind::NotADirectory => {
            "保存失败：目标文件夹不存在。请重新选择保存位置。"
        }
        ErrorKind::InvalidInput | ErrorKind::InvalidFilename => {
            "保存失败：文件名无效或路径过长。请缩短文件名或另选文件夹。"
        }
        _ if matches!(error.raw_os_error(), Some(32 | 33)) => {
            "保存失败：文件正被占用。请关闭文件或换个文件名。"
        }
        _ => "保存失败：无法写入目标文件。请检查磁盘是否可用，或另选文件夹。",
    })
}

enum Output {
    Text(String),
    Archive(Vec<ZipEntry>),
}

fn write_export(
    path: &Path,
    extension: &str,
    output: Output,
    now: chrono::DateTime<Utc>,
) -> Result<(), CommandError> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        || name.contains(':')
    {
        return Err(CommandError::invalid(format!(
            "保存失败：请使用 .{extension} 扩展名。"
        )));
    }
    if [
        "training-feedback-root.json",
        "training_feedback.marker.json",
        ".training-feedback-cleanup.json",
        "last-root.json",
        "preferences.json",
    ]
    .iter()
    .any(|reserved| name.eq_ignore_ascii_case(reserved))
    {
        return Err(CommandError::invalid(
            "保存失败：这是应用保留的文件名，请换个名称。",
        ));
    }
    let folder = path.parent().ok_or(RootError::Invalid)?;
    // Only replace the selected destination once the complete file is on disk.
    let mut temp = NamedTempFile::new_in(folder).map_err(save_error)?;
    match output {
        Output::Text(text) => temp.write_all(text.as_bytes()),
        Output::Archive(entries) => write_zip(&mut temp, &entries, now),
    }
    .map_err(save_error)?;
    temp.as_file().sync_all().map_err(save_error)?;
    temp.persist(path).map_err(|e| save_error(e.error))?;
    Ok(())
}

#[tauri::command]
pub async fn save_plan_file(
    window: WebviewWindow,
    state: State<'_, Mutex<Desktop>>,
    last: State<'_, LastPlanFile>,
    request: Request<'_>,
) -> Result<Option<String>, CommandError> {
    let input: SavePlanFile = decode(&request)?;
    let (label, extension) = match input.format {
        PlanFormat::Json => ("JSON 计划文件", "json"),
        PlanFormat::Md => ("Markdown 文档", "md"),
        PlanFormat::Zip if input.plan.is_some() => ("可移植计划包", "zip"),
        PlanFormat::Zip => return Err(RootError::Invalid.into()),
    };
    let stem = input.plan.as_ref().map_or_else(
        || "template".to_owned(),
        |plan| safe_stem(&plan.name, "plan"),
    );
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title(format!("另存为 · {label}"))
        .add_filter(label, &[extension])
        .set_file_name(format!("training-feedback-plan-{stem}.{extension}"))
        .save_file()
        .await
    else {
        return Ok(None);
    };

    // Never hold the desktop lock across the dialog. Recheck the displayed source now.
    let mut desktop = state.lock().map_err(|_| RootError::Io)?;
    let store = desktop.store(&input.root_token)?;
    let now = Utc::now();
    let output = match input.plan {
        Some(plan) if input.format == PlanFormat::Zip => Output::Archive(
            store.export_plan_bundle(&plan.revision_id, plan.intent, &plan.preview_token, now)?,
        ),
        source => {
            let text = if let Some(plan) = source {
                let preview = store.preview_plan_export(&plan.revision_id, plan.intent, now)?;
                if preview.preview_token != plan.preview_token {
                    return Err(StoreError::StaleTarget.into());
                }
                PlanTemplate {
                    json_text: preview.json_text,
                    markdown_text: preview.markdown_text,
                }
            } else {
                store.plan_template()?
            };
            if input.format == PlanFormat::Json {
                Output::Text(text.json_text)
            } else {
                Output::Text(text.markdown_text)
            }
        }
    };
    let path = file.path();
    let mut saved = last.0.lock().map_err(|_| RootError::Io)?;
    drop(desktop);
    write_export(path, extension, output, now)?;
    *saved = Some(path.to_owned());
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub fn open_plan_folder(
    last: State<'_, LastPlanFile>,
    request: Request<'_>,
) -> Result<(), CommandError> {
    let input: SavedFile = decode(&request)?;
    let saved = last.0.lock().map_err(|_| RootError::Io)?;
    let folder = saved
        .as_deref()
        .filter(|path| path.to_string_lossy() == input.path)
        .and_then(Path::parent)
        .filter(|dir| dir.is_dir())
        .ok_or_else(|| CommandError::invalid("保存位置已变化，请按显示的路径查找文件。"))?;
    let unavailable = || CommandError::io("无法打开所在文件夹，请按显示的路径查找文件。");
    let windows = std::env::var_os("SystemRoot").ok_or_else(unavailable)?;
    std::process::Command::new(PathBuf::from(windows).join("explorer.exe"))
        .arg(folder)
        .spawn()
        .map_err(|_| unavailable())?;
    Ok(())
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
pub async fn save_evidence_file(
    window: WebviewWindow,
    state: State<'_, Mutex<Desktop>>,
    request: Request<'_>,
) -> Result<Option<String>, CommandError> {
    let input = decode::<EvidenceExportConfirm>(&request)?;
    let extension = match input.format {
        PlanFormat::Json => "json",
        PlanFormat::Md => "md",
        PlanFormat::Zip => "zip",
    };
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("另存为训练记录")
        .add_filter("训练记录", &[extension])
        .set_file_name(format!(
            "training-feedback-evidence-{}-{}sessions.{extension}",
            Utc::now().format("%Y%m%d"),
            input.session_ids.len()
        ))
        .save_file()
        .await
    else {
        return Ok(None);
    };
    let now = Utc::now();
    let output = {
        let mut desktop = state.lock().map_err(|_| RootError::Io)?;
        let store = desktop.store(&input.root_token)?;
        if input.format == PlanFormat::Zip {
            Output::Archive(store.export_evidence_bundle(
                &input.session_ids,
                &input.preview_token,
                now,
            )?)
        } else {
            let preview = store.preview_evidence_export(&input.session_ids, now)?;
            if preview.preview_token != input.preview_token {
                return Err(StoreError::StaleTarget.into());
            }
            Output::Text(if input.format == PlanFormat::Json {
                preview.json_text
            } else {
                preview.markdown_text
            })
        }
    };
    write_export(file.path(), extension, output, now)?;
    Ok(Some(file.path().display().to_string()))
}
