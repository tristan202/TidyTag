//! Phone over USB (phase 9b): *Åbn mappe på telefon...* picks a folder on a phone (MTP), copies
//! it to a working copy, and the changes go back through the Windows shell. The open working
//! copy lives here; the renderer's 2-second timer asks it to send.
// from: mainform.pas (ActPhoneOpenExecute, PhoneSyncNow, PhoneRenamed, ScanFolder's FindMirrorRoot part)

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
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

/// Sends what changed while holding the working copy, so a rename or a folder change waits for
/// the sync instead of getting lost (1.2 queued them). The timer's call (not `force`) gives up
/// at once when a sync is already running.
// from: PhoneSyncNow, TPhoneMirror.Sync (FBusy)
fn sync_locked(state: &MirrorState, owner: isize, force: bool) -> Sent {
    let mut g = if force {
        state.0.lock().unwrap_or_else(|e| e.into_inner())
    } else {
        match state.0.try_lock() {
            Ok(g) => g,
            Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Sent { sent: 0, errors: Vec::new() },
        }
    };
    let Some(m) = g.as_mut() else { return Sent { sent: 0, errors: Vec::new() } };
    let (sent, errors) = sync_now(m, owner, force);
    Sent { sent, errors }
}

/// The download of ActPhoneOpenExecute: a working copy of the same folder (open now, or left
/// from before) sends what it still holds first; when that fails, nothing is emptied.
// from: ActPhoneOpenExecute
fn download_into(state: &MirrorState, owner: isize, key: &str, title: &str, local: &Path) -> Result<(), String> {
    let mut g = state.0.lock().unwrap_or_else(|e| e.into_inner());
    let errors = if g.as_ref().is_some_and(|m| same(&m.root, local)) {
        let errors = g.as_mut().map(|m| sync_now(m, owner, true).1).unwrap_or_default();
        if errors.is_empty() {
            *g = None;
        }
        errors
    } else if tidytag_core::fsl::exists_file(&local.join(MANIFEST)) {
        Mirror::load(local).map(|mut old| sync_now(&mut old, owner, true).1).unwrap_or_default()
    } else {
        Vec::new()
    };
    if !errors.is_empty() {
        // the working copy still holds changes the phone does not have: not emptied
        return Err(errors.join("
"));
    }
    with_sta(|| download_phone_folder(owner, key, title, local))
}

/// Copies the picked phone folder to its working copy and returns that folder.
#[tauri::command]
pub async fn phone_download(app: AppHandle, key: String, title: String) -> Result<String, String> {
    let owner = owner(&app);
    let local = mirror_folder_for(&title);
    let l2 = local.clone();
    tauri::async_runtime::spawn_blocking(move || download_into(&app.state::<MirrorState>(), owner, &key, &title, &l2))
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
#[tauri::command]
pub async fn mirror_sync(app: AppHandle, force: bool) -> Result<Sent, String> {
    let owner = owner(&app);
    tauri::async_runtime::spawn_blocking(move || sync_locked(&app.state::<MirrorState>(), owner, force)).await.map_err(|e| e.to_string())
}

/// After a rename or undo; waits (off the window's thread) for a running sync.
#[tauri::command]
pub async fn mirror_renamed(app: AppHandle, log: Vec<LogItem>, reverse: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || renamed(&app.state::<MirrorState>(), &log, reverse)).await.map_err(|e| e.to_string())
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

    /// A temp "phone" folder with a big file, downloaded to a working copy.
    fn phone_and_copy(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!("tidytag-usbcmd-{name}-{}", std::process::id()));
        let _ = std::process::Command::new("attrib").args(["-h", "/s"]).arg(d.join("*")).status();
        let _ = std::fs::remove_dir_all(&d);
        let phone = d.join("phone").join("Rock");
        std::fs::create_dir_all(&phone).unwrap();
        std::fs::write(phone.join("a.mp3"), b"a").unwrap();
        let copy = d.join("copy").join("Rock");
        tidytag_core::phone::usb::download_phone_folder(0, &phone.to_string_lossy(), r"Test\Rock", &copy).unwrap();
        (d, phone, copy)
    }

    /// A rename while the timer's sync is sending is not lost: the sync keeps the working copy
    /// locked, and the rename waits for it (1.2 queued renames during a sync).
    #[test]
    fn rename_during_a_sync_waits() {
        let (_d, _phone, copy) = phone_and_copy("race");
        std::fs::write(copy.join("big.mp3"), vec![1u8; 200_000_000]).unwrap(); // a long copy to the "phone"
        let state = std::sync::Arc::new(MirrorState::default());
        enter(&state, 0, &copy).unwrap();
        let s2 = state.clone();
        let t = std::thread::spawn(move || sync_locked(&s2, 0, true));
        // wait for the sync thread to take the lock (it holds it for the whole 200 MB copy)
        let t0 = std::time::Instant::now();
        while state.0.try_lock().is_ok() && t0.elapsed() < std::time::Duration::from_secs(2) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(state.0.try_lock().is_err(), "the sync holds the working copy");
        std::fs::rename(copy.join("a.mp3"), copy.join("b.mp3")).unwrap();
        renamed(&state, &[LogItem { old_name: copy.join("a.mp3").to_string_lossy().into(), new_name: copy.join("b.mp3").to_string_lossy().into() }], false);
        let sent = t.join().unwrap();
        assert!(sent.errors.is_empty(), "{:?}", sent.errors);
        let manifest = std::fs::read_to_string(copy.join(MANIFEST)).unwrap();
        assert!(manifest.contains("F\tb.mp3\t"), "the rename is noted: {manifest}");
    }

    /// Opening the same phone folder again empties the working copy: not when the old copy
    /// could not send everything (those changes would be lost).
    #[test]
    fn redownload_keeps_unsent_changes() {
        let (_d, phone, copy) = phone_and_copy("redl");
        let state = MirrorState::default();
        enter(&state, 0, &copy).unwrap();
        std::fs::rename(&phone, phone.with_file_name("away")).unwrap(); // the phone folder is gone
        std::fs::write(copy.join("new.mp3"), b"unsent").unwrap();
        let r = download_into(&state, 0, &phone.with_file_name("away").to_string_lossy(), r"Test\Rock", &copy);
        assert!(r.is_err(), "refused");
        assert!(copy.join("new.mp3").exists(), "the unsent change is kept");
    }
}
