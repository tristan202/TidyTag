//! Drives and subfolders for the folder tree.

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub has_children: bool,
    /// 'drive', 'folder' or 'phone' (the tree's icon)
    pub kind: &'static str,
}

/// The paired phones, after the drives in the tree (shown even when they cannot be reached:
/// the error comes when one is opened).
// from: TShellTreeView.RefreshPhones
pub fn phone_roots() -> Vec<DirEntry> {
    crate::phone::client::paired_names()
        .into_iter()
        .map(|n| DirEntry { path: format!("{}{n}", crate::fsl::PHONE_PREFIX), name: n, has_children: true, kind: "phone" })
        .collect()
}

/// Subfolders without hidden and system folders (as 1.2's tree), in name order.
pub fn list_dirs(path: &Path) -> Vec<DirEntry> {
    // a phone answers one listing per folder, as phonetree.NodeHasChildren
    let mut v: Vec<DirEntry> = crate::fsl::visible_dirs(path)
        .into_iter()
        .map(|p| DirEntry {
            name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            has_children: !crate::fsl::visible_dirs(&p).is_empty(),
            path: p.to_string_lossy().into_owned(),
            kind: "folder",
        })
        .collect();
    v.sort_by_key(|d| d.name.to_lowercase());
    v
}

/// The drives, as "C:\" with the volume label in `name` ("Lokal disk (C:)").
#[cfg(windows)]
pub fn list_drives() -> Vec<DirEntry> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    const DRIVE_REMOTE: u32 = 4;
    const DRIVE_CDROM: u32 = 5;
    let mask = unsafe { GetLogicalDrives() };
    (0..26)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| {
            let root = format!("{}:\\", (b'A' + i as u8) as char);
            let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
            // network and optical drives can take many seconds to answer (or never):
            // they are listed without asking them; their folders load when opened
            let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
            if kind == DRIVE_REMOTE || kind == DRIVE_CDROM {
                return DirEntry { name: root[..2].to_string(), path: root, has_children: true, kind: "drive" };
            }
            let mut label = [0u16; 261];
            let ok = unsafe {
                GetVolumeInformationW(wide.as_ptr(), label.as_mut_ptr(), label.len() as u32,
                    std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0)
            };
            let len = label.iter().position(|&c| c == 0).unwrap_or(0);
            let label = if ok != 0 { String::from_utf16_lossy(&label[..len]) } else { String::new() };
            let letter = &root[..2];
            DirEntry {
                name: if label.is_empty() { letter.to_string() } else { format!("{label} ({letter})") },
                has_children: ok != 0 && !crate::fsl::visible_dirs(Path::new(&root)).is_empty(),
                path: root,
                kind: "drive",
            }
        })
        .collect()
}

#[cfg(not(windows))]
pub fn list_drives() -> Vec<DirEntry> {
    vec![DirEntry { name: "/".into(), path: "/".into(), has_children: true, kind: "drive" }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_roots_from_paired() {
        let _g = crate::phone::testserver::lock();
        let d = crate::phone::testserver::scratch("roots");
        std::fs::write(d.join("phones.ini"), "[Phones]\ndev-9=Pixel|10.0.0.5|47100|tok\n").unwrap();
        crate::phone::client::set_phone_settings_file(Some(d.join("phones.ini")));
        let r = phone_roots();
        assert_eq!(r, vec![DirEntry { name: "Pixel".into(), path: r"\\TidyTag-Phone\Pixel".into(), has_children: true, kind: "phone" }]);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        assert!(list_dirs(&d).iter().all(|e| e.kind == "folder"));
        assert!(!list_dirs(&d).is_empty());
    }

    #[test]
    fn lists_visible_subfolders_in_order() {
        let d = std::env::temp_dir().join(format!("tidytag-dirs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("b").join("inner")).unwrap();
        std::fs::create_dir_all(d.join("A")).unwrap();
        std::fs::write(d.join("file.mp3"), b"").unwrap();
        let v = list_dirs(&d);
        assert_eq!(v.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["A", "b"]);
        assert_eq!(v.iter().map(|e| e.has_children).collect::<Vec<_>>(), [false, true]);
        std::fs::remove_dir_all(d).unwrap();
        assert!(list_drives().iter().any(|e| e.path == "C:\\"));
    }
}
