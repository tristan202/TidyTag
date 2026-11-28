# TidyTag 2 — Phase 9b: Phone over USB (copy method) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 1.2's *Åbn mappe på telefon...* works in TidyTag 2.
- A folder on a phone attached by USB (MTP, no drive letter) is copied to a local working copy.
- TidyTag works on the copy like any other folder.
- Changes, renames and moves go back to the phone automatically, as in 1.2. Nothing is ever
  deleted on the phone.

**Architecture:**
- **Shell layer.** `tidytag-core` gets `phone/usb/` (from `phonesync.pas`). Every transfer goes
  through the Windows shell (`IFileOperation` with a progress sink, through the `windows` crate),
  as Explorer's own copying does.
- **Mirror.** A working copy ("mirror") carries 1.2's manifest file, `.tidytag-phone.txt`, in
  the same format, so a mirror made by 1.2 opens in 2.0 and the other way round.
- **App commands.** The app keeps the open mirror in state and exposes pick, download, sync and
  renamed.
- **Renderer.** It runs 1.2's 2-second timer and the leave/close sends.

**Tech Stack:** Rust (`windows` 0.61 with Shell/COM features and `#[implement]` for the progress
sink), plain JS renderer.

**Spec:** `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md`:
- phase 9 in *Order of work*;
- *Other areas*: "Phone over USB (copy method) | phonesync, shell code | `phone::usb` (Windows
  Shell/MTP through the `windows` crate, sent back automatically, as in 1.2)";
- *Tests*: "Testing on the real phone only happens with the owner's OK".

Phase 9a (Wi-Fi) is merged: `docs/superpowers/plans/2026-11-28-tidytag2-phase9a-companion.md`.

## Global Constraints

**Same as 1.2**
- 1.2's sources are the specification:
  - `phonesync.pas`;
  - in `mainform.pas`: `ActPhoneOpenExecute`, `PhoneSyncNow`, `TimerPhoneTimer`,
    `PhoneRenamed`, `FormCloseQuery`, `UpdateCaption`, and the `FindMirrorRoot` part of
    `ScanFolder` (~2266).

  Ports carry `// from: <Pascal name>` comments.
- `tools/phonetest.lpr` holds 1.2's checks. They are ported in order, using an ordinary folder
  as the "phone", as 1.2's test does.
- **Item keys:**
  - file-system items are stored by path;
  - other items (MTP) by `'P:' + hex of the ID list`, because MTP parsing names do not round-trip
    (E_INVALIDARG);
  - the copy engine cancels overwrites of items made from ID lists, so ordinary folders must
    stay paths (`ItemParsing`).
- **The manifest, `.tidytag-phone.txt`** in the mirror root:
  - it is hidden, CRLF lines, UTF-8 without a BOM, with tab-separated fields;
  - `R\t<root key>\t<phone name>\t<title>\t<local name>`;
  - `D\t<rel>\t<key>\t<phone rel>`;
  - `F\t<rel>\t<key>\t<phone rel>\t<stamp>\t<hash>`;
  - rel paths use `\`, and folder rels end in `\`.
- **`FileStamp`:** `size/LastWriteTime/ChangeTime`, from `GetFileInformationByHandleEx(FileBasicInfo)`.
  ChangeTime moves even when "keep file date" puts the write time back.
- **`FileFingerprint`:** FNV-1a 64 over the first 256 KiB, the last 256 KiB (when the file is
  larger) and the size's 8 bytes little endian.
- **Download:**
  - only wanted files are copied (`WantedOnDownload`): audio, `.jpg/.jpeg/.png/.m3u/.m3u8/.lrc/.cue`,
    or no extension;
  - names starting with `.` are skipped;
  - the mirror root is emptied first.
- **Where mirrors live:** `MirrorFolderFor(title)` gives `<settings dir>\Phone\<title>`, with
  `\/:*?"<>|` turned into `_`.
- **Sync order (`DoSync`):**
  1. new local files are noted;
  2. a renamed picked folder is renamed on the phone;
  3. renamed or moved folders go next, parents first;
  4. then renamed or moved files;
  5. then changed files are copied over the phone's.

  More rules:
  - a file is sent only when its stamp is unchanged since the previous scan, unless `force`;
  - a stamp change with the same fingerprint just updates the stamp;
  - files deleted locally are left alone on the phone;
  - **nothing is ever deleted on the phone.**
- **Timing and triggers:**
  - the timer runs every 2000 ms, but not while a scan runs or a dialog is open;
  - leaving the mirror folder sends with `force`;
  - closing sends with `force`, and errors ask `rsLukMedTelefonFejl`.
