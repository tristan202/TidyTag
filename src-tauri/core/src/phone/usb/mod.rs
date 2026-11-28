//! Folders on phones and other devices without a drive letter (Android over USB = MTP): a
//! picked folder is copied to a local working copy ("mirror"), TidyTag works on that, and the
//! changes are sent back through the Windows shell, like Explorer's own copying. Nothing is
//! ever deleted on the phone.
// from: phonesync.pas

pub mod mirror;
#[cfg(test)]
mod mirror_tests;
pub mod shell;

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const PROBE: usize = 256 * 1024;

pub const MANIFEST: &str = ".tidytag-phone.txt";
pub(crate) const MAPPEN_FINDES_IKKE: &str = "mappen findes ikke længere på telefonen (er den tilsluttet og låst op?)";
const KOPIERING_MISLYKKEDES: &str = "kopieringen mislykkedes (fejl %s)";

/// The picked folder: `picked` is a normal folder path when it has one (no working copy is
/// needed then), else ''; `key` is its shell key; `title` is shown ('Pixel 9\...\Music').
#[derive(Debug, Clone, serde::Serialize)]
pub struct Picked {
    pub picked: String,
    pub key: String,
    pub title: String,
}

/// Windows' folder picker, which can show phones. None when cancelled.
// from: PickDeviceFolder
pub fn pick_device_folder(owner: isize, caption: &str) -> Option<Picked> {
    use shell::*;
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLNONSTORAGEITEMS, FOS_PICKFOLDERS};
    item_from(THIS_PC); // COM for this thread
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let opt = d.GetOptions().ok()?;
        d.SetOptions(opt | FOS_PICKFOLDERS | FOS_ALLNONSTORAGEITEMS).ok()?;
        let _ = d.SetTitle(&HSTRING::from(caption));
        let start = item_from(THIS_PC);
        if let Some(s) = &start {
            let _ = d.SetFolder(s);
        }
        d.Show(Some(HWND(owner as *mut _))).ok()?;
        let item = d.GetResult().ok()?;
        let mut title = item_name(&item, NAME_EDITING);
        if title.is_empty() {
            title = item_name(&item, NAME_NORMAL);
        }
        // 'This PC\Pixel\...' -> 'Pixel\...'
        if let Some(s) = &start {
            let pc = format!("{}\\", item_name(s, NAME_NORMAL));
            if title.to_lowercase().starts_with(&pc.to_lowercase()) {
                title = title[pc.len()..].to_string();
            }
        }
        Some(Picked { picked: item_name(&item, NAME_PATH), key: item_key(&item), title })
    }
}

/// Audio, pictures, playlists, lyrics and cue sheets; a name without an extension may just hide
/// it (Explorer setting).
// from: WantedOnDownload
pub fn wanted_on_download(name: &str) -> bool {
    let p = Path::new(name);
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    ext.is_empty() || crate::read::is_audio_file(p) || ["jpg", "jpeg", "png", "m3u", "m3u8", "lrc", "cue"].contains(&ext.as_str())
}

/// Where working copies live: <settings dir>\Phone\<title>.
// from: MirrorFolderFor
pub fn mirror_folder_for(title: &str) -> std::path::PathBuf {
    let name: String = title.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let settings = crate::settings::settings_path();
    settings.parent().unwrap_or(Path::new(".")).join("Phone").join(name)
}

/// The working copy that `dir` lies in. A Companion phone folder is never one (asking Windows
/// would be a slow network lookup).
// from: FindMirrorRoot
pub fn find_mirror_root(dir: &Path) -> Option<std::path::PathBuf> {
    if crate::fsl::is_phone_path(dir) {
        return None;
    }
    let mut d = Some(dir);
    while let Some(x) = d {
        if crate::fsl::exists_file(&x.join(MANIFEST)) {
            return Some(x.to_path_buf());
        }
        d = x.parent();
    }
    None
}

