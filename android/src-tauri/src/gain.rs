//! MP3Gain commands. Measuring is the ReplayGain command.

use crate::commands::{run_batch, Outcome, WriteState};
use std::path::Path;
use tauri::{AppHandle, State};
use tidytag_core::mp3gain;
use tidytag_core::read::read_audio_info;

#[derive(serde::Deserialize)]
pub struct GainItem {
    path: String,
    /// 1.5 dB each
    steps: i32,
}

/// The steps each file has been changed by already (0 = original volume).
#[tauri::command]
pub async fn mp3gain_applied(paths: Vec<String>) -> Vec<i32> {
    paths.iter().map(|p| mp3gain::applied_steps(Path::new(p))).collect()
}

#[tauri::command]
pub fn mp3gain_batch(app: AppHandle, state: State<WriteState>, items: Vec<GainItem>, batch_id: u32) -> Result<(), String> {
    run_batch(app, &state, items, batch_id, |it| &it.path, |it, opt| match mp3gain::apply(Path::new(&it.path), it.steps, opt) {
        Ok(()) => Outcome::Saved(read_audio_info(Path::new(&it.path), false)),
        Err(e) => Outcome::Failed(e),
    })
}

#[tauri::command]
pub fn mp3gain_undo_batch(app: AppHandle, state: State<WriteState>, paths: Vec<String>, batch_id: u32) -> Result<(), String> {
    run_batch(app, &state, paths, batch_id, |p| p, |p, opt| match mp3gain::undo(Path::new(p), opt) {
        Ok(true) => Outcome::Saved(read_audio_info(Path::new(p), false)),
        Ok(false) => Outcome::Skipped,
        Err(e) => Outcome::Failed(e),
    })
}