- **Texts:** all are 1.2's Danish strings: `rsMappenFindesIkkePaaTelefonen`,
  `rsKopieringMislykkedes`, `rsFejlVed`, `rsFindesIkke`, `rsVaelgTelefonmappe`,
  `rsHenterFraTelefon`, `rsSendtTilTelefon`, `rsTelefonFejl`, `rsLukMedTelefonFejl`,
  `rsTelefon`.

**Safety**
- The tests use ordinary folders under `%TEMP%` as the "phone", with copies only.
- The real phone (USB) is used only in Task 5, with the owner's OK, on a copied test folder.
  Nothing is deleted on the phone.
- Shell operations run on a dedicated STA thread (`CoInitializeEx(COINIT_APARTMENTTHREADED)`).
  The main window is the owner of the shell's own progress and conflict dialogs.

**UI automation and commits:** phase 3's rules apply, and dialogs never use `data-act`. Commits
end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No push.

## Review Focus

1. **A save that is still being written when the timer fires.**
   - The first scan only notes the stamp; the file is sent on the next scan, once it has stopped
     changing.
   - *Keep file date* still counts as a change (ChangeTime).

   Pinned in Task 2 by `not_sent_until_it_stops_changing` and `kept_date_is_still_a_change`.
2. **A mirror made by 1.2** (the manifest already on disk) opens and syncs in 2.0, and the reverse.
   Pinned in Task 2 by `manifest_round_trips_1_2_lines`, using literal 1.2 lines.
3. **A rename followed by an edit of the same file before the next sync.** Both reach the phone:
   the rename first, then the copy over the renamed item. Pinned in Task 2 by
   `rename_then_change_both_sent`.
4. **The phone unplugged between syncs.**
   - `sync` reports `rsMappenFindesIkkePaaTelefonen` and changes nothing.
   - The working copy is kept.
   - The next sync, after plugging back in, sends everything.

   Pinned in Task 2 by `gone_root_reports_and_keeps` (the "phone" folder renamed away and back).
5. **Leaving the working copy, or closing TidyTag, with unsent changes.** They are sent with
   `force`; on close, errors ask before closing. Pinned in Task 4 by `leave_and_close_force_sync`
   (renderer planning).

---

### Task 0: Branch

- [ ] `git checkout -b tidytag2-phase9b` from main. Add the `windows` 0.61 features to
  `core/Cargo.toml`: `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_System_Com`,
  `Win32_Storage_FileSystem`, `Win32_Foundation`. Add `implement` too if the crate needs it for
  `#[implement]`.

### Task 1: Shell items, operations, stamps (Rust core)

**Files:** Create `src-tauri/core/src/phone/usb/mod.rs` and `phone/usb/shell.rs` (both
`#[cfg(windows)]`). Modify `phone/mod.rs`.

**Interfaces** (in `phone::usb::shell`):
- **Items:**
  - `item_from(key: &str) -> Option<IShellItem>` (`ItemFrom`: `'P:'` hex ID list, else a
    parsing name);
  - `item_key(&IShellItem) -> String` (`ItemParsing`: the file-system path, else `'P:'` + hex);
  - `item_name(&IShellItem, SIGDN) -> String`;
  - `is_folder(&IShellItem) -> bool` (`SFGAO_FOLDER` and not `SFGAO_STREAM`);
  - `children(&IShellItem) -> Vec<IShellItem>` (`BHID_EnumItems`).
- **Operations:** `Op::new(owner: isize, flags: u32) -> Option<Op>`, with
  `rename/move_to/copy_to/new_folder` methods and `perform(self) -> OpResult { created: HashMap<String,
  String>, errors: Vec<String> }`.
  - The sink (`#[implement(IFileOperationProgressSink)]`) records `Post*Item` as
    `created[key(source)] = key(new item)`.
  - For a new folder the key is `key(parent) + "\" + name`.
  - Failures are `rsFejlVed|<name>|<hr hex8>`.
- **Thread:** `with_sta<T>(f: impl FnOnce() -> T + Send) -> T` runs `f` on a new thread with COM
  STA and returns its result.

**Interfaces** (in `phone::usb`): `file_stamp(&Path) -> String` and
`file_fingerprint(&Path) -> u64`, as in Global Constraints.

