//! Phone over USB (phase 9b): *Åbn mappe på telefon...* picks a folder on a phone (MTP), copies
//! it to a working copy, and the changes go back through the Windows shell. The open working
//! copy lives here; the renderer's 2-second timer asks it to send.
// from: mainform.pas (ActPhoneOpenExecute, PhoneSyncNow, PhoneRenamed, ScanFolder's FindMirrorRoot part)

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tidytag_core::phone::usb::mirror::Mirror;
use tidytag_core::phone::usb::{download_phone_folder, find_mirror_root, mirror_folder_for, pick_device_folder, shell::with_sta, Picked, MANIFEST};
use tidytag_core::rename::LogItem;

/// The open working copy (1.2's FPhone).
#[derive(Default)]
pub struct MirrorState(Mutex<Option<Mirror>>);

#[derive(Serialize, Debug, PartialEq)]
pub struct MirrorInfo {
    root: String,
    title: String,
}

#[derive(Serialize, Debug)]
pub struct Sent {
    sent: usize,
    errors: Vec<String>,
}

fn owner(app: &AppHandle) -> isize {
    app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map_or(0, |h| h.0 as isize)
}

fn info(m: &Mirror) -> MirrorInfo {
    MirrorInfo { root: m.root.to_string_lossy().into_owned(), title: m.title.clone() }
}

/// Sends what is left of `m` (with force) on a shell thread.
fn sync_now(m: &mut Mirror, owner: isize, force: bool) -> (usize, Vec<String>) {
    with_sta(|| m.sync(owner, force))
}

/// ScanFolder's part: leaving a working copy sends what is left; entering one loads it.
fn enter(state: &MirrorState, owner: isize, folder: &Path) -> Option<MirrorInfo> {
    let root = find_mirror_root(folder);
    let mut g = state.0.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().is_some_and(|m| root.as_ref().is_none_or(|r| !same(&m.root, r))) {
        if let Some(mut m) = g.take() {
            sync_now(&mut m, owner, true); // leaving the working copy: send what is left
        }
    }
    if g.is_none() {
        if let Some(r) = root {
            *g = Mirror::load(&r).ok();
        }
    }
    g.as_ref().map(info)
}

fn same(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_end_matches('\\').to_lowercase() == b.to_string_lossy().trim_end_matches('\\').to_lowercase()
}

/// After a rename or an undo in the working copy; on undo only what really moved back.
// from: PhoneRenamed
fn renamed(state: &MirrorState, log: &[LogItem], reverse: bool) {
    let mut g = state.0.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = g.as_mut() else { return };
    if reverse {
        for it in log.iter().rev() {
            if tidytag_core::fsl::exists(Path::new(&it.old_name)) {
                m.renamed(Path::new(&it.new_name), Path::new(&it.old_name));
            }
        }
    } else {
        for it in log {
            m.renamed(Path::new(&it.old_name), Path::new(&it.new_name));
        }
    }
}

/// Windows' folder picker, which can show phones. None when cancelled.
#[tauri::command]
pub async fn phone_open_folder(app: AppHandle, caption: String) -> Option<Picked> {
    let owner = owner(&app);
    tauri::async_runtime::spawn_blocking(move || with_sta(|| pick_device_folder(owner, &caption))).await.ok().flatten()
}

