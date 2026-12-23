//! One way to open and change files, for local paths and for files on a phone running TidyTag
//! Companion. Phone paths look like network paths, `\\TidyTag-Phone\<phone>\Music\a.mp3`, so
//! the path functions keep working; everything else goes to the phone over the network.
//! Local paths behave exactly as std::fs. Never call std::fs on a phone path: Windows would
//! look up \\TidyTag-Phone on the network.
// from: filelayer.pas

use crate::phone::client::{phone_by_name, Phone, PhoneEntry};
use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const PHONE_PREFIX: &str = r"\\TidyTag-Phone\";
const TELEFON_IKKE_FUNDET: &str = "Telefonen \"%s\" er ikke parret eller kan ikke nås. Start Pocket Server på telefonen.";
const KUN_LAESNING: &str = "Filen er åbnet kun til læsning";
const BLOCK: i64 = 65536;
const FLUSH_AT: usize = 1024 * 1024;
const PEEK_HEAD: usize = 65536;
const PEEK_TAIL: usize = 8192;
const PEEK_BATCH: usize = 100;
/// a prefetched file this new is read without asking the phone for its size and date again
const PEEK_FRESH: std::time::Duration = std::time::Duration::from_secs(10);
const FORBIDDEN: &str = "\\:*?\"<>|";
const TEMP_EXT: &str = ".tidytag-tmp";

/// What is known of a phone file's bytes: from a prefetch, or left by the last stream on it.
struct PeekEntry {
    size: i64,
    /// i64::MIN after TidyTag's own write (the phone's new date is not known)
    mtime: i64,
    head: Vec<u8>,
    tail: Vec<u8>,
    /// when the phone last confirmed the file
    at: Instant,
}

static PHONES: Mutex<Option<HashMap<String, Arc<Phone>>>> = Mutex::new(None);
static PEEKS: Mutex<Option<HashMap<String, PeekEntry>>> = Mutex::new(None);
/// counts changes to phone files: what was read before one is not kept
static CHANGES: AtomicU64 = AtomicU64::new(0);

fn key(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

// from: IsPhonePath
pub fn is_phone_path(p: &Path) -> bool {
    let s = p.to_string_lossy();
    s.len() >= PHONE_PREFIX.len() && s.is_char_boundary(PHONE_PREFIX.len()) && s[..PHONE_PREFIX.len()].eq_ignore_ascii_case(PHONE_PREFIX)
        || s.eq_ignore_ascii_case(&PHONE_PREFIX[..PHONE_PREFIX.len() - 1])
}

/// Characters Windows forbids become U+F000 + code in TidyTag paths (as WSL does).
// from: PhoneToLocalName
pub fn phone_to_local_name(name: &str) -> String {
    name.chars().map(|c| if FORBIDDEN.contains(c) { char::from_u32(0xF000 + c as u32).unwrap() } else { c }).collect()
}

// from: LocalToPhoneName
pub fn local_to_phone_name(name: &str) -> String {
    name.chars()
        .map(|c| match c as u32 {
            v @ 0xF000..=0xF07F if FORBIDDEN.contains(char::from_u32(v - 0xF000).unwrap()) => char::from_u32(v - 0xF000).unwrap(),
            _ => c,
        })
        .collect()
}

/// `\\TidyTag-Phone\Pixel\Music\a.mp3` -> ("Pixel", "Music/a.mp3")
// from: SplitPhonePath
pub fn split_phone_path(p: &Path) -> (String, String) {
    let s = p.to_string_lossy();
    let rest = s.get(PHONE_PREFIX.len()..).unwrap_or("").trim_end_matches('\\');
    match rest.split_once('\\') {
        None => (rest.to_string(), String::new()),
        Some((name, rel)) => (name.to_string(), rel.split('\\').map(local_to_phone_name).collect::<Vec<_>>().join("/")),
    }
}

fn rel_of(p: &Path) -> String {
    split_phone_path(p).1
}

/// The connected phone for a phone path.
// from: PhoneForPath
pub fn phone_for_path(p: &Path) -> Result<Arc<Phone>, String> {
    let (name, _) = split_phone_path(p);
    let mut g = PHONES.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(ph) = map.get(&name.to_lowercase()) {
        return Ok(ph.clone());
    }
    let ph = Arc::new(phone_by_name(&name).ok_or_else(|| format!("{TELEFON_IKKE_FUNDET}|{name}"))?);
    map.insert(name.to_lowercase(), ph.clone());
    Ok(ph)
}

/// Forgets connections (after pairing changes or a lost phone).
// from: ResetPhones
pub fn reset_phones() {
    *PHONES.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *PEEKS.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn forget_peek(p: &Path) {
    if let Some(m) = PEEKS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(&key(p));
    }
}

fn take_peek(p: &Path) -> Option<PeekEntry> {
    PEEKS.lock().unwrap_or_else(|e| e.into_inner()).as_mut()?.remove(&key(p))
}

fn put_peek(p: &Path, e: PeekEntry) {
    PEEKS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key(p), e);
}

/// A phone file changes: nothing read of it before is kept.
fn changing(p: &Path) {
    CHANGES.fetch_add(1, Ordering::SeqCst);
    forget_peek(p);
}

fn ioerr(e: String) -> io::Error {
    io::Error::other(e)
}

/// A phone file opened by TidyTag: reads come from the prefetched head/tail or one block window,
/// writes are collected and sent as ranges.
// from: TPhoneStream
pub struct PhoneStream {
    phone: Arc<Phone>,
    path: PathBuf,
    rel: String,
    pos: i64,
    size: i64,
    writable: bool,
    head: Vec<u8>,
    tail: Vec<u8>,
    tail_start: i64,
    win: Vec<u8>,
    win_start: i64,
    pending: Vec<(i64, Vec<u8>)>,
    pending_bytes: usize,
    // an in-place save that needs more than one request goes to a copy that replaces the
    // original at the end, so a lost connection never leaves a half-written file
    in_place: bool,
    shadow: bool,
    target: String,
    orig_size: i64,
    finished: bool,
    mtime: i64,
    /// when the phone last confirmed what this stream knows of the file
    verified: Instant,
    /// CHANGES when it was opened
    changes: u64,
}