- [ ] **Step 1: Tests:**
  - `stamp_moves_on_write_even_with_kept_date`: write, take the stamp, write again and put
    `LastWriteTime` back, and the stamp differs.
  - `fingerprint_reads_head_tail_size`:
    - two 600 KB files that differ only in the middle give the same hash;
    - two that differ in the last byte give different hashes;
    - the fingerprint of an empty file is FNV-1a over 8 zero bytes.
  - `items_and_copy_on_folders` (temp folders):
    - `item_key` of a folder is its path;
    - `item_from(path)` round-trips;
    - `children` lists the files;
    - `Op::copy_to` copies, and `created` maps the source key to the new path;
    - copying onto an existing name replaces it (`FOF_NOCONFIRMATION`).
  - `p_key_round_trips`: `item_from(&item_key_as_idlist(this_pc))` gives the same display name.
    It uses the This PC ID list, which has no file-system path.
- [ ] **Step 2:** Run `cargo test -p tidytag-core phone::usb`. Expected: FAIL. Implement, then PASS.
  Commit `feat(core): shell items and file operations for the USB copy method`.

### Task 2: Download, manifest, mirror sync (Rust core)

**Files:** Create `src-tauri/core/src/phone/usb/mirror.rs`. Modify `phone/usb/mod.rs`.