/// A file's attributes back to normal (the manifest is hidden; Windows refuses to overwrite a
/// hidden file with a new one) or to hidden.
pub(crate) fn set_hidden(p: &Path, hidden: bool) {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL};
    let a = if hidden { FILE_ATTRIBUTE_HIDDEN } else { FILE_ATTRIBUTE_NORMAL };
    let _ = unsafe { SetFileAttributesW(&HSTRING::from(p.as_os_str()), a) };
}

/// A folder the download may empty: it has a name of its own (never a drive root, a share, or
/// an empty path, which would be all of Phone\ with other working copies).
pub fn is_working_copy_folder(p: &Path) -> bool {
    p.file_name().is_some_and(|n| !n.is_empty()) && p.parent().is_some_and(|q| !q.as_os_str().is_empty())
}

// from: DeleteTree
fn delete_tree(dir: &Path) {
    for e in crate::fsl::list_dir(dir).unwrap_or_default() {
        let p = dir.join(&e.name);
        if e.is_dir {
            delete_tree(&p);
        } else {
            set_hidden(&p, false);
            let _ = crate::fsl::delete(&p);
        }
    }
    let _ = crate::fsl::remove_dir(dir);
}

/// Copies the phone folder to `local_root` (emptied first) and writes the manifest.
// from: DownloadPhoneFolder
pub fn download_phone_folder(owner: isize, key: &str, title: &str, local_root: &Path) -> Result<(), String> {
    use shell::*;
    if !is_working_copy_folder(local_root) {
        return Err(format!("{KOPIERING_MISLYKKEDES}|{}", local_root.display()));
    }
    let root = item_from(key).ok_or(MAPPEN_FINDES_IKKE)?;
    if crate::fsl::exists_dir(local_root) {
        delete_tree(local_root);
    }
    crate::fsl::create_dir_all(local_root)?;
    let flags = FOF_NOCONFIRMATION | FOF_NOCONFIRMMKDIR | if owner == 0 { FOF_SILENT_UI } else { 0 };
    let mut op = Op::new(owner, flags).ok_or_else(|| format!("{KOPIERING_MISLYKKEDES}|CoCreateInstance"))?;
    let local_name = local_root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut lines = vec![format!("R\t{key}\t{}\t{title}\t{local_name}", item_name(&root, NAME_NORMAL))];
    let mut pending: Vec<(String, String)> = Vec::new(); // source key, rel dir
    // queues the copies of one folder's wanted files and walks its subfolders
    fn walk(folder: &windows::Win32::UI::Shell::IShellItem, rel_dir: &str, local_root: &Path, op: &mut Op, lines: &mut Vec<String>, pending: &mut Vec<(String, String)>) {
        let dir = local_root.join(rel_dir);
        let _ = crate::fsl::create_dir_all(&dir);
        lines.push(format!("D\t{rel_dir}\t{}\t{rel_dir}", item_key(folder)));
        let dest = item_from(dir.to_string_lossy().trim_end_matches('\\'));
        for c in children(folder) {
            let name = item_name(&c, NAME_NORMAL);
            if name.is_empty() || name.starts_with('.') {
                continue; // .thumbnails and the like
            }
            if is_folder(&c) {
                walk(&c, &format!("{rel_dir}{name}\\"), local_root, op, lines, pending);
            } else if wanted_on_download(&name) {
                if let Some(d) = &dest {
                    op.copy_to(&c, d);
                    pending.push((item_key(&c), rel_dir.to_string()));
                }
            }
        }
    }
    walk(&root, "", local_root, &mut op, &mut lines, &mut pending);
    if !pending.is_empty() {
        let r = op.perform();
        if r.hr < 0 {
            return Err(format!("{KOPIERING_MISLYKKEDES}|{:08X}", r.hr as u32));
        }
        // the files that arrived, with their state as it is now
        for (src, rel_dir) in pending {
            let Some(local) = r.created.get(&src).filter(|k| !k.starts_with("P:")).map(std::path::PathBuf::from) else { continue };
            if !crate::fsl::exists_file(&local) {
                continue;
            }
            let rel = format!("{rel_dir}{}", local.file_name().unwrap_or_default().to_string_lossy());
            lines.push(format!("F\t{rel}\t{src}\t{rel}\t{}\t{}", file_stamp(&local), file_fingerprint(&local)));
        }
    }
    mirror::write_manifest(local_root, &lines)
}