impl PhoneStream {
    fn open(path: &Path, writable: bool, create: bool) -> Result<PhoneStream, String> {
        let phone = phone_for_path(path)?;
        let rel = rel_of(path);
        let mut s = PhoneStream {
            phone,
            path: path.to_path_buf(),
            rel: rel.clone(),
            pos: 0,
            size: 0,
            writable,
            head: Vec::new(),
            tail: Vec::new(),
            tail_start: 0,
            win: Vec::new(),
            win_start: 0,
            pending: Vec::new(),
            pending_bytes: 0,
            in_place: false,
            shadow: false,
            target: rel.clone(),
            orig_size: 0,
            finished: false,
            mtime: i64::MIN,
            verified: Instant::now(),
            changes: 0,
        };
        // what prefetch_tags or the last stream on the file knew (taken: none other uses it)
        let peek = if create { None } else { take_peek(path) };
        if writable {
            changing(path);
        }
        s.changes = CHANGES.load(Ordering::SeqCst);
        if create {
            s.phone.create_file(&rel)?;
        } else {
            // confirmed moments ago it is taken as it is (a scan or a save then needs no
            // request per open); older, only if the file has not changed on the phone since
            let fresh = peek.as_ref().is_some_and(|p| p.at.elapsed() < PEEK_FRESH);
            // a write always asks: where it lands must be the file as it is now
            let (size, mtime) = match &peek {
                Some(p) if fresh && !writable => {
                    s.verified = p.at;
                    (p.size, p.mtime)
                }
                _ => {
                    let e = s.phone.stat(&rel)?.filter(|e| !e.is_dir).ok_or_else(|| format!("Unable to open file \"{}\"", path.display()))?;
                    (e.size, e.mtime)
                }
            };
            s.size = size;
            s.orig_size = size;
            s.mtime = if writable { i64::MIN } else { mtime };
            s.in_place = writable;
            if let Some(p) = peek {
                // after TidyTag's own write moments ago the date is unknown: the size must do
                let ours = fresh && p.mtime == i64::MIN;
                if p.size == size && (p.mtime == mtime || ours) {
                    s.tail_start = s.size - p.tail.len() as i64;
                    s.head = p.head;
                    s.tail = p.tail;
                }
            }
        }
        Ok(s)
    }

    /// A write is copied into what is cached of the file, so the cache stays the file as it is.
    fn patch(&mut self, at: i64, data: &[u8]) {
        let end = at + data.len() as i64;
        if end > self.size {
            // the file grows: the cached end is no longer its end
            self.tail.clear();
            self.win.clear();
        }
        for (start, buf) in [(0, &mut self.head), (self.tail_start, &mut self.tail), (self.win_start, &mut self.win)] {
            let (a, b) = (at.max(start), end.min(start + buf.len() as i64));
            if a < b {
                buf[(a - start) as usize..(b - start) as usize].copy_from_slice(&data[(a - at) as usize..(b - at) as usize]);
            }
        }
    }

    fn drop_caches(&mut self) {
        self.head.clear();
        self.tail.clear();
        self.win.clear();
    }

    // from: TPhoneStream.Shadow
    fn shadow(&mut self) -> Result<(), String> {
        if !self.in_place || self.shadow {
            return Ok(());
        }
        let tmp = format!("{}{TEMP_EXT}", self.target);
        self.phone.create_file(&tmp)?;
        if self.orig_size > 0 {
            self.phone.copy_range(&self.target, 0, self.orig_size, &tmp, 0)?;
        }
        self.rel = tmp;
        self.shadow = true;
        Ok(())
    }

    // from: TPhoneStream.Flush
    fn flush_pending(&mut self, last: bool) -> Result<(), String> {
        if self.pending.is_empty() {
            return Ok(());
        }
        // only the last flush of a single range can safely go straight into the original
        if !(last && self.pending.len() == 1) {
            self.shadow()?;
        }
        for (off, data) in std::mem::take(&mut self.pending) {
            self.phone.write(&self.rel, off, &data)?;
        }
        self.pending_bytes = 0;
        Ok(())
    }

    // from: TPhoneStream.SetSize
    fn set_len(&mut self, n: i64) -> Result<(), String> {
        if !self.writable {
            return Err(KUN_LAESNING.into());
        }
        self.flush_pending(false)?;
        self.shadow()?;
        self.phone.truncate(&self.rel, n)?;
        self.size = n;
        self.drop_caches();
        Ok(())
    }

    // from: TPhoneStream.Destroy
    fn finish(&mut self) -> Result<(), String> {
        if self.finished {
            return Ok(());
        }
        self.finished = true;
        let r = self.flush_pending(true).and_then(|_| if self.shadow { self.phone.rename(&self.rel, &self.target, true) } else { Ok(()) });
        // what this stream knows is left for the next open; a reader's only when nothing on
        // the phone changed since it was opened
        let current = self.changes == CHANGES.load(Ordering::SeqCst);
        if self.writable {
            changing(&self.path);
        }
        if r.is_ok() && (self.writable || current) && !(self.head.is_empty() && self.tail.is_empty()) {
            let e = PeekEntry {
                size: self.size,
                mtime: self.mtime,
                head: std::mem::take(&mut self.head),
                tail: std::mem::take(&mut self.tail),
                at: self.verified,
            };
            put_peek(&self.path, e);
        }
        r
    }

    // from: TPhoneStream.CopyRangeFrom
    fn copy_range_from(&mut self, src: &mut PhoneStream, from: i64, count: i64) -> Result<(), String> {
        self.flush_pending(false)?;
        src.flush_pending(false)?;
        self.shadow()?;
        self.phone.copy_range(&src.rel, from, count, &self.rel, self.pos)?;
        self.pos += count;
        self.size = self.size.max(self.pos);
        self.drop_caches();
        Ok(())
    }
}

