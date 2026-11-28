//! Commands for *Eksportér/importér tags* (phase 8): writing an export table to a file and
//! reading a CSV/TXT/XLSX table for the import. The cells are made in the renderer.

use crate::commands::file_name;
use std::path::Path;
use tidytag_core::export::{export_bytes, read_table_file, ExportFormat, Table};
use tidytag_core::fileio::write_atomic;

fn export(path: &str, format: u32, headers: Vec<String>, keys: Vec<String>, rows: Vec<Vec<String>>) -> Result<(), String> {
    // only the renderer's radio (0..4) sends this; no 1.2 text exists for it
    let fmt = ExportFormat::from_index(format).ok_or_else(|| format!("format {format}"))?;
    write_atomic(Path::new(path), &export_bytes(fmt, &headers, &keys, &rows)).map_err(|e| format!("{}: {e}", file_name(Path::new(path))))
}

fn read(path: &str) -> Result<Table, String> {
    read_table_file(Path::new(path))
}

/// Writes the export file (`format` is 1.2's radio index: CSV ;, CSV ,, TXT, HTML, XML).
// from: ButtonExportClick / ExportFiles
#[tauri::command]
pub async fn export_table(path: String, format: u32, headers: Vec<String>, keys: Vec<String>, rows: Vec<Vec<String>>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || export(&path, format, headers, keys, rows)).await.map_err(|e| e.to_string())?
}

/// The rows of a CSV/TXT/XLSX file for the import preview.
// from: ButtonBrowseClick / ReadTableFile
#[tauri::command]
pub async fn read_table(path: String) -> Result<Table, String> {
    tauri::async_runtime::spawn_blocking(move || read(&path)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_then_read_table() {
        let dir = std::env::temp_dir().join(format!("tidytag-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.csv").to_string_lossy().into_owned();
        let rows = vec![vec!["a.mp3".to_string(), "Ærø;\"x\"".to_string()]];
        export(&path, 0, vec!["Filnavn".into(), "Titel".into()], vec!["filename".into(), "title".into()], rows.clone()).unwrap();
        let t = read(&path).unwrap();
        assert_eq!(t, vec![vec!["Filnavn".to_string(), "Titel".to_string()], rows[0].clone()]);
        assert!(export(&path, 9, vec![], vec![], vec![]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