/// Copies the picked phone folder to its working copy and returns that folder. A working copy
/// of the same folder (open now, or left from before) sends what it still holds first.
// from: ActPhoneOpenExecute
#[tauri::command]
pub async fn phone_download(app: AppHandle, state: State<'_, MirrorState>, key: String, title: String) -> Result<String, String> {
    let owner = owner(&app);
    let local = mirror_folder_for(&title);
    let open = {
        let mut g = state.0.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().is_some_and(|m| same(&m.root, &local)) { g.take() } else { None }
    };
    let local2 = local.clone();
    tauri::async_runtime::spawn_blocking(move || {
        with_sta(|| {
            if let Some(mut m) = open {
                m.sync(owner, true);
            } else if tidytag_core::fsl::exists_file(&local2.join(MANIFEST)) {
                if let Ok(mut old) = Mirror::load(&local2) {
                    old.sync(owner, true);
                }
            }
            download_phone_folder(owner, &key, &title, &local2)
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(local.to_string_lossy().into_owned())
}

/// Called when a folder is opened: the working copy it lies in (title for the caption), or None.
#[tauri::command]
pub async fn mirror_enter(app: AppHandle, folder: String) -> Result<Option<MirrorInfo>, String> {
    let owner = owner(&app);
    // the lock is held while a leaving copy is sent: nothing else may use the mirror meanwhile
    tauri::async_runtime::spawn_blocking(move || enter(&app.state::<MirrorState>(), owner, &PathBuf::from(folder))).await.map_err(|e| e.to_string())
}

/// Sends what changed (the timer; `force` when leaving or closing).
// from: PhoneSyncNow
#[tauri::command]
pub async fn mirror_sync(app: AppHandle, state: State<'_, MirrorState>, force: bool) -> Result<Sent, String> {
    let owner = owner(&app);
    let taken = state.0.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some(mut m) = taken else { return Ok(Sent { sent: 0, errors: Vec::new() }) };
    let (m, (sent, errors)) = tauri::async_runtime::spawn_blocking(move || {
        let r = sync_now(&mut m, owner, force);
        (m, r)
    })
    .await
    .map_err(|e| e.to_string())?;
    let mut g = state.0.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(m); // unless another folder was entered meanwhile
    }
    Ok(Sent { sent, errors })
}

#[tauri::command]
pub fn mirror_renamed(state: State<'_, MirrorState>, log: Vec<LogItem>, reverse: bool) {
    renamed(&state, &log, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_state_follows_folder() {
        let d = std::env::temp_dir().join(format!("tidytag-usbcmd-{}", std::process::id()));
        let root = d.join("Rock");
        std::fs::create_dir_all(root.join("Live")).unwrap();
        // a working copy whose phone is gone: leaving it only reports, nothing is sent
        std::fs::write(root.join(MANIFEST), "R\tP:00\tRock\tPixel\\Music\\Rock\tRock\r\nF\tc.mp3\tP:01\tc.mp3\t\t0\r\nF\tb.mp3\tP:02\tb.mp3\t\t0\r\n").unwrap();
        std::fs::write(root.join("a.mp3"), b"x").unwrap();
        let manifest = || std::fs::read_to_string(root.join(MANIFEST)).unwrap();
        let state = MirrorState::default();
        let got = enter(&state, 0, &root.join("Live")).expect("entered from a subfolder");
        assert_eq!(got, MirrorInfo { root: root.to_string_lossy().into_owned(), title: r"Pixel\Music\Rock".into() });
        assert!(enter(&state, 0, &d).is_none(), "left");
        assert!(state.0.lock().unwrap().is_none());
        // renamed with reverse: only names that exist again
        enter(&state, 0, &root).unwrap();
        std::fs::write(root.join("b.mp3"), b"x").unwrap();
        let log = vec![
            LogItem { old_name: root.join("a.mp3").to_string_lossy().into(), new_name: root.join("c.mp3").to_string_lossy().into() },
            LogItem { old_name: root.join("gone.mp3").to_string_lossy().into(), new_name: root.join("b.mp3").to_string_lossy().into() },
        ];
        renamed(&state, &log, true); // a.mp3 exists: c -> a; gone.mp3 does not: left alone
        assert!(manifest().contains("F\ta.mp3\tP:01\tc.mp3"), "{}", manifest());
        assert!(manifest().contains("F\tb.mp3\tP:02"), "an undo that did not happen is not noted: {}", manifest());
        renamed(&state, &log[..1], false); // a -> c again
        assert!(manifest().contains("F\tc.mp3\tP:01\tc.mp3"), "{}", manifest());
        drop(state);
        let _ = std::process::Command::new("attrib").args(["-h"]).arg(root.join(MANIFEST)).status();
        let _ = std::fs::remove_dir_all(&d);
    }
}
