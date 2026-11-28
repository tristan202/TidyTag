//! Folders on phones and other devices without a drive letter (Android over USB = MTP): a
//! picked folder is copied to a local working copy ("mirror"), TidyTag works on that, and the
//! changes are sent back through the Windows shell, like Explorer's own copying. Nothing is
//! ever deleted on the phone.
// from: phonesync.pas

pub mod shell;

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const PROBE: usize = 256 * 1024;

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
