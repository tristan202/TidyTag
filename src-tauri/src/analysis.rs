//! Commands for ReplayGain and BPM/key (phase 7): measure or analyse files on a few threads,
//! with progress events and cancel. Writing the values is the window's batch writer.

use crate::commands::WriteState;
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tidytag_core::model::rg_peak_text;
use tidytag_core::musicanalysis::{analyze_file, AnalysisOptions, AnalysisResult};
use tidytag_core::replaygain::{album_values, measure_file, track_gain_text, Measure};
use tidytag_core::workbatch;

/// Set by Annuller; cleared when a batch starts.
#[derive(Default)]
pub struct AnalysisState(Arc<AtomicBool>);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    batch_id: u32,
    done: usize,
    total: usize,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RgFile {
    track_gain: String,
    track_peak: String,
    /// the measurement's error ('' = measured; no gain with no error = silence)
    error: String,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RgAlbum {
    gain: String,
    peak: String,
    /// members that could not be measured or are silent: then no album gain (RunReplayGain)
    bad: usize,
}

#[derive(Serialize)]
pub struct RgResult {
    files: Vec<RgFile>,
    albums: Vec<RgAlbum>,
}

fn file_results(ms: &[Measure]) -> Vec<RgFile> {
    ms.iter()
        .map(|m| {
            let gain = if m.error.is_empty() { track_gain_text(m) } else { String::new() };
            RgFile { track_peak: if gain.is_empty() { String::new() } else { rg_peak_text(m.peak) }, track_gain: gain, error: m.error.clone() }
        })
        .collect()
}

/// Album values per group, over the members with a track gain.
// from: RunReplayGain (album part)
fn album_results(ms: &[Measure], groups: &[usize]) -> Vec<RgAlbum> {
    let n = groups.iter().copied().max().map_or(0, |g| g + 1);
    (0..n)
        .map(|g| {
            let members: Vec<&Measure> = ms.iter().zip(groups).filter(|(_, &gr)| gr == g).map(|(m, _)| m).collect();
            let good: Vec<&Measure> = members.iter().copied().filter(|m| m.error.is_empty() && !track_gain_text(m).is_empty()).collect();
            let bad = members.len() - good.len();
            if bad > 0 || good.is_empty() {
                return RgAlbum { gain: String::new(), peak: String::new(), bad };
            }
            let (gain, peak) = album_values(&good);
            RgAlbum { gain, peak, bad }
        })
        .collect()
}

fn progress(app: &AppHandle, batch_id: u32) -> impl Fn(usize, usize) + Sync + '_ {
    move |done, total| {
        let _ = app.emit("analysis-progress", Progress { batch_id, done, total });
    }
}

/// ReplayGain measurements; `groups[i]` is file i's album group. None = cancelled.
#[tauri::command]
pub async fn rg_measure_batch(
    app: AppHandle,
    writes: State<'_, WriteState>,
    state: State<'_, AnalysisState>,
    paths: Vec<String>,
    groups: Vec<usize>,
    batch_id: u32,
) -> Result<Option<RgResult>, String> {
    let _busy = writes.claim()?;
    let cancel = state.0.clone();
    cancel.store(false, Ordering::SeqCst);
    tauri::async_runtime::spawn_blocking(move || {
        let ms = workbatch::run(&paths, &cancel, 0, progress(&app, batch_id), |p, c| measure_file(Path::new(p), c))?;
        Some(RgResult { files: file_results(&ms), albums: album_results(&ms, &groups) })
    })
    .await
    .map_err(|e| e.to_string())
}

/// BPM and key per file. None = cancelled.
#[tauri::command]
pub async fn analyze_batch(
    app: AppHandle,
    writes: State<'_, WriteState>,
    state: State<'_, AnalysisState>,
    paths: Vec<String>,
    opt: AnalysisOptions,
    batch_id: u32,
) -> Result<Option<Vec<AnalysisResult>>, String> {
    let _busy = writes.claim()?;
    let cancel = state.0.clone();
    cancel.store(false, Ordering::SeqCst);
    tauri::async_runtime::spawn_blocking(move || {
        workbatch::run(&paths, &cancel, 0, progress(&app, batch_id), |p, c| analyze_file(Path::new(p), &opt, c))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn analysis_cancel(state: State<'_, AnalysisState>) {
    state.0.store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(loudness: f64, error: &str) -> Measure {
        Measure { path: String::new(), blocks: vec![10f64.powf((loudness + 0.691) / 10.0); 10], peak: 0.5, loudness, error: error.into() }
    }

    #[test]
    fn album_over_good_members_only() {
        let ms = [m(-23.0, ""), m(-23.0, "ingen lyd"), m(-23.0, ""), m(-30.0, "")];
        let albums = album_results(&ms, &[0, 0, 0, 1]);
        assert_eq!(albums.len(), 2);
        assert_eq!(albums[0].bad, 1);
        assert_eq!(albums[0].gain, ""); // 1.2: no album gain when a member failed
        assert_eq!(albums[1].bad, 0);
        assert_eq!(albums[1].gain, "12.00 dB");
        let files = file_results(&ms);
        assert_eq!(files[1].error, "ingen lyd");
        assert_eq!(files[0].track_gain, "5.00 dB");
    }
}
