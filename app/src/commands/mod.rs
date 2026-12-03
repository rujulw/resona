//! Thin tauri commands: parse, call one domain module, map the error. See docs/architecture/ipc.md.

mod error;

pub use error::IpcError;

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub schema_version: usize,
}

#[tauri::command]
pub fn app_info() -> Result<AppInfo, IpcError> {
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        schema_version: crate::db::MIGRATIONS.len(),
    })
}