impl Read for PhoneStream {
    // from: TPhoneStream.Read
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if !self.pending.is_empty() {
            self.flush_pending(false).map_err(ioerr)?;
        }
        if buf.is_empty() || self.pos >= self.size {
            return Ok(0);
        }
        let mut n = (buf.len() as i64).min(self.size - self.pos);
        let mut done = 0usize;
        while n > 0 {
            let take;
            if self.pos < self.head.len() as i64 {
                take = (self.head.len() as i64 - self.pos).min(n);
                buf[done..done + take as usize].copy_from_slice(&self.head[self.pos as usize..(self.pos + take) as usize]);
            } else if !self.tail.is_empty() && self.pos >= self.tail_start {
                take = (self.size - self.pos).min(n);
                let o = (self.pos - self.tail_start) as usize;
                buf[done..done + take as usize].copy_from_slice(&self.tail[o..o + take as usize]);
            } else if !self.win.is_empty() && self.pos >= self.win_start && self.pos < self.win_start + self.win.len() as i64 {
                take = (self.win_start + self.win.len() as i64 - self.pos).min(n);
                let o = (self.pos - self.win_start) as usize;
                buf[done..done + take as usize].copy_from_slice(&self.win[o..o + take as usize]);
            } else {
                // one request for everything still needed, in whole blocks
                let start = self.pos - self.pos % BLOCK;
                let mut len = (self.pos + n - start + BLOCK - 1) / BLOCK * BLOCK;
                if start + len > self.size {
                    len = self.size - start;
                }
                self.win = self.phone.read(&self.rel, start, len as usize).map_err(ioerr)?;
                self.win_start = start;
                // nothing (more) at pos: the file shrank on the phone since it was opened
                if self.win_start + self.win.len() as i64 <= self.pos {
                    break;
                }
                // the file's start and end are kept apart: tag readers come back to them
                if start == 0 && self.head.is_empty() {
                    self.head = std::mem::take(&mut self.win);
                } else if start + len == self.size && self.tail.is_empty() {
                    self.tail = std::mem::take(&mut self.win);
                    self.tail_start = start;
                }
                continue;
            }
            self.pos += take;
            done += take as usize;
            n -= take;
        }
        Ok(done)
    }
}

impl Write for PhoneStream {
    // from: TPhoneStream.Write
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if !self.writable {
            return Err(ioerr(KUN_LAESNING.into()));
        }
        if buf.is_empty() {
            return Ok(0);
        }
        self.patch(self.pos, buf);
        match self.pending.last_mut() {
            Some((off, d)) if *off + d.len() as i64 == self.pos => d.extend_from_slice(buf),
            _ => self.pending.push((self.pos, buf.to_vec())),
        }
        self.pos += buf.len() as i64;
        self.size = self.size.max(self.pos);
        self.pending_bytes += buf.len();
        if self.pending_bytes >= FLUSH_AT {
            self.flush_pending(false).map_err(ioerr)?;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(()) // sent at the 1 MiB mark and in finish(), as 1.2
    }
}

impl Seek for PhoneStream {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.pos = match pos {
            SeekFrom::Start(o) => o as i64,
            SeekFrom::Current(o) => self.pos + o,
            SeekFrom::End(o) => self.size + o,
        };
        Ok(self.pos as u64)
    }
}

impl Drop for PhoneStream {
    fn drop(&mut self) {
        let _ = self.finish(); // writers call finish() themselves to see the error
    }
}

/// A file on the PC or on a phone.
pub enum LFile {
    Local(std::fs::File),
    Phone(Box<PhoneStream>),
}

impl LFile {
    pub fn len(&self) -> i64 {
        match self {
            LFile::Local(f) => f.metadata().map(|m| m.len() as i64).unwrap_or(0),
            LFile::Phone(s) => s.size,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn set_len(&mut self, n: u64) -> io::Result<()> {
        match self {
            LFile::Local(f) => f.set_len(n),
            LFile::Phone(s) => s.set_len(n as i64).map_err(ioerr),
        }
    }
    /// Sends what is left and puts a shadow copy in place; a writer must call it to see errors.
    pub fn finish(&mut self) -> Result<(), String> {
        match self {
            LFile::Local(_) => Ok(()),
            LFile::Phone(s) => s.finish(),
        }
    }
}

impl Read for LFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            LFile::Local(f) => f.read(buf),
            LFile::Phone(s) => s.read(buf),
        }
    }
}
impl Write for LFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            LFile::Local(f) => f.write(buf),
            LFile::Phone(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            LFile::Local(f) => f.flush(),
            LFile::Phone(s) => s.flush(),
        }
    }
}
impl Seek for LFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            LFile::Local(f) => f.seek(pos),
            LFile::Phone(s) => s.seek(pos),
        }
    }
}

// the callers' own texts add the file name, as before the layer
fn local_err(_p: &Path, e: io::Error) -> String {
    e.to_string()
}

pub fn open_read(p: &Path) -> Result<LFile, String> {
    if is_phone_path(p) {
        return PhoneStream::open(p, false, false).map(|s| LFile::Phone(Box::new(s)));
    }
    std::fs::File::open(p).map(LFile::Local).map_err(|e| local_err(p, e))
}

pub fn open_rw(p: &Path) -> Result<LFile, String> {
    if is_phone_path(p) {
        return PhoneStream::open(p, true, false).map(|s| LFile::Phone(Box::new(s)));
    }
    std::fs::File::options().read(true).write(true).open(p).map(LFile::Local).map_err(|e| local_err(p, e))
}

/// Creates (or empties) the file, for reading and writing.
pub fn create(p: &Path) -> Result<LFile, String> {
    if is_phone_path(p) {
        return PhoneStream::open(p, true, true).map(|s| LFile::Phone(Box::new(s)));
    }
    std::fs::File::options().read(true).write(true).create(true).truncate(true).open(p).map(LFile::Local).map_err(|e| local_err(p, e))
}

