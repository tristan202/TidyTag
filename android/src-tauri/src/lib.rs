//! TidyTag for Android: the PC app's commands on the same core, plus MP3Gain and the app's own
//! update. The screen is renderer/mobile.html.

// The PC's command files as they are; what the phone does not use is dead code here.
#[allow(dead_code)]
#[path = "../../../src-tauri/src/analysis.rs"]
mod analysis;
#[allow(dead_code)]
#[path = "../../../src-tauri/src/commands.rs"]
mod commands;
#[allow(dead_code)]
#[path = "../../../src-tauri/src/edit.rs"]
mod edit;
#[allow(dead_code)]
#[path = "../../../src-tauri/src/rename.rs"]
mod rename;
#[allow(dead_code)]
#[path = "../../../src-tauri/src/web.rs"]
mod web;
mod gain;
mod update;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::ScanState::default())
        .manage(commands::WriteState::default())
        .manage(analysis::AnalysisState::default())
        .setup(|app| {
            // the shared commands find the settings through this
            if std::env::var_os("TIDYTAG_INI").is_none() {
                std::env::set_var("TIDYTAG_INI", app.path().app_data_dir()?.join("tidytag.ini"));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings_section,
            commands::settings_set,
            commands::list_dirs,
            commands::scan_start,
            commands::scan_cancel,
            commands::read_cover,
            commands::write_tags_batch,
            commands::write_cancel,
            commands::genre_list,
            edit::read_tag,
            edit::save_tag,
            edit::folder_covers,
            edit::cover_to_tags_batch,
            edit::cover_as_folder,
            edit::resize_file_covers_batch,
            rename::plan_rename_cmd,
            rename::execute_rename_cmd,
            rename::undo_rename_cmd,
            rename::match_file_names,
            web::web_search,
            web::web_cover,
            analysis::rg_measure_batch,
            analysis::analysis_cancel,
            gain::mp3gain_applied,
            gain::mp3gain_batch,
            gain::mp3gain_undo_batch,
            update::app_version,
            update::update_check,
            update::update_download,
        ])
        .run(tauri::generate_context!())
        .expect("TidyTag could not start");
}
