//! Shell items and file operations (IFileOperation with a progress sink) for the copy method.
// from: phonesync.pas (ItemFrom, ItemName, ItemParsing, ItemIsFolder, Children, NewOperation, TOpSink)

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::{implement, Ref, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;
use windows::Win32::System::SystemServices::{SFGAO_FOLDER, SFGAO_STREAM};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FileOperation, IEnumShellItems, IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem,
    ILGetSize, SHCreateItemFromIDList, SHCreateItemFromParsingName, SHGetIDListFromObject, FILEOPERATION_FLAGS,
    SIGDN, SIGDN_DESKTOPABSOLUTEEDITING, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY,
};

pub const THIS_PC: &str = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
pub const NAME_NORMAL: SIGDN = SIGDN_NORMALDISPLAY;
pub const NAME_PATH: SIGDN = SIGDN_FILESYSPATH;
pub const NAME_EDITING: SIGDN = SIGDN_DESKTOPABSOLUTEEDITING;
pub const FOF_NOCONFIRMATION: u32 = 0x10;
pub const FOF_NOCONFIRMMKDIR: u32 = 0x200;
pub const FOFX_EARLYFAILURE: u32 = 0x0010_0000;
/// FOF_SILENT | FOF_NOERRORUI: no progress or error dialogs (the tests)
pub const FOF_SILENT_UI: u32 = 0x4 | 0x400;
const FEJL_VED: &str = "%s: fejl %s";

/// Runs `f` on a new thread in a COM single-threaded apartment (the shell's copy engine and
/// its dialogs need one) and returns its result. COM objects must not leave `f`.
pub fn with_sta<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        s.spawn(|| {
            let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            let r = f();
            if ok {
                unsafe { CoUninitialize() };
            }
            r
        })
        .join()
        .expect("shell thread")
    })
}

/// COM for this thread, once (STA, as the shell's copy engine wants; a thread that already
/// has COM keeps its own).
fn ensure_com() {
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    DONE.with(|d| {
        if !d.get() {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            d.set(true);
        }
    });
}

/// An item from its key: 'P:' + hex of an ID list (phones), else a parsing name (paths).
// from: ItemFrom
pub fn item_from(key: &str) -> Option<IShellItem> {
    ensure_com();
    if let Some(hex) = key.strip_prefix("P:") {
        let raw: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()).collect::<Option<_>>()?;
        if !is_id_list(&raw) {
            return None;
        }
        return unsafe { SHCreateItemFromIDList::<IShellItem>(raw.as_ptr() as *const ITEMIDLIST) }.ok();
    }
    unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(key), None) }.ok()
}

/// Whether `raw` is a whole ID list: items of `cb` bytes (cb counts itself) up to a 0 cb inside
/// it. The shell walks the list without bounds, so a damaged key from the manifest would make
/// it read past the buffer (an access violation).
fn is_id_list(raw: &[u8]) -> bool {
    let mut i = 0;
    while let Some(cb) = raw.get(i..i + 2) {
        match u16::from_le_bytes([cb[0], cb[1]]) as usize {
            0 => return true,
            1 => return false,
            n => i += n,
        }
    }
    false
}

// from: ItemName
pub fn item_name(item: &IShellItem, kind: SIGDN) -> String {
    unsafe {
        match item.GetDisplayName(kind) {
            Ok(p) if !p.is_null() => {
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as *const _));
                s
            }
            _ => String::new(),
        }
    }
}

/// Ordinary folders by path (the copy engine cancels overwrites of items made from ID lists);
/// everything else by its ID list, as MTP parsing names do not round-trip.
// from: ItemParsing
pub fn item_key(item: &IShellItem) -> String {
    let path = item_name(item, SIGDN_FILESYSPATH);
    if !path.is_empty() {
        return path;
    }
    unsafe {
        let Ok(pidl) = SHGetIDListFromObject(item) else { return String::new() };
        let n = ILGetSize(Some(pidl)) as usize;
        let bytes = std::slice::from_raw_parts(pidl as *const u8, n);
        let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
        CoTaskMemFree(Some(pidl as *const _));
        format!("P:{hex}")
    }
}

/// The item a file entry's key opens is that file: not a folder, and not an MTP ID list whose
/// object id is empty (the phone's copy can hand those back; they open nothing usable).
pub fn is_file_item(item: &IShellItem) -> bool {
    opens_a_file(&item_name(item, windows::Win32::UI::Shell::SIGDN_DESKTOPABSOLUTEPARSING), is_folder(item))
}

fn opens_a_file(parsing: &str, folder: bool) -> bool {
    !folder && !parsing.is_empty() && !parsing.ends_with('\\')
}

