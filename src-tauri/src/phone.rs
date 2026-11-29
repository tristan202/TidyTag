//! Phones over Wi-Fi (phase 9a): finding and pairing TidyTag Companion, and checking that a
//! phone answers before its folders are opened. Reading and writing go through the core's
//! file layer like any other path.

use crate::commands::WriteState;
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;
use tauri::State;
use tidytag_core::phone::client::{discover, forget, pair, save_paired, PhoneInfo};

/// What the last search found (the pairing dialog picks one by index).
#[derive(Default)]
pub struct PhoneState(Mutex<Vec<PhoneInfo>>);

#[derive(Serialize)]
pub struct FoundPhone {
    id: String,
    name: String,
}

/// Broadcasts for phones with the app switched on.
// from: ActAddPhoneExecute (DiscoverPhones)
#[tauri::command]
pub async fn phone_discover(state: State<'_, PhoneState>) -> Result<Vec<FoundPhone>, String> {
    let found = tauri::async_runtime::spawn_blocking(|| discover(1500, 0)).await.map_err(|e| e.to_string())?;
    let out = found.iter().map(|f| FoundPhone { id: f.id.clone(), name: f.name.clone() }).collect();
    *state.0.lock().unwrap_or_else(|e| e.into_inner()) = found;
    Ok(out)
}

/// Pairs the found phone at `index` with the code its screen shows; false for a wrong code.
/// Saves it in [Phones] and drops the open connections (as 1.2's ResetPhones).
// from: ActAddPhoneExecute (PairPhone, SavePairedPhone, ResetPhones)
#[tauri::command]
pub async fn phone_pair(writes: State<'_, WriteState>, state: State<'_, PhoneState>, index: usize, code: String) -> Result<bool, String> {
    let _busy = writes.claim()?;
    let info = state.0.lock().unwrap_or_else(|e| e.into_inner()).get(index).cloned().ok_or("no phone")?;
    let token = tauri::async_runtime::spawn_blocking(move || pair(&info, code.trim()).map(|t| (info, t)))
        .await
        .map_err(|e| e.to_string())?;
    let Some((info, token)) = token else { return Ok(false) };
    save_paired(&info, &token);
    tidytag_core::fsl::reset_phones();
    Ok(true)
}

/// Removes the paired phone `name` from [Phones] and drops the open connections.
#[tauri::command]
pub async fn phone_forget(writes: State<'_, WriteState>, name: String) -> Result<(), String> {
    let _busy = writes.claim()?;
    tauri::async_runtime::spawn_blocking(move || forget(&name)).await.map_err(|e| e.to_string())?;
    tidytag_core::fsl::reset_phones();
    Ok(())
}

/// Err with 1.2's text when the phone of `path` cannot be reached (the status bar shows it).
// from: TShellTreeView.OnPhoneError
#[tauri::command]
pub async fn phone_reach(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = Path::new(&path);
        tidytag_core::fsl::phone_for_path(p)?;
        tidytag_core::fsl::list_dir(p).map(drop)
    })
    .await
    .map_err(|e| e.to_string())?
}