fn phone_stat(p: &Path) -> Option<PhoneEntry> {
    phone_for_path(p).ok()?.stat(&rel_of(p)).ok()?
}

// from: FileExistsL
pub fn exists_file(p: &Path) -> bool {
    if is_phone_path(p) {
        return phone_stat(p).is_some_and(|e| !e.is_dir);
    }
    p.is_file()
}

/// A file or a folder.
pub fn exists(p: &Path) -> bool {
    if is_phone_path(p) {
        return phone_stat(p).is_some();
    }
    p.exists()
}

/// A copy of `src` (a phone file copies on the phone). Fails if `dst` exists.
// from: PhoneCopyOrMove (the copy part)
pub fn copy_file(src: &Path, dst: &Path) -> Result<(), String> {
    if exists(dst) {
        return Err("exists".into());
    }
    if !is_phone_path(src) && !is_phone_path(dst) {
        return std::fs::copy(src, dst).map(drop).map_err(|e| local_err(src, e));
    }
    let mut s = open_read(src)?;
    let mut d = create(dst)?;
    let n = s.len();
    crate::fileio::copy_range(&mut s, &mut d, 0, n as u64)?;
    d.finish()
}

#[cfg(windows)]
fn hidden_or_system(_name: &std::ffi::OsStr, m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    m.file_attributes() & (HIDDEN | SYSTEM) != 0
}

#[cfg(not(windows))]
fn hidden_or_system(name: &std::ffi::OsStr, _m: &std::fs::Metadata) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}

/// Subfolders for the tree: locally without hidden and system folders (as 1.2's tree); on a
/// phone every folder.
pub fn visible_dirs(p: &Path) -> Vec<PathBuf> {
    if is_phone_path(p) {
        return list_dir(p).unwrap_or_default().into_iter().filter(|e| e.is_dir).map(|e| p.join(e.name)).collect();
    }
    std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.metadata().map(|m| m.is_dir() && !hidden_or_system(&e.file_name(), &m)).unwrap_or(false))
        .map(|e| e.path())
        .collect()
}

/// The whole file (a cover, a picture, a text file) from the PC or a phone.
pub fn read_all(p: &Path) -> Result<Vec<u8>, String> {
    let mut f = open_read(p)?;
    let mut out = Vec::with_capacity(f.len().max(0) as usize);
    f.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

// from: DirectoryExistsL
pub fn exists_dir(p: &Path) -> bool {
    if is_phone_path(p) {
        return phone_stat(p).is_some_and(|e| e.is_dir);
    }
    p.is_dir()
}

/// Not between the PC and a phone, nor between two phones.
// from: RenameFileL
pub fn rename(old: &Path, new: &Path) -> Result<(), String> {
    match (is_phone_path(old), is_phone_path(new)) {
        (false, false) => std::fs::rename(old, new).map_err(|e| local_err(old, e)),
        (true, true) => {
            let ph = phone_for_path(old)?;
            if !Arc::ptr_eq(&ph, &phone_for_path(new)?) {
                return Err("rename between two phones".into());
            }
            let known = take_peek(old);
            changing(old);
            changing(new);
            ph.rename(&rel_of(old), &rel_of(new), false)?;
            if let Some(e) = known {
                put_peek(new, e);
            }
            Ok(())
        }
        _ => Err("rename between the PC and a phone".into()),
    }
}

/// A real delete locally; on a phone only TidyTag's own temporary files are "deleted" (the
/// app removes them at the next listing), anything else goes to the trash.
// from: DeleteFileL
pub fn delete(p: &Path) -> Result<(), String> {
    if !is_phone_path(p) {
        return std::fs::remove_file(p).map_err(|e| local_err(p, e));
    }
    if p.to_string_lossy().to_lowercase().ends_with(TEMP_EXT) {
        return Ok(());
    }
    if trash(&[p.to_path_buf()]).is_empty() { Ok(()) } else { Err(format!("{}: trash refused", p.display())) }
}

/// Phone files to Android's trash; returns the paths that were not trashed (refused files,
/// and every local path: those go to the Recycle Bin through fileops).
// from: TrashFiles
pub fn trash(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in paths {
        if !is_phone_path(p) {
            out.push(p.clone());
            continue;
        }
        match phone_for_path(p).and_then(|ph| ph.trash(&[rel_of(p)])) {
            Ok(refused) if refused.is_empty() => changing(p),
            _ => out.push(p.clone()),
        }
    }
    out
}

// from: ForceDirectoriesL
pub fn create_dir_all(p: &Path) -> Result<(), String> {
    if !is_phone_path(p) {
        return std::fs::create_dir_all(p).map_err(|e| local_err(p, e));
    }
    phone_for_path(p)?.mkdir(&rel_of(p))
}

/// Removes an empty folder.
// from: RemoveDirL
pub fn remove_dir(p: &Path) -> Result<(), String> {
    if !is_phone_path(p) {
        return std::fs::remove_dir(p).map_err(|e| local_err(p, e));
    }
    phone_for_path(p)?.rmdir(&rel_of(p))
}

/// The folder's entries; phone names come mapped to Windows-safe names.
// from: ListDirL
pub fn list_dir(p: &Path) -> Result<Vec<PhoneEntry>, String> {
    if is_phone_path(p) {
        let mut l = phone_for_path(p)?.list(&rel_of(p))?;
        for e in &mut l {
            e.name = phone_to_local_name(&e.name);
        }
        return Ok(l);
    }
    let rd = std::fs::read_dir(p).map_err(|e| local_err(p, e))?;
    Ok(rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let mtime = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
            Some(PhoneEntry { name: e.file_name().to_string_lossy().into_owned(), is_dir: m.is_dir(), size: m.len() as i64, mtime })
        })
        .collect())
}