**Interfaces:**
- **In `phone::usb`:**
  - `pick_device_folder(owner: isize, caption: &str) -> Option<Picked { picked: String, key:
    String, title: String }>`, as `PickDeviceFolder`:
    - `FOS_PICKFOLDERS | FOS_ALLNONSTORAGEITEMS`, starting in This PC;
    - `picked` is the file-system path, or `''`;
    - `title` has the `This PC\` prefix removed.
  - `download_phone_folder(owner, key, title, local_root: &Path) -> Result<(), String>`.
  - `find_mirror_root(dir: &Path) -> Option<PathBuf>`, which is always None for phone (Wi-Fi)
    paths.
  - `mirror_folder_for(title) -> PathBuf`, `wanted_on_download(name) -> bool`, and
    `MANIFEST = ".tidytag-phone.txt"`.
- **In `phone::usb::mirror`, `Mirror`:**
  - `load(root) -> Result<Mirror, String>`, `save()`;
  - `renamed(old: &Path, new: &Path)`, which is queued while a sync runs (`FQueued`);
  - `sync(owner, force) -> (usize /*sent or renamed*/, Vec<String> /*errors*/)`;
  - the fields `root`, `title`, `root_key`.

- [ ] **Step 1: Tests**, ported from `phonetest.lpr` in its order. The "phone" is
  `%TEMP%\tidytag-usb-<pid>\phone\Rock` (with `Live\`); the mirror is `...\mirror\Rock`. The
  audio files are small generated mp3s (`scenario` helpers). The test checks:
  1. **`download_and_find_root`:**
     - the download makes the files and the subfolder;
     - the root is found from a subfolder;
     - `find_mirror_root` of a `\\TidyTag-Phone\` path is None, in under 100 ms;
     - nothing is to send right after the download;
     - a download under another name keeps the phone folder's name.
  2. **`not_sent_until_it_stops_changing`:** a change is not sent on the first scan, and is sent
     on the second; the phone has the change.
  3. **`kept_date_is_still_a_change`:** a write with the date put back is sent.
  4. **`renames_and_moves`:**
     - a file is renamed on the phone (`Omdøbt ÆØÅ.mp3`);
     - a folder is renamed on the phone, and its files went along;
     - a change in the renamed folder is sent;
     - a file is moved on the phone (`CD1\01 Flyttet.mp3`).
  5. **`rename_then_change_both_sent`:** a rename plus a content change between two syncs; the
     phone ends with the new name and the new content.
  6. **`new_and_deleted`:** a new file is sent; a file deleted locally is still on the phone.
  7. **`manifest_round_trips_1_2_lines`:**
     - literal 1.2 manifest lines (`R`, `D`, `F` with stamp and hash) load;
     - save writes the same bytes;
     - after reloading, nothing is pending.
  8. **`picked_folder_renamed`:**
     - renaming the mirror root renames the phone folder;
     - the phone folder has the new name;
     - a change below it is sent.
  9. **`gone_root_reports_and_keeps`:**
     - with the phone folder renamed away, `sync` gives `rsMappenFindesIkkePaaTelefonen`, and
       the mirror is unchanged;
     - with it renamed back, the pending change is sent.
  10. In all of these: no errors where none are expected.
- [ ] **Step 2:** Run `cargo test -p tidytag-core phone::usb`. Expected: FAIL. Implement, then
  PASS. Commit `feat(core): phone working copy that syncs back over the shell`.

### Task 3: Commands

**Files:** Create `src-tauri/src/usb.rs`. Modify `src-tauri/src/main.rs` (manage `MirrorState`,
register the commands) and `renderer/api.js`.

**Interfaces:**
- `MirrorState(Mutex<Option<Mirror>>)`.
- All commands below run on `with_sta`, with the main window's HWND as the owner.
- **`phone_open_folder() -> Option<{ picked, key, title }>`.**
- **`phone_download(key, title) -> Result<String /*local root*/, String>`**
  (`ActPhoneOpenExecute`):
  - if the open mirror is that root, sync with force, then drop it;
  - else if a manifest exists there from before, load it and sync with force;
  - then download.
- **`mirror_enter(folder) -> Option<String /*title*/>`** (ScanFolder's part):
  - leaving another mirror syncs it with force;
  - entering loads the mirror;
  - it returns the title for the caption, or None.
- **`mirror_sync(force) -> { sent, errors }`.**
- **`mirror_renamed(log: Vec<LogItem>, reverse: bool)`** (`PhoneRenamed`: on undo, only items
  whose old name exists again).
- **`api.js`:** `phoneOpenFolder`, `phoneDownload`, `mirrorEnter`, `mirrorSync` and
  `mirrorRenamed`.

- [ ] **Step 1:** Test `mirror_state_follows_folder` in `usb.rs` (temp mirror, no shell copy):
  - `enter` of a folder inside it loads the mirror;
  - `enter` elsewhere drops it;
  - `renamed` with reverse only applies existing names.

  Run: FAIL, then implement, then PASS. Commit `feat: USB phone commands`.

### Task 4: Renderer — the action, timer, caption, leave and close

**Files:** Modify `renderer/phone.js` (pure planning + `PHONE.openUsb(host)`),
`renderer/phone.test.js`, `renderer/renderer.js`.

**Interfaces:**
- **Pure:**
  - `PHONE.mirrorCaption(title, root, folder, t)` gives `'TidyTag - Telefon: ' + title +
    folder.slice(root.length)` (`UpdateCaption`'s mirror case).
  - `PHONE.syncPlan({ hasMirror, scanning, modalOpen })` → `'sync' | 'wait'` (`TimerPhoneTimer`).
  - `PHONE.closeSync(result, t)` → `null`, or the `rsLukMedTelefonFejl` text with the errors.
- **`aPhone`** (`ActPhoneOpenExecute`):
  - pick the folder;
  - an ordinary folder → navigate;
  - otherwise set the message `rsHenterFraTelefon` with the wait cursor, then `phoneDownload`;
  - an error → `DIALOG.info(err, t(rsTelefon))`;
  - else navigate to the local root.
- **`navigate`** calls `mirrorEnter(path)` after the scan starts, and keeps the title for the
  caption.
- **Timer:**
  - every 2000 ms, `syncPlan` decides; `mirrorSync(false)` runs only when it says `'sync'`;
  - `sent > 0` → message `rsSendtTilTelefon`, and the caption is refreshed (the root may have a
    new name);
  - errors → `rsTelefonFejl` with the first error.
- **After a rename or undo:** `mirrorRenamed(log, reverse)`.
- **Close** (the existing `onCloseRequested`): `mirrorSync(true)` first. If `closeSync` gives a
  text, `DIALOG.confirm` decides whether the window closes.

- [ ] **Step 1:** Tests in `phone.test.js`:
  - `mirrorCaption` for the root and for a subfolder;
  - `syncPlan`: waits while scanning or while a dialog is open, and syncs otherwise;
  - `leave_and_close_force_sync`: `closeSync` gives `null` for no errors, and the 1.2 text with
    the errors joined otherwise.
- [ ] **Step 2:** Run `npm test`. Expected: FAIL. Implement, then PASS. Commit `feat(ui): open a
  phone folder over USB, sent back automatically`.

### Task 5: Manual check (owner's OK) and docs

- [ ] **Step 1:** With an ordinary folder picked as the "phone": open it (no working copy is
  made), then a USB stick or any non-file-system folder if available.
- [ ] **Step 2:** Only with the owner's OK, with the phone on USB (file transfer mode, unlocked):
  1. open `Music/TidyTag-test` (made in phase 9a; it holds only copies);
  2. save a tag; *Sendt til telefonen: 1* appears within a few seconds; the file on the phone
     has it (read back over Wi-Fi with 1.2's tagdump on a downloaded copy);
  3. rename a file, and check it on the phone;
  4. close TidyTag with an unsent change: it is sent first.
- [ ] **Step 3:** Update the README (phase 9b). Run `npm test` and `cargo test --workspace`.
  Expected: all green. Commit `docs: TidyTag 2 phase 9b notes`.
