//! The app's own update: a newer TidyTag-Android-<version>.apk on TidyTag's GitHub releases is
//! fetched to <cache>/update/update.apk, which MainActivity hands to Android's installer.
//! Android only installs it when it is signed with the same key as the app.

use serde::Serialize;
use std::io::{Read, Write};
use tauri::{AppHandle, Emitter, Manager};

const RELEASES: &str = "https://api.github.com/repos/tristan202/TidyTag/releases?per_page=20";
const DOWNLOADS: &str = "https://github.com/tristan202/TidyTag/releases/download/";

#[derive(Serialize, Debug, PartialEq)]
pub struct Update {
    version: String,
    url: String,
    size: u64,
}

fn numbers(v: &str) -> Vec<u32> {
    v.split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// The newest finished release with an Android APK, when it is newer than `current`.
fn pick(releases: &serde_json::Value, current: &str) -> Option<Update> {
    releases
        .as_array()?
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .flat_map(|r| r["assets"].as_array().into_iter().flatten())
        .filter_map(|a| {
            let version = a["name"].as_str()?.strip_prefix("TidyTag-Android-")?.strip_suffix(".apk")?;
            let url = a["browser_download_url"].as_str().filter(|u| u.starts_with(DOWNLOADS))?;
            Some(Update { version: version.into(), url: url.into(), size: a["size"].as_u64().unwrap_or(0) })
        })
        .max_by_key(|u| numbers(&u.version))
        .filter(|u| numbers(&u.version) > numbers(current))
}

fn client(app: &AppHandle) -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(format!("TidyTag/{}", app.package_info().version))
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())
}

fn net(e: reqwest::Error) -> String {
    if e.is_connect() || e.is_timeout() {
        return "Ingen forbindelse til %s (fejl %d). Tjek internetforbindelsen.|github.com|0".into();
    }
    e.without_url().to_string()
}

#[tauri::command]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<Update>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let r = client(&app)?.get(RELEASES).send().and_then(|r| r.error_for_status()).and_then(|r| r.bytes()).map_err(net)?;
        let json = serde_json::from_slice(&r).map_err(|e| e.to_string())?;
        Ok(pick(&json, &app.package_info().version.to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Progress arrives as `update-progress` [done, total].
#[tauri::command]
pub async fn update_download(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with(DOWNLOADS) || url.contains("..") {
        return Err("invalid address".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let err = |e: std::io::Error| e.to_string();
        let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("update");
        std::fs::create_dir_all(&dir).map_err(err)?;
        let part = dir.join("update.apk.part");
        let mut res = client(&app)?.get(&url).send().and_then(|r| r.error_for_status()).map_err(net)?;
        let total = res.content_length().unwrap_or(0);
        let mut f = std::fs::File::create(&part).map_err(err)?;
        let (mut done, mut buf) = (0u64, vec![0u8; 256 * 1024]);
        loop {
            let n = res.read(&mut buf).map_err(err)?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(err)?;
            done += n as u64;
            let _ = app.emit("update-progress", [done, total]);
        }
        drop(f);
        if total > 0 && done != total {
            return Err("the download was cut off".into());
        }
        std::fs::rename(&part, dir.join("update.apk")).map_err(err)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_newest_android_apk_only() {
        let asset = |name: &str| serde_json::json!({ "name": name, "browser_download_url": format!("{DOWNLOADS}x/{name}"), "size": 5 });
        let r = serde_json::json!([
            { "draft": true, "assets": [asset("TidyTag-Android-9.0.0.apk")] },
            { "assets": [asset("PocketServer-2.3.0.apk"), asset("TidyTag-Companion-2.3.0.apk"), asset("TidyTag-2.3.0-setup.exe")] },
            { "assets": [asset("TidyTag-Android-2.2.9.apk")] },
            { "assets": [asset("TidyTag-Android-2.2.10.apk")] },
            { "assets": [{ "name": "TidyTag-Android-8.0.0.apk", "browser_download_url": "https://example.com/a.apk", "size": 1 }] },
        ]);
        assert_eq!(pick(&r, "2.2.9").unwrap().version, "2.2.10");
        assert_eq!(pick(&r, "2.2.10"), None);
        assert_eq!(pick(&serde_json::json!({ "message": "rate limit" }), "1.0"), None);
    }
}
