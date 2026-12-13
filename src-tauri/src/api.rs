use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppInfoRequest {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    app_version: String,
    platform: &'static str,
}

#[derive(Serialize)]
pub struct CommandError {
    code: &'static str,
    message: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
}

#[tauri::command]
pub fn get_app_info(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<AppInfo, CommandError> {
    let invalid = || CommandError {
        code: "INVALID_INPUT",
        message: "应用信息请求格式不正确，请重新打开应用。",
        field: Some("request"),
    };
    let tauri::ipc::InvokeBody::Json(body) = request.body() else {
        return Err(invalid());
    };
    let payload = body.get("request").ok_or_else(invalid)?;
    AppInfoRequest::deserialize(payload).map_err(|_| invalid())?;
    Ok(AppInfo {
        app_version: app.package_info().version.to_string(),
        platform: std::env::consts::OS,
    })
}