/// Fetches the start and end of many phone files in one request, for reading their tags.
// from: PrefetchTags
/// A phone that does not answer is an error (the scan stops, as 1.2's EPhoneError).
pub fn prefetch_tags(files: &[PathBuf]) -> Result<(), String> {
    let mut batch: Vec<&PathBuf> = Vec::new();
    let mut cur: Option<Arc<Phone>> = None;
    let fetch = |ph: &Arc<Phone>, batch: &[&PathBuf]| {
        let rels: Vec<String> = batch.iter().map(|p| rel_of(p)).collect();
        let changes = CHANGES.load(Ordering::SeqCst);
        let r = ph.peek(&rels, PEEK_HEAD, PEEK_TAIL)?;
        let mut g = PEEKS.lock().unwrap_or_else(|e| e.into_inner());
        let map = g.get_or_insert_with(HashMap::new);
        if changes != CHANGES.load(Ordering::SeqCst) {
            return Ok(()); // fetched while a phone file changed: maybe the old bytes
        }
        for pk in r {
            if let Some(i) = rels.iter().position(|x| *x == pk.path) {
                map.insert(key(batch[i]), PeekEntry { size: pk.size, mtime: pk.mtime, head: pk.head, tail: pk.tail, at: Instant::now() });
            }
        }
        Ok::<(), String>(())
    };
    for f in files.iter().filter(|f| is_phone_path(f)) {
        let Ok(ph) = phone_for_path(f) else { continue };
        if cur.as_ref().is_some_and(|c| !Arc::ptr_eq(c, &ph)) || batch.len() >= PEEK_BATCH {
            if let Some(c) = &cur {
                fetch(c, &batch)?;
            }
            batch.clear();
        }
        cur = Some(ph);
        batch.push(f);
    }
    if let Some(c) = &cur {
        fetch(c, &batch)?;
    }
    Ok(())
}

/// Modified time in ms since 1970.
// from: GetPhoneMTime
pub fn mtime_ms(p: &Path) -> Option<i64> {
    if is_phone_path(p) {
        return phone_stat(p).map(|e| e.mtime);
    }
    std::fs::metadata(p).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as i64)
}

// from: SetPhoneMTime
pub fn set_mtime_ms(p: &Path, ms: i64) -> Result<(), String> {
    if is_phone_path(p) {
        return phone_for_path(p)?.set_mtime(&rel_of(p), ms);
    }
    let t = std::time::UNIX_EPOCH + std::time::Duration::from_millis(ms.max(0) as u64);
    std::fs::File::options().write(true).open(p).and_then(|f| f.set_modified(t)).map_err(|e| local_err(p, e))
}

#[cfg(windows)]
fn move_replace(temp: &Path, target: &Path) -> Result<(), u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH};
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    let (a, b) = (wide(temp), wide(target));
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } != 0 {
        Ok(())
    } else {
        Err(unsafe { GetLastError() })
    }
}

#[cfg(not(windows))]
fn move_replace(temp: &Path, target: &Path) -> Result<(), u32> {
    std::fs::rename(temp, target).map_err(|e| e.raw_os_error().unwrap_or(0) as u32)
}

/// Replaces `target` by `temp`: locally as atomically as Windows allows (the temporary file is
/// deleted on failure), on a phone an atomic rename over the target.
// from: ReplaceFileWith, ReplacePhoneFile
pub fn replace_file_with(temp: &Path, target: &Path) -> Result<(), String> {
    if !is_phone_path(target) {
        return move_replace(temp, target).map_err(|code| {
            let _ = std::fs::remove_file(temp);
            format!("Kunne ikke erstatte filen (Windows-fejl {code}): {}", std::io::Error::from_raw_os_error(code as i32))
        });
    }
    let ph = phone_for_path(target)?;
    changing(target);
    ph.rename(&rel_of(temp), &rel_of(target), true)?;
    Ok(())
}

/// Creation, access and write time; on a phone all three are its modified time.
pub fn get_stamp(p: &Path) -> Option<crate::fileio::FileStamp> {
    if is_phone_path(p) {
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_millis(mtime_ms(p)?.max(0) as u64);
        return Some(crate::fileio::FileStamp { created: t, accessed: t, modified: t });
    }
    let m = std::fs::metadata(p).ok()?;
    Some(crate::fileio::FileStamp { created: m.created().ok()?, accessed: m.accessed().ok()?, modified: m.modified().ok()? })
}

pub fn set_stamp(p: &Path, st: &crate::fileio::FileStamp) {
    if is_phone_path(p) {
        if let Ok(d) = st.modified.duration_since(std::time::UNIX_EPOCH) {
            let _ = set_mtime_ms(p, d.as_millis() as i64);
        }
        return;
    }
    let Ok(f) = std::fs::OpenOptions::new().write(true).open(p) else { return };
    let times = std::fs::FileTimes::new().set_accessed(st.accessed).set_modified(st.modified);
    #[cfg(windows)]
    let times = {
        use std::os::windows::fs::FileTimesExt;
        times.set_created(st.created)
    };
    let _ = f.set_times(times);
}