/// A folder, not a zip file (those are both).
// from: ItemIsFolder
pub fn is_folder(item: &IShellItem) -> bool {
    unsafe { item.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM) }.is_ok_and(|a| a & SFGAO_FOLDER == SFGAO_FOLDER && a & SFGAO_STREAM != SFGAO_STREAM)
}

// from: Children
pub fn children(item: &IShellItem) -> Vec<IShellItem> {
    let mut out = Vec::new();
    let Ok(e) = (unsafe { item.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) }) else { return out };
    loop {
        let mut one: [Option<IShellItem>; 1] = [None];
        let mut n = 0u32;
        if unsafe { e.Next(&mut one, Some(&mut n)) }.is_err() || n != 1 {
            break;
        }
        if let Some(c) = one[0].take() {
            out.push(c);
        }
    }
    out
}

/// What an operation did: source key -> key of the new item, and "<name>: fejl <hr>" errors.
#[derive(Debug, Default)]
pub struct OpResult {
    pub created: HashMap<String, String>,
    pub errors: Vec<String>,
    pub hr: i32,
}

#[implement(IFileOperationProgressSink)]
struct Sink(Rc<RefCell<OpResult>>);

impl Sink {
    // from: Note
    fn note(&self, key: String, name: String, hr: HRESULT, new: Option<&IShellItem>) {
        let mut st = self.0.borrow_mut();
        if hr.is_ok() {
            if let Some(n) = new {
                st.created.insert(key, item_key(n));
            }
        } else {
            st.errors.push(format!("{FEJL_VED}|{name}|{:08X}", hr.0 as u32));
        }
    }
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Sink_Impl {
    fn StartOperations(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn FinishOperations(&self, _hr: HRESULT) -> windows::core::Result<()> {
        Ok(())
    }
    fn PreRenameItem(&self, _f: u32, _i: Ref<'_, IShellItem>, _n: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn PostRenameItem(&self, _f: u32, item: Ref<'_, IShellItem>, _n: &PCWSTR, hr: HRESULT, new: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        if let Some(i) = item.as_ref() {
            self.note(item_key(i), item_name(i, SIGDN_NORMALDISPLAY), hr, new.as_ref());
        }
        Ok(())
    }
    fn PreMoveItem(&self, _f: u32, _i: Ref<'_, IShellItem>, _d: Ref<'_, IShellItem>, _n: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn PostMoveItem(&self, _f: u32, item: Ref<'_, IShellItem>, _d: Ref<'_, IShellItem>, _n: &PCWSTR, hr: HRESULT, new: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        if let Some(i) = item.as_ref() {
            self.note(item_key(i), item_name(i, SIGDN_NORMALDISPLAY), hr, new.as_ref());
        }
        Ok(())
    }
    fn PreCopyItem(&self, _f: u32, _i: Ref<'_, IShellItem>, _d: Ref<'_, IShellItem>, _n: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn PostCopyItem(&self, _f: u32, item: Ref<'_, IShellItem>, _d: Ref<'_, IShellItem>, _n: &PCWSTR, hr: HRESULT, new: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        if let Some(i) = item.as_ref() {
            self.note(item_key(i), item_name(i, SIGDN_NORMALDISPLAY), hr, new.as_ref());
        }
        Ok(())
    }
    fn PreDeleteItem(&self, _f: u32, _i: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        Ok(())
    }
    fn PostDeleteItem(&self, _f: u32, _i: Ref<'_, IShellItem>, _hr: HRESULT, _n: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        Ok(())
    }
    fn PreNewItem(&self, _f: u32, _d: Ref<'_, IShellItem>, _n: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn PostNewItem(&self, _f: u32, dest: Ref<'_, IShellItem>, name: &PCWSTR, _t: &PCWSTR, _a: u32, hr: HRESULT, new: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        let name = unsafe { name.to_string() }.unwrap_or_default();
        let parent = dest.as_ref().map(item_key).unwrap_or_default();
        self.note(format!("{parent}\\{name}"), name, hr, new.as_ref());
        Ok(())
    }
    fn UpdateProgress(&self, _t: u32, _d: u32) -> windows::core::Result<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
}

/// One IFileOperation with its sink; queue the items, then `perform`.
// from: NewOperation, TOpSink
pub struct Op {
    op: IFileOperation,
    state: Rc<RefCell<OpResult>>,
    cookie: u32,
}

impl Op {
    pub fn new(owner: isize, flags: u32) -> Option<Op> {
        ensure_com();
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL).ok()?;
            op.SetOperationFlags(FILEOPERATION_FLAGS(flags)).ok()?;
            if owner != 0 {
                let _ = op.SetOwnerWindow(HWND(owner as *mut _));
            }
            let state = Rc::new(RefCell::new(OpResult::default()));
            let sink: IFileOperationProgressSink = Sink(state.clone()).into();
            let cookie = op.Advise(&sink).ok()?;
            Some(Op { op, state, cookie })
        }
    }
    pub fn copy_to(&mut self, item: &IShellItem, dest: &IShellItem) {
        let _ = unsafe { self.op.CopyItem(item, dest, PCWSTR::null(), None) };
    }
    pub fn rename(&mut self, item: &IShellItem, name: &str) {
        let _ = unsafe { self.op.RenameItem(item, &HSTRING::from(name), None) };
    }
    pub fn move_to(&mut self, item: &IShellItem, dest: &IShellItem, name: &str) {
        let _ = unsafe { self.op.MoveItem(item, dest, &HSTRING::from(name), None) };
    }
    pub fn new_folder(&mut self, parent: &IShellItem, name: &str) {
        let _ = unsafe { self.op.NewItem(parent, FILE_ATTRIBUTE_DIRECTORY.0, &HSTRING::from(name), PCWSTR::null(), None) };
    }
    pub fn perform(self) -> OpResult {
        let hr = unsafe { self.op.PerformOperations() }.err().map_or(0, |e| e.code().0);
        let _ = unsafe { self.op.Unadvise(self.cookie) };
        let mut r = std::mem::take(&mut *self.state.borrow_mut());
        r.hr = hr;
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_id_lists_reach_the_shell() {
        assert!(is_id_list(&[0, 0]));
        assert!(is_id_list(&[4, 0, 9, 9, 0, 0]));
        for bad in [&[][..], &[0], &[1], &[2], &[1, 0, 0, 0], &[4, 0, 9, 9], &[4, 0, 9, 9, 0], &[9, 0, 0, 0]] {
            assert!(!is_id_list(bad), "{bad:?}");
        }
        assert!(item_from("P:01").is_none(), "a damaged key opens nothing");
    }

    /// What the phone's copy handed back for mp3-2.mp3: the device path with an empty object id.
    #[test]
    fn a_file_key_without_object_id_is_not_a_file() {
        let dev = r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\\?\usb#vid_18d1&pid_4ee2#{6ac27878}\SID-{10001,,245501087744}\{6B0B1656-F56B-032D-0000-000000000000}";
        assert!(!opens_a_file(&format!("{dev}\\"), false));
        assert!(opens_a_file(&format!("{dev}\\{{6B0B165B-9971-9680-0000-000000000000}}"), false));
        assert!(opens_a_file(r"C:\Musik\a.mp3", false));
        assert!(!opens_a_file(r"C:\Musik", true));
        assert!(!opens_a_file("", false));
    }

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-usb1s-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn items_and_copy_on_folders() {
        let d = dir("copy");
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::create_dir_all(d.join("dst")).unwrap();
        std::fs::write(d.join("src").join("a.mp3"), b"new").unwrap();
        std::fs::write(d.join("dst").join("a.mp3"), b"old").unwrap();
        let (dp, sp) = (d.join("dst").to_string_lossy().into_owned(), d.join("src").to_string_lossy().into_owned());
        let r = with_sta(move || {
            let src = item_from(&sp).expect("src item");
            assert_eq!(item_key(&src), sp, "a folder's key is its path");
            assert!(is_folder(&src));
            let kids = children(&src);
            assert_eq!(kids.iter().map(|k| item_name(k, NAME_NORMAL)).collect::<Vec<_>>(), vec!["a.mp3".to_string()]);
            let file_key = item_key(&kids[0]);
            let dst = item_from(&dp).unwrap();
            let mut op = Op::new(0, FOF_NOCONFIRMATION | FOF_NOCONFIRMMKDIR | FOF_SILENT_UI).unwrap();
            op.copy_to(&kids[0], &dst);
            (file_key, op.perform())
        });
        let (file_key, res) = r;
        assert!(res.errors.is_empty(), "{:?}", res.errors);
        assert_eq!(std::fs::read(d.join("dst").join("a.mp3")).unwrap(), b"new", "replaced without asking");
        assert_eq!(res.created.get(&file_key).map(String::as_str), Some(d.join("dst").join("a.mp3").to_string_lossy().as_ref()));
    }

    #[test]
    fn p_key_round_trips() {
        let name = with_sta(|| {
            let pc = item_from(THIS_PC).expect("This PC");
            let key = item_key(&pc);
            assert!(key.starts_with("P:"), "{key}");
            (item_name(&pc, NAME_NORMAL), item_name(&item_from(&key).expect("from the ID list"), NAME_NORMAL))
        });
        assert_eq!(name.0, name.1);
        assert!(!name.0.is_empty());
    }
}