/// "size/LastWriteTime/ChangeTime" of a local file ('' when it cannot be opened). ChangeTime
/// moves on every write, also when "keep file date" puts the write time back.
// from: FileStamp
pub fn file_stamp(path: &Path) -> String {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FileBasicInfo, GetFileInformationByHandleEx, GetFileSizeEx, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE,
        FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    unsafe {
        let Ok(h) = CreateFileW(&HSTRING::from(path.as_os_str()), 0, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, None)
        else {
            return String::new();
        };
        let mut info = FILE_BASIC_INFO::default();
        let ok = GetFileInformationByHandleEx(h, FileBasicInfo, &mut info as *mut _ as *mut _, std::mem::size_of::<FILE_BASIC_INFO>() as u32).is_ok();
        let mut size = 0i64;
        if GetFileSizeEx(h, &mut size).is_err() {
            size = -1;
        }
        let _ = CloseHandle(h);
        if !ok {
            return String::new();
        }
        format!("{size}/{}/{}", info.LastWriteTime, info.ChangeTime)
    }
}

/// FNV-1a 64 over the first and last 256 KiB (where the tags live) and the size; 0 when the
/// file cannot be read.
// from: FileFingerprint
pub fn file_fingerprint(path: &Path) -> u64 {
    let mut h: u64 = 14695981039346656037;
    let mix = |h: &mut u64, b: &[u8]| {
        for &x in b {
            *h = (*h ^ x as u64).wrapping_mul(1099511628211);
        }
    };
    let Ok(mut f) = crate::fsl::open_read(path) else { return 0 };
    let size = f.len().max(0) as u64;
    let mut buf = vec![0u8; PROBE];
    let n = read_full(&mut f, &mut buf);
    mix(&mut h, &buf[..n]);
    if size > PROBE as u64 {
        let _ = f.seek(SeekFrom::Start((size - PROBE as u64).max(PROBE as u64)));
        let n = read_full(&mut f, &mut buf);
        mix(&mut h, &buf[..n]);
    }
    mix(&mut h, &size.to_le_bytes());
    h
}

fn read_full(f: &mut impl Read, buf: &mut [u8]) -> usize {
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) | Err(_) => break,
            Ok(k) => n += k,
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-usb1-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn stamp_moves_on_write_even_with_kept_date() {
        let d = dir("stamp");
        let f = d.join("a.mp3");
        std::fs::write(&f, b"one").unwrap();
        let old = std::fs::metadata(&f).unwrap().modified().unwrap();
        let s1 = file_stamp(&f);
        assert!(s1.starts_with("3/"), "{s1}");
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(&f, b"two").unwrap();
        std::fs::File::options().write(true).open(&f).unwrap().set_modified(old).unwrap();
        assert_ne!(file_stamp(&f), s1, "ChangeTime moved");
        assert_eq!(file_stamp(&d.join("none")), "");
    }

    #[test]
    fn fingerprint_reads_head_tail_size() {
        let d = dir("fp");
        let mut a = vec![7u8; 600_000];
        std::fs::write(d.join("a"), &a).unwrap();
        a[300_000] = 9; // the middle is not read
        std::fs::write(d.join("b"), &a).unwrap();
        assert_eq!(file_fingerprint(&d.join("a")), file_fingerprint(&d.join("b")));
        let last = a.len() - 1;
        a[last] = 1;
        std::fs::write(d.join("c"), &a).unwrap();
        assert_ne!(file_fingerprint(&d.join("a")), file_fingerprint(&d.join("c")));
        std::fs::write(d.join("e"), b"").unwrap();
        let mut h: u64 = 14695981039346656037;
        for _ in 0..8 {
            h = (h ^ 0).wrapping_mul(1099511628211);
        }
        assert_eq!(file_fingerprint(&d.join("e")), h);
        assert_eq!(file_fingerprint(&d.join("missing")), 0);
    }
}
