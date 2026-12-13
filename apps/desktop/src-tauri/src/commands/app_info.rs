use crate::domain::app_info::AppInfo;

/// Returns basic application information.
#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo::current()
}
