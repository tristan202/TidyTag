//! Tauri commands and events: the only way the renderer reaches files and settings.

use base64::Engine;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use tidytag_core::dirs::{self, DirEntry};
use tidytag_core::cover::CoverResize;
use tidytag_core::model::{detect_image_mime, AudioInfo, Picture, TagField, PIC_TYPE_FRONT_COVER};
use tidytag_core::write::WriteOptions;
use tidytag_core::read::read_audio_info;
use tidytag_core::scan;
use tidytag_core::settings::{settings_path, Ini};

fn err(e: impl ToString) -> String {
    e.to_string()
}

// The settings file is read fresh for every call: TidyTag 1.2 may have changed it meanwhile.

#[tauri::command]
pub fn settings_get(section: String, key: String) -> Result<Option<String>, String> {
    Ok(Ini::load(&settings_path()).map_err(err)?.get(&section, &key).map(str::to_string))
}

#[tauri::command]
pub fn settings_set(section: String, key: String, value: String) -> Result<(), String> {
    let mut ini = Ini::load(&settings_path()).map_err(err)?;
    ini.set(&section, &key, &value);
    ini.save().map_err(err)
}

#[tauri::command]
pub fn settings_section(section: String) -> Result<Vec<[String; 2]>, String> {
    Ok(Ini::load(&settings_path()).map_err(err)?.section(&section).into_iter().map(|(k, v)| [k, v]).collect())
}

/// Erase + rewrite in one go (1.2's way of storing lists such as Favorites).
#[tauri::command]
pub fn settings_write_section(section: String, entries: Vec<[String; 2]>) -> Result<(), String> {
    let mut ini = Ini::load(&settings_path()).map_err(err)?;
    ini.erase_section(&section);
    for [k, v] in entries {
        ini.set(&section, &k, &v);
    }
    ini.save().map_err(err)
}

#[tauri::command]
pub fn settings_erase_section(section: String) -> Result<(), String> {
    settings_write_section(section, Vec::new())
}

// async: drives and folders can be slow (network), so they run off the window's thread
#[tauri::command]
pub async fn list_drives() -> Vec<DirEntry> {
    // the paired phones after the drives, as 1.2's tree
    let mut v = dirs::list_drives();
    v.extend(dirs::phone_roots());
    v
}

