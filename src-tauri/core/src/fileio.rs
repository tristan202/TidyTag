//! Writing helpers from tagutils.pas: temp file + replace, copying audio, file times.

use crate::fsl::LFile;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Name of a temporary file next to `target` (1.2's TempFileFor).
pub fn temp_file_for(target: &Path) -> PathBuf {
    let mut s = target.as_os_str().to_owned();
    s.push(".tidytag-tmp");
    PathBuf::from(s)
}

/// Replaces `target` by `temp` (same folder), as atomically as Windows allows (on a phone, an
/// atomic rename). On failure the temporary file is deleted, so the original stays as it was.
// from: ReplaceFileWith
pub fn replace_file_with(temp: &Path, target: &Path) -> Result<(), String> {
    crate::fsl::replace_file_with(temp, target)
}

/// Writes `data` to a temporary file next to `target`, then replaces `target` with it, so a
/// stop halfway never leaves a cut-off file (folder covers, "Gem som...").
pub fn write_atomic(target: &Path, data: &[u8]) -> Result<(), String> {
    let temp = temp_file_for(target);
    let r = crate::fsl::create(&temp).and_then(|mut f| f.write_all(data).map_err(|e| e.to_string()).and_then(|_| f.finish()));
    if let Err(e) = r {
        let _ = crate::fsl::delete(&temp);
        return Err(e);
    }
    replace_file_with(&temp, target)
}

/// Copies `count` bytes from `src` at `from` to `dst`.
// from: CopyStreamRange
pub fn copy_range(src: &mut LFile, dst: &mut LFile, from: u64, count: u64) -> Result<(), String> {
    // both on one phone: the phone copies, so a rewrite never sends the audio over the network
    if crate::fsl::copy_on_phone(src, dst, from as i64, count as i64)? {
        return Ok(());
    }
    src.seek(SeekFrom::Start(from)).map_err(|e| e.to_string())?;
    let copied = std::io::copy(&mut Read::by_ref(src).take(count), dst).map_err(|e| e.to_string())?;
    if copied != count {
        return Err("Kunne ikke kopiere lyddata".into());
    }
    Ok(())
}

/// Creation, access and write time of a file (1.2's TFileStamp).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileStamp {
    pub created: SystemTime,
    pub accessed: SystemTime,
    pub modified: SystemTime,
}

pub fn get_file_stamp(path: &Path) -> Option<FileStamp> {
    crate::fsl::get_stamp(path)
}

/// On a phone only the modified time can be set.
pub fn set_file_stamp(path: &Path, st: &FileStamp) {
    crate::fsl::set_stamp(path, st)
}

#[cfg(test)]
mod tests {
    #[test]
    fn write_atomic_replaces_without_leftovers() {
        let dir = std::env::temp_dir().join(format!("tidytag-atomic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("folder.jpg");
        write_atomic(&p, b"one").unwrap();
        write_atomic(&p, b"two").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"two");
        assert!(!temp_file_for(&p).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    use super::*;
    use std::time::Duration;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-fileio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn set_readonly(p: &Path, ro: bool) {
        let mut perm = std::fs::metadata(p).unwrap().permissions();
        perm.set_readonly(ro);
        std::fs::set_permissions(p, perm).unwrap();
    }

    #[test]
    fn failed_replace_removes_temp() {
        let d = dir("replace");
        let (target, temp) = (d.join("a.mp3"), temp_file_for(&d.join("a.mp3")));
        std::fs::write(&target, b"original").unwrap();
        std::fs::write(&temp, b"new").unwrap();
        set_readonly(&target, true);
        let r = replace_file_with(&temp, &target);
        assert!(r.is_err(), "{r:?}");
        assert!(!temp.exists());
        assert_eq!(std::fs::read(&target).unwrap(), b"original");
        set_readonly(&target, false);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn stamp_roundtrip() {
        let d = dir("stamp");
        let p = d.join("a.mp3");
        std::fs::write(&p, b"x").unwrap();
        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        let st = FileStamp { created: old, accessed: old, modified: old };
        set_file_stamp(&p, &st);
        std::fs::OpenOptions::new().append(true).open(&p).unwrap().write_all(b"y").unwrap();
        set_file_stamp(&p, &st);
        let got = get_file_stamp(&p).unwrap();
        assert_eq!(got.modified, old);
        assert_eq!(got.created, old);
        std::fs::remove_dir_all(d).unwrap();
    }
}

#[cfg(windows)]
const TELEFONENS_PAPIRKURV: &str = "kan ikke lægges i telefonens papirkurv (kun musik, billeder og video); den er ikke slettet";

/// No recycle bin here: nothing is deleted.
#[cfg(not(windows))]
pub fn recycle_files(files: &[PathBuf], errors: &mut Vec<String>) -> usize {
    errors.extend(files.iter().map(|f| format!("{}: kunne ikke lægges i papirkurven", f.display())));
    0
}

/// Puts each file in the recycle bin (phone files in the phone's trash), one call per file so a failure stays with its own file.
/// Returns how many went; the others are in `errors` as "<name>: <text>".
// from: RecycleFiles, TrashPhoneFiles (fileops.pas)
#[cfg(windows)]
pub fn recycle_files(files: &[PathBuf], errors: &mut Vec<String>) -> usize {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW,
    };
    let phone: Vec<PathBuf> = files.iter().filter(|f| crate::fsl::is_phone_path(f)).cloned().collect();
    let refused = crate::fsl::trash(&phone);
    for r in &refused {
        let name = r.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        errors.push(format!("{name}: {TELEFONENS_PAPIRKURV}"));
    }
    let mut n = phone.len() - refused.len();
    for f in files.iter().filter(|f| !crate::fsl::is_phone_path(f)) {
        let mut from: Vec<u16> = f.as_os_str().encode_wide().collect();
        from.extend([0, 0]);
        let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
        op.wFunc = FO_DELETE;
        op.pFrom = from.as_ptr();
        op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16;
        let ok = unsafe { SHFileOperationW(&mut op) } == 0 && op.fAnyOperationsAborted == 0 && !crate::fsl::exists_file(f);
        if ok {
            n += 1;
        } else {
            let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            errors.push(format!("{name}: kunne ikke lægges i papirkurven"));
        }
    }
    n
}
