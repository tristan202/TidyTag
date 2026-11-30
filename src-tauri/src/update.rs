//! Updates from GitHub (tauri-plugin-updater): latest.json on the latest release names the
//! signed setup.exe. An installed TidyTag downloads and runs it; a portable one (no
//! uninstall.exe beside it) is only told, as its files are not the installer's to replace.

use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// The update the last check found, for `update_install`.
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

#[derive(Serialize)]
pub struct UpdateInfo {
    version: String,
    current: String,
    notes: String,
    /// false for the portable zip: it gets a link instead
    installable: bool,
}

fn installed() -> bool {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| tidytag_core::fsl::exists(&d.join("uninstall.exe")))).unwrap_or(false)
}

/// A newer version, or None. `auto` (the check at start) is skipped in a dev build.
#[tauri::command]
pub async fn update_check(app: AppHandle, pending: State<'_, PendingUpdate>, auto: bool) -> Result<Option<UpdateInfo>, String> {
    if auto && cfg!(debug_assertions) {
        return Ok(None);
    }
    let found = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let info = found.as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
        current: u.current_version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        installable: installed(),
    });
    *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = found;
    Ok(info)
}

/// Downloads the update found last, checks its signature and runs the installer, which closes
/// TidyTag and starts the new version. Returns only on an error.
#[tauri::command]
pub async fn update_install(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), String> {
    let Some(u) = pending.0.lock().unwrap_or_else(|e| e.into_inner()).take() else { return Err("no update".into()) };
    let mut done = 0u64;
    u.download_and_install(
        |chunk, total| {
            done += chunk as u64;
            let _ = app.emit("update-progress", (done, total.unwrap_or(0)));
        },
        || {},
    )
    .await
    .map_err(|e| e.to_string())
}