/// Lets the phone copy a range when both files are on one phone; false otherwise.
// from: CopyOnPhone
pub fn copy_on_phone(src: &mut LFile, dst: &mut LFile, from: i64, count: i64) -> Result<bool, String> {
    match (src, dst) {
        (LFile::Phone(s), LFile::Phone(d)) if Arc::ptr_eq(&s.phone, &d.phone) => d.copy_range_from(s, from, count).map(|_| true),
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::client::{discover, save_paired, set_phone_settings_file};
    use crate::phone::testserver::{scratch, Server, DISCOVERY, PORT};
    use std::io::{Read, Seek, SeekFrom, Write};

    fn pattern(size: usize, seed: usize) -> Vec<u8> {
        (0..size).map(|i| ((i + seed * 7) % 251) as u8).collect()
    }
    const P: &str = r"\\TidyTag-Phone\Testtelefon\";
    fn pp(rel: &str) -> PathBuf {
        PathBuf::from(format!("{P}{rel}"))
    }

    /// The server, its root folder and a paired 'Testtelefon' in a test ini.
    fn setup(name: &str) -> Option<(Server, PathBuf)> {
        let work = scratch(name);
        let root = work.join("root");
        std::fs::create_dir_all(root.join("Music")).unwrap();
        let server = Server::start(&root)?; // holds the test lock before the shared settings file changes
        set_phone_settings_file(Some(work.join("phones.ini")));
        let info = discover(1500, DISCOVERY).into_iter().find(|i| i.port == PORT).expect("no phone");
        save_paired(&info, "tok");
        reset_phones();
        Some((server, root))
    }

    #[test]
    fn phone_paths_and_names() {
        assert!(is_phone_path(&pp(r"Music\a.mp3")) && !is_phone_path(Path::new(r"C:\Music\a.mp3")), "phone paths are recognised");
        assert!(is_phone_path(Path::new(r"\\tidytag-phone\x\y")));
        assert_ne!(phone_to_local_name("Hvad?.mp3"), "Hvad?.mp3", "? is mapped to a Windows-safe character");
        assert_eq!(local_to_phone_name(&phone_to_local_name("A:B*\"<>|?.mp3")), "A:B*\"<>|?.mp3", "forbidden characters round-trip");
        let mapped = phone_to_local_name("A:B.mp3");
        assert_eq!(pp(&format!(r"Music\{mapped}")).file_name().unwrap().to_string_lossy(), mapped, "a mapped name stays one file name");
        assert_eq!(phone_to_local_name("Æblegrød & co (100%).mp3"), "Æblegrød & co (100%).mp3", "allowed characters unchanged");
        assert_eq!(split_phone_path(&pp(&format!(r"Music\{mapped}"))), ("Testtelefon".to_string(), "Music/A:B.mp3".to_string()));
        assert_eq!(split_phone_path(Path::new(r"\\TidyTag-Phone\Testtelefon")), ("Testtelefon".to_string(), String::new()));
    }

    #[test]
    fn reads_by_block_and_exists() {
        let Some((_s, root)) = setup("fsl-read") else { return };
        std::fs::write(root.join("Music").join("blocks.bin"), pattern(200000, 0)).unwrap();
        let mut f = open_read(&pp(r"Music\blocks.bin")).unwrap();
        assert_eq!(f.len(), 200000, "size");
        f.seek(SeekFrom::Start(65500)).unwrap();
        let mut b = vec![0u8; 100];
        assert_eq!(f.read(&mut b).unwrap(), 100, "read across a block border");
        assert_eq!(b, pattern(200000, 0)[65500..65600], "the right bytes");
        f.seek(SeekFrom::Start(199990)).unwrap();
        assert_eq!(f.read(&mut b).unwrap(), 10, "read stops at the end");
        assert!(exists_file(&pp(r"Music\blocks.bin")) && !exists_file(&pp(r"Music\none.bin")), "exists_file");
        assert!(exists_dir(&pp("Music")) && !exists_dir(&pp(r"Music\blocks.bin")), "exists_dir");
    }

    #[test]
    fn write_in_place_and_atomic() {
        let Some((_s, root)) = setup("fsl-write") else { return };
        let m = root.join("Music");
        std::fs::write(m.join("w.bin"), pattern(1000, 3)).unwrap();
        let mut f = open_rw(&pp(r"Music\w.bin")).unwrap();
        f.seek(SeekFrom::Start(10)).unwrap();
        f.write_all(&[7, 8, 9]).unwrap();
        f.seek(SeekFrom::Start(0)).unwrap();
        let mut b = vec![0u8; 14];
        f.read_exact(&mut b).unwrap();
        assert!(b[10] == 7 && b[12] == 9, "a write is read back through the same stream");
        f.finish().unwrap();
        let mut want = pattern(1000, 3);
        want[10..13].copy_from_slice(&[7, 8, 9]);
        assert_eq!(std::fs::read(m.join("w.bin")).unwrap(), want, "the phone file has exactly the change");

        // a save that needs several requests must never leave a half-written original
        std::fs::write(m.join("atomic.mp3"), pattern(3000000, 1)).unwrap();
        let big = pattern(1500000, 77);
        let mut f = open_rw(&pp(r"Music\atomic.mp3")).unwrap();
        f.write_all(&big).unwrap(); // more than one flush
        f.seek(SeekFrom::Start(2900000)).unwrap();
        f.write_all(&[5, 5]).unwrap();
        assert!(std::fs::read(m.join("atomic.mp3")).unwrap() == pattern(3000000, 1), "the original is untouched while the save is under way");
        f.finish().unwrap();
        let mut want = pattern(3000000, 1);
        want[..big.len()].copy_from_slice(&big);
        want[2900000..2900002].copy_from_slice(&[5, 5]);
        assert!(std::fs::read(m.join("atomic.mp3")).unwrap() == want, "the finished save has every change");
        assert!(!m.join("atomic.mp3.tidytag-tmp").exists(), "no temporary file left");
    }

    #[test]
    fn rewrite_copies_audio_on_the_phone() {
        let Some((_s, root)) = setup("fsl-copy") else { return };
        let m = root.join("Music");
        let orig = pattern(5000000, 11);
        std::fs::write(m.join("big.mp3"), &orig).unwrap();
        let tag = pattern(300000, 99);
        let target = pp(r"Music\big.mp3");
        let phone = phone_for_path(&target).unwrap();
        let before = phone.bytes_sent();
        let mut src = open_read(&target).unwrap();
        let mut dst = create(&crate::fileio::temp_file_for(&target)).unwrap();
        dst.write_all(&tag).unwrap();
        let n = src.len() - 1000;
        assert!(copy_on_phone(&mut src, &mut dst, 1000, n).unwrap(), "both on one phone");
        dst.finish().unwrap();
        drop(src);
        replace_file_with(&crate::fileio::temp_file_for(&target), &target).unwrap();
        assert!(phone.bytes_sent() - before < 400000, "less than 400 KB sent for a 5 MB file ({})", phone.bytes_sent() - before);
        let mut want = tag.clone();
        want.extend_from_slice(&orig[1000..]);
        assert!(std::fs::read(m.join("big.mp3")).unwrap() == want, "the file is the new tag plus the audio");
        assert!(!m.join("big.mp3.tidytag-tmp").exists(), "no temporary file left");
    }

    #[test]
    fn changed_file_is_read_anew() {
        let Some((_s, root)) = setup("fsl-cache") else { return };
        let c = root.join("Music").join("c.mp3");
        std::fs::write(&c, pattern(3000, 0)).unwrap();
        prefetch_tags(&[pp(r"Music\c.mp3")]).unwrap();
        let mut f = open_rw(&pp(r"Music\c.mp3")).unwrap();
        f.write_all(&[42]).unwrap();
        f.finish().unwrap();
        let mut b = [0u8; 1];
        open_read(&pp(r"Music\c.mp3")).unwrap().read_exact(&mut b).unwrap();
        assert_eq!(b[0], 42, "a new stream sees the write, not the prefetched bytes");
        // changed on the phone itself (same size): the prefetched head must not be used
        prefetch_tags(&[pp(r"Music\c.mp3")]).unwrap();
        std::fs::write(&c, pattern(3000, 9)).unwrap();
        std::fs::File::options().write(true).open(&c).unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1262304000)).unwrap();
        age_peeks();
        open_read(&pp(r"Music\c.mp3")).unwrap().read_exact(&mut b).unwrap();
        assert_eq!(b[0], pattern(1, 9)[0], "a file changed on the phone is read anew");
    }

    /// makes every prefetched entry older than PEEK_FRESH
    fn age_peeks() {
        for e in PEEKS.lock().unwrap().as_mut().unwrap().values_mut() {
            e.at -= PEEK_FRESH;
        }
    }

    #[test]
    fn start_and_end_are_read_once() {
        let Some((_s, root)) = setup("fsl-ends") else { return };
        let data = pattern(300000, 3);
        std::fs::write(root.join("Music").join("e.mp3"), &data).unwrap();
        let path = pp(r"Music\e.mp3");
        let phone = phone_for_path(&path).unwrap();
        let before = phone.requests();
        let mut f = open_read(&path).unwrap();
        let mut b = vec![0u8; 100];
        f.read_exact(&mut b).unwrap(); // the tag at the start
        f.seek(SeekFrom::End(-128)).unwrap();
        f.read_exact(&mut b).unwrap(); // ID3v1 at the end
        assert_eq!(b, data[data.len() - 128..data.len() - 28]);
        f.seek(SeekFrom::Start(10)).unwrap();
        f.read_exact(&mut b).unwrap(); // the start again (the audio after the tag)
        assert_eq!(b, data[10..110]);
        assert_eq!(phone.requests() - before, 3, "stat, start, end");
    }

    #[test]
    fn fresh_prefetch_needs_no_stat() {
        let Some((_s, root)) = setup("fsl-fresh") else { return };
        std::fs::write(root.join("Music").join("f.mp3"), pattern(3000, 0)).unwrap();
        let path = pp(r"Music\f.mp3");
        prefetch_tags(&[path.clone()]).unwrap();
        let phone = phone_for_path(&path).unwrap();
        let before = phone.requests();
        let mut f = open_read(&path).unwrap();
        let mut b = vec![0u8; 3000];
        f.read_exact(&mut b).unwrap();
        assert_eq!(b, pattern(3000, 0));
        assert_eq!(f.len(), 3000);
        assert_eq!(phone.requests(), before, "served from the prefetch alone");
    }

    /// An MP3 whose ID3v2.3 tag (a title) has room to spare, then one MPEG frame.
    fn padded_mp3(title: &str) -> Vec<u8> {
        let mut v = b"ID3\x03\x00\x00\x00\x00\x08\x00".to_vec(); // 1024 bytes of tag
        v.extend(b"TIT2\x00\x00\x00");
        v.push(title.len() as u8 + 1);
        v.extend(b"\x00\x00\x00");
        v.extend(title.as_bytes());
        v.resize(10 + 1024, 0);
        let mut frame = vec![0u8; 417];
        frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
        v.extend(frame);
        v
    }

    #[test]
    fn a_tag_save_reads_the_file_once_and_checks_before_writing() {
        let Some((_s, root)) = setup("fsl-save") else { return };
        let local = root.join("Music").join("t.mp3");
        std::fs::write(&local, padded_mp3("Old")).unwrap();
        let path = pp(r"Music\t.mp3");
        let phone = phone_for_path(&path).unwrap();
        let before = phone.requests();
        let mut v = std::collections::BTreeMap::new();
        v.insert(crate::model::TagField::Title, "New".to_string());
        let back = crate::batch::update_file_tags(&path, &v, None, None, &Default::default()).unwrap();
        assert_eq!(back.field(crate::model::TagField::Title), "New", "the saved file read back");
        assert_eq!(crate::read::read_audio_info(&local, false).field(crate::model::TagField::Title), "New", "the phone file has it");
        // the start and end, a check of the size before the write, the write
        assert_eq!(phone.requests() - before, 3);
    }

    #[test]
    fn a_reader_opened_before_a_write_does_not_cache_old_bytes() {
        let Some((_s, root)) = setup("fsl-order") else { return };
        std::fs::write(root.join("Music").join("o.mp3"), pattern(3000, 0)).unwrap();
        let path = pp(r"Music\o.mp3");
        let mut r = open_read(&path).unwrap();
        let mut b = [0u8; 1];
        r.read_exact(&mut b).unwrap();
        let mut w = open_rw(&path).unwrap();
        w.write_all(&[42]).unwrap();
        w.finish().unwrap();
        drop(w);
        drop(r);
        open_read(&path).unwrap().read_exact(&mut b).unwrap();
        assert_eq!(b[0], 42);
    }

    #[test]
    fn a_write_finds_a_file_replaced_on_the_phone() {
        let Some((_s, root)) = setup("fsl-replaced") else { return };
        let local = root.join("Music").join("x.mp3");
        std::fs::write(&local, pattern(3000, 0)).unwrap();
        let path = pp(r"Music\x.mp3");
        let mut f = open_rw(&path).unwrap();
        f.read_exact(&mut [0u8; 10]).unwrap(); // the start is now known
        f.write_all(&[1]).unwrap();
        f.finish().unwrap();
        drop(f);
        std::fs::write(&local, pattern(5000, 4)).unwrap(); // another app, moments later
        let mut f = open_rw(&path).unwrap();
        f.seek(SeekFrom::End(-1)).unwrap();
        f.write_all(&[9]).unwrap();
        f.finish().unwrap();
        let mut want = pattern(5000, 4);
        want[4999] = 9;
        assert!(std::fs::read(&local).unwrap() == want, "written at the real end");
    }

    #[test]
    fn dirs_rename_list_delete_trash() {
        let Some((_s, root)) = setup("fsl-ren") else { return };
        let m = root.join("Music");
        std::fs::write(m.join("r.mp3"), pattern(10, 0)).unwrap();
        std::fs::write(m.join("w.bin"), pattern(10, 0)).unwrap();
        create_dir_all(&pp(r"Music\Ny\Under")).unwrap();
        let name = "Æblegrød & co (100%).mp3";
        rename(&pp(r"Music\r.mp3"), &pp(&format!(r"Music\Ny\Under\{name}"))).unwrap();
        assert!(m.join("Ny").join("Under").join(name).exists(), "renamed on the phone");
        assert!(rename(&pp(r"Music\w.bin"), Path::new(r"C:\x.bin")).is_err(), "no rename between the phone and the PC");
        assert!(list_dir(&pp(r"Music\Ny\Under")).unwrap().iter().any(|e| e.name == name), "list_dir on the phone");
        assert!(delete(&crate::fileio::temp_file_for(&pp(r"Music\x.mp3"))).is_ok(), "deleting a temporary file is accepted");
        assert_eq!(trash(&[pp(r"Music\w.bin")]).len(), 1, "trash refused by the desktop storage: kept");
        assert!(m.join("w.bin").exists(), "still there");
        remove_dir(&pp(r"Music\Ny\Under")).unwrap_err(); // not empty
    }

    #[test]
    fn mtime_kept() {
        let Some((_s, root)) = setup("fsl-time") else { return };
        let d = root.join("Music").join("d.mp3");
        std::fs::write(&d, pattern(10, 0)).unwrap();
        let t2001 = std::time::UNIX_EPOCH + std::time::Duration::from_secs(981158400);
        std::fs::File::options().write(true).open(&d).unwrap().set_modified(t2001).unwrap();
        let ms = mtime_ms(&pp(r"Music\d.mp3")).expect("stamp read from the phone");
        std::fs::File::options().write(true).open(&d).unwrap().set_modified(std::time::SystemTime::now()).unwrap();
        set_mtime_ms(&pp(r"Music\d.mp3"), ms).unwrap();
        let back = std::fs::metadata(&d).unwrap().modified().unwrap();
        assert!(back.duration_since(t2001).unwrap_or_default().as_secs() < 60, "date put back");
    }

    #[test]
    fn failed_save_leaves_original() {
        let Some((mut s, root)) = setup("fsl-drop") else { return };
        let m = root.join("Music");
        let orig = pattern(100000, 5);
        std::fs::write(m.join("drop.mp3"), &orig).unwrap();
        let target = pp(r"Music\drop.mp3");
        let temp = crate::fileio::temp_file_for(&target);
        let mut src = open_read(&target).unwrap();
        let mut dst = create(&temp).unwrap();
        dst.write_all(&pattern(5000, 1)).unwrap();
        copy_on_phone(&mut src, &mut dst, 0, 1000).unwrap();
        s.stop(); // gone before the replace
        let r = dst.finish().and_then(|_| replace_file_with(&temp, &target));
        assert!(r.is_err(), "the save reports an error");
        drop(src);
        s.restart_on(PORT);
        assert!(std::fs::read(m.join("drop.mp3")).unwrap() == orig, "the original is untouched");
        std::thread::sleep(std::time::Duration::from_millis(2100)); // a phone that failed is checked again at most every 2 s
        list_dir(&pp("Music")).unwrap();
        assert!(!m.join("drop.mp3.tidytag-tmp").exists(), "the half temporary file is gone after a listing");
    }

    /// A file that shrank on the phone after it was opened: the read ends instead of asking for
    /// the same short window for ever.
    #[test]
    fn shrunk_file_does_not_hang_a_read() {
        let Some((_s, root)) = setup("fsl-shrink") else { return };
        let f = root.join("Music").join("s.mp3");
        std::fs::write(&f, pattern(5000, 0)).unwrap();
        let mut s = open_read(&pp(r"Music\s.mp3")).unwrap();
        std::fs::write(&f, pattern(100, 0)).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            s.seek(SeekFrom::Start(4000)).unwrap();
            let mut b = [0u8; 10];
            let _ = tx.send(s.read(&mut b).map_err(|e| e.to_string()));
        });
        let r = rx.recv_timeout(std::time::Duration::from_secs(20)).expect("the read hung");
        assert!(matches!(r, Ok(0) | Err(_)), "{r:?}");
    }

    #[test]
    fn local_paths_unchanged() {
        let work = scratch("fsl-local");
        let mut f = create(&work.join("local.bin")).unwrap();
        assert!(matches!(f, LFile::Local(_)), "a local path gives a plain file");
        f.write_all(&pattern(10, 0)).unwrap();
        f.finish().unwrap();
        drop(f);
        assert!(exists_file(&work.join("local.bin")));
        rename(&work.join("local.bin"), &work.join("local2.bin")).unwrap();
        assert!(work.join("local2.bin").exists(), "renamed");
        assert!(list_dir(&work).unwrap().iter().any(|e| e.name == "local2.bin" && e.size == 10));
    }
}