#[tauri::command]
pub async fn list_dirs(path: String) -> Vec<DirEntry> {
    dirs::list_dirs(Path::new(&path))
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrackDto {
    path: String,
    folder: String,
    file_name: String,
    file_size: u64,
    fields: BTreeMap<TagField, String>,
    tag_types: String,
    codec: String,
    has_cover: bool,
    duration: f64,
    bitrate: u32,
    sample_rate: u32,
    channels: u32,
    bit_depth: u32,
    supported: bool,
    error: String,
}

impl From<AudioInfo> for TrackDto {
    fn from(i: AudioInfo) -> TrackDto {
        TrackDto {
            folder: i.path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            file_name: i.path.file_name().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            path: i.path.to_string_lossy().into_owned(),
            file_size: i.file_size,
            tag_types: i.tag_types_text(),
            fields: i.fields,
            codec: i.codec,
            has_cover: i.has_cover,
            duration: i.duration,
            bitrate: i.bitrate,
            sample_rate: i.sample_rate,
            channels: i.channels,
            bit_depth: i.bit_depth,
            supported: i.supported,
            error: i.error,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ScanBatch {
    scan_id: u32,
    tracks: Vec<TrackDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ScanProgress {
    scan_id: u32,
    done: usize,
    total: usize,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ScanDone {
    scan_id: u32,
    count: usize,
    /// '' or the phone error that stopped the scan (1.2's ErrorText, shown in the status bar)
    error: String,
}

/// The cancel flag of the running scan.
#[derive(Default)]
pub struct ScanState(Mutex<Arc<AtomicBool>>);

/// Starts reading a folder on its own thread; a running scan is cancelled first.
/// Results arrive as `scan-batch`, `scan-progress` and `scan-done` events with this scanId.
#[tauri::command]
pub fn scan_start(app: AppHandle, state: State<ScanState>, path: String, subfolders: bool, scan_id: u32) {
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut cur = state.0.lock().unwrap();
        cur.store(true, Ordering::Relaxed);
        *cur = cancel.clone();
    }
    std::thread::spawn(move || {
        let (count, error) = scan::scan(
            Path::new(&path),
            subfolders,
            &cancel,
            |batch| {
                let tracks = batch.into_iter().map(TrackDto::from).collect();
                let _ = app.emit("scan-batch", ScanBatch { scan_id, tracks });
            },
            |done, total| {
                let _ = app.emit("scan-progress", ScanProgress { scan_id, done, total });
            },
        );
        let _ = app.emit("scan-done", ScanDone { scan_id, count, error });
    });
}

#[tauri::command]
pub fn scan_cancel(state: State<ScanState>) {
    state.0.lock().unwrap().store(true, Ordering::Relaxed);
}

#[derive(Serialize)]
pub struct Cover {
    pub mime: String,
    pub data: String,
}

pub(crate) fn cover(mime: &str, data: &[u8]) -> Cover {
    let mime = tidytag_core::model::safe_image_mime(mime, data);
    Cover { mime: mime.to_string(), data: base64::engine::general_purpose::STANDARD.encode(data) }
}

/// The front cover of a file, otherwise its first picture.
#[tauri::command]
pub async fn read_cover(path: String) -> Option<Cover> {
    let info = read_audio_info(Path::new(&path), true);
    let pic = info.pictures.iter().find(|p| p.pic_type == PIC_TYPE_FRONT_COVER).or(info.pictures.first())?;
    Some(cover(&pic.mime, &pic.data))
}

/// folder.jpg, folder.png, cover.jpg, cover.png, front.jpg, front.png (1.2's order).
#[tauri::command]
pub async fn folder_cover(dir: String) -> Option<Cover> {
    const NAMES: [&str; 6] = ["folder.jpg", "folder.png", "cover.jpg", "cover.png", "front.jpg", "front.png"];
    // from: FindFolderCover (FileExistsL): phone folders show their cover too
    NAMES.iter().map(|n| PathBuf::from(&dir).join(n)).find(|p| tidytag_core::fsl::exists_file(p)).and_then(|p| {
        let data = tidytag_core::fsl::read_all(&p).ok()?;
        let mime = tidytag_core::model::detect_image_mime(&data, "image/jpeg").to_string();
        Some(cover(&mime, &data))
    })
}

// ---------- writing tags ----------

#[derive(serde::Serialize, serde::Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PictureDto {
    pub pic_type: u8,
    pub mime: String,
    pub description: String,
    /// base64
    pub data: String,
}

impl PictureDto {
    pub fn from_picture(p: &Picture) -> PictureDto {
        let c = cover(&p.mime, &p.data);
        PictureDto { pic_type: p.pic_type, mime: c.mime, description: p.description.clone(), data: c.data }
    }

    /// None when the data is not base64.
    pub fn to_picture(&self) -> Option<Picture> {
        let data = base64::engine::general_purpose::STANDARD.decode(&self.data).ok()?;
        let mime = if self.mime.is_empty() { detect_image_mime(&data, "image/jpeg").to_string() } else { self.mime.clone() };
        Some(Picture { pic_type: self.pic_type, mime, description: self.description.clone(), data })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteItem {
    path: String,
    /// field key -> value ('' clears the field)
    values: BTreeMap<String, String>,
    /// a new front cover, base64
    cover: Option<String>,
    /// replaces all pictures
    #[serde(default)]
    pictures: Option<Vec<PictureDto>>,
    /// the multi editor's "remove covers"
    #[serde(default)]
    remove_covers: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct WriteProgress {
    batch_id: u32,
    done: usize,
    total: usize,
}

#[derive(Serialize, Clone)]
struct WriteError {
    file: String,
    error: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct WriteDone {
    batch_id: u32,
    saved: usize,
    failed: usize,
    skipped: usize,
    errors: Vec<WriteError>,
    tracks: Vec<TrackDto>,
    /// stopped by write_cancel before the last file
    cancelled: bool,
}

/// `.0` is set while a batch (or a single save) runs, and a second one is refused; `.1` asks
/// the running batch to stop after the current file.
#[derive(Default)]
pub struct WriteState(Arc<AtomicBool>, Arc<AtomicBool>);

/// Clears "busy" however the work ends.
pub(crate) struct Busy(Arc<AtomicBool>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl WriteState {
    pub(crate) fn claim(&self) -> Result<Busy, String> {
        if self.0.swap(true, Ordering::SeqCst) {
            return Err("busy".into());
        }
        self.1.store(false, Ordering::SeqCst);
        Ok(Busy(self.0.clone()))
    }
}

/// Stops the running batch after the file it is writing (the multi editor's Annuller).
#[tauri::command]
pub fn write_cancel(state: State<WriteState>) {
    state.1.store(true, Ordering::SeqCst);
}

/// What one file of a batch came to.
pub(crate) enum Outcome {
    Saved(AudioInfo),
    Skipped,
    Failed(String),
}

impl From<Result<AudioInfo, (String, bool)>> for Outcome {
    fn from(r: Result<AudioInfo, (String, bool)>) -> Outcome {
        match r {
            Ok(i) => Outcome::Saved(i),
            Err((_, true)) => Outcome::Skipped,
            Err((e, false)) => Outcome::Failed(e),
        }
    }
}

fn ini_true(v: &str) -> bool {
    !matches!(v.trim().to_ascii_lowercase().as_str(), "" | "0" | "false")
}

/// [Cover] MaxSide/Quality/ToJpeg (1.2's GCoverOpt).
pub(crate) fn cover_options(ini: Option<&Ini>) -> CoverResize {
    let d = CoverResize::default();
    let num = |k: &str| ini.and_then(|i| i.get("Cover", k)).and_then(|v| v.trim().parse::<i64>().ok());
    CoverResize {
        max_side: num("MaxSide").map_or(d.max_side, |v| v.clamp(1, 100_000) as u32),
        quality: num("Quality").map_or(d.quality, |v| v.clamp(1, 100) as u8),
        to_jpeg: ini.and_then(|i| i.get("Cover", "ToJpeg")).is_some_and(ini_true),
    }
}

/// The settings that change a write ([Tags] ID3Unicode, [Main] AlbumArtistRule,
/// [Editor] KeepTimestamp, [Cover] AutoResize), read fresh for every batch; defaults if the
/// file cannot be read.
pub(crate) fn write_options() -> WriteOptions {
    let ini = Ini::load(&settings_path()).ok();
    let get = |s: &str, k: &str| ini.as_ref().and_then(|i| i.get(s, k).map(str::to_string));
    let bool = |s: &str, k: &str| get(s, k).is_some_and(|v| ini_true(&v));
    WriteOptions {
        id3_always_unicode: bool("Tags", "ID3Unicode"),
        // only set by the Android app: 1 = UTF-16, 3 = UTF-8
        id3_encoding: get("Tags", "ID3Encoding").and_then(|v| v.trim().parse().ok()).filter(|v| matches!(v, 1 | 3)),
        album_artist_rule: get("Main", "AlbumArtistRule").and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(2),
        keep_timestamp: bool("Editor", "KeepTimestamp"),
        cover_resize: bool("Cover", "AutoResize").then(|| cover_options(ini.as_ref())),
    }
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Runs `work` for each item on its own thread, like 1.2's WriteFieldsBatch. Progress arrives
/// as `write-progress`, the result as `write-done` with the saved files read again.
pub(crate) fn run_batch<T: Send + 'static>(
    app: AppHandle,
    state: &WriteState,
    items: Vec<T>,
    batch_id: u32,
    path_of: fn(&T) -> &str,
    work: impl Fn(&T, &WriteOptions) -> Outcome + Send + 'static,
) -> Result<(), String> {
    let busy = state.claim()?;
    let cancel = state.1.clone();
    std::thread::spawn(move || {
        let _busy = busy;
        let opt = write_options();
        let total = items.len();
        let mut done =
            WriteDone { batch_id, saved: 0, failed: 0, skipped: 0, errors: Vec::new(), tracks: Vec::new(), cancelled: false };
        for (i, it) in items.iter().enumerate() {
            if cancel.load(Ordering::SeqCst) {
                done.cancelled = true;
                break;
            }
            let _ = app.emit("write-progress", WriteProgress { batch_id, done: i + 1, total });
            // a bug in the work must not take the whole batch down: it becomes this file's error
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(it, &opt)))
                .unwrap_or_else(|_| Outcome::Failed("internal error while writing the file".into()));
            match r {
                Outcome::Saved(info) => {
                    done.saved += 1;
                    done.tracks.push(TrackDto::from(info));
                }
                Outcome::Skipped => done.skipped += 1,
                Outcome::Failed(e) => {
                    done.failed += 1;
                    if done.errors.len() < 20 {
                        done.errors.push(WriteError { file: file_name(Path::new(path_of(it))), error: e });
                    }
                }
            }
        }
        let _ = app.emit("write-done", done);
    });
    Ok(())
}

/// Writes each item's values, cover and pictures.
#[tauri::command]
pub fn write_tags_batch(app: AppHandle, state: State<WriteState>, items: Vec<WriteItem>, batch_id: u32) -> Result<(), String> {
    run_batch(app, &state, items, batch_id, |it| &it.path, |it, opt| {
        let values = it.values.iter().filter_map(|(k, v)| TagField::from_key(k).map(|f| (f, v.clone()))).collect();
        let cover = it.cover.as_ref().and_then(|c| base64::engine::general_purpose::STANDARD.decode(c).ok());
        let pictures = if it.remove_covers {
            Some(Vec::new())
        } else {
            it.pictures.as_ref().map(|ps| ps.iter().filter_map(PictureDto::to_picture).collect())
        };
        tidytag_core::batch::update_file_tags(Path::new(&it.path), &values, cover, pictures, opt).into()
    })
}

/// 1.2's GenreList: the ID3 genres minus [HiddenGenres], plus [CustomGenres], sorted and
/// without duplicates, both case-insensitively.
/// The standard ID3 genres, for the genre list dialog.
#[tauri::command]
pub fn standard_genres() -> Vec<String> {
    tidytag_core::text::id3_genres().iter().map(|g| g.to_string()).collect()
}

#[tauri::command]
pub fn genre_list() -> Vec<String> {
    let ini = Ini::load(&settings_path()).ok();
    let values = |sec: &str| -> Vec<String> {
        ini.as_ref().map(|i| i.section(sec).into_iter().map(|(_, v)| v).collect()).unwrap_or_default()
    };
    let unquote = |s: &str| if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') { s[1..s.len() - 1].to_string() } else { s.to_string() };
    let hidden = values("HiddenGenres");
    let mut list: Vec<String> = tidytag_core::text::id3_genres()
        .iter()
        .filter(|g| !hidden.iter().any(|h| h.eq_ignore_ascii_case(g)))
        .map(|g| g.to_string())
        .collect();
    list.extend(values("CustomGenres").iter().map(|c| unquote(c).trim().to_string()).filter(|c| !c.is_empty()));
    list.sort_by_key(|g| g.to_lowercase());
    list.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    list
}
