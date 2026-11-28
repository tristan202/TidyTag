# TidyTag 2 — Phase 9a: Phone over Wi-Fi (TidyTag Companion) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Phones paired with TidyTag Companion appear in the folder tree, and their files are
read, tagged, renamed and trashed in place over Wi-Fi, exactly as in 1.2:
- *Tilføj telefon...* finds and pairs a phone;
- a phone folder can be opened like any other folder;
- the actions that only work on the PC say so (`rsKunPaaPc`).

Phase 9 has two independent halves. This plan is **9a**, the Companion app over Wi-Fi. **9b**,
the USB copy method (*Åbn mappe på telefon...*, `phonesync.pas`), gets its own plan afterwards.

**Architecture:**
- **Phone client.** `tidytag-core` gets `phone/client.rs` (from `phoneclient.pas`): the HTTP
  protocol of `docs/phone-protocol.md`, UDP discovery and the paired phones in `[Phones]`.
- **File layer.** `fsl.rs` (from `filelayer.pas`) is the one way the core opens, lists, renames
  and deletes files.
  - Paths that start `\\TidyTag-Phone\` go to the phone, as a stream with 1.2's read caches,
    batched writes and *shadow* copy. Every other path goes to `std::fs`, unchanged.
  - Every place in the core that touches a file moves onto `fsl`. Tag reading and writing, the
    scan, rename, the file operations and removing tags then work on phones unchanged.
- **The app** adds the paired phones to the tree's roots, plus a pairing command and dialog. It
  also adds 1.2's phone guards.

**Tech Stack:** Rust (`reqwest` blocking, already a dependency, with no proxy; `std::net::UdpSocket`),
plain JS renderer, and Java 17 for the Companion's `companion-desktop.jar` test server.

**Spec:** `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md`:
- phase 9 in *Order of work*;
- *Other areas*: "Phone via the app | phoneclient, phonetree, phonesync | `phone` (HTTP to port
  47100, UDP discovery 47101, same pairing token)", and "filelayer | `fs::layer`";
- *Non-goals*: no change to the Companion or its protocol;
- *Tests*: "The phone tests run against `companion-desktop.jar`, as today. Testing on the real
  phone only happens with the owner's OK."

Protocol: `docs/phone-protocol.md`. Phase 1–8 plans: `docs/superpowers/plans/`.

## Global Constraints

**Same as 1.2**
- 1.2's units are the specification:
  - `phoneclient.pas`, `filelayer.pas`, `phonetree.pas`;
  - the phone parts of `scanthread.pas`, `fileops.pas` and `renamecore.pas`;
  - in `mainform.pas`: `ActAddPhoneExecute`, `UpdateCaption`, and every `IsPhonePath(FFolder)`
    guard.

  Ports carry `// from: <Pascal name>` comments.
- The checks in `tools/phoneclienttest.lpr` and `tools/filelayertest.lpr` are ported, by
  name, as the Rust tests below.
- **Protocol values:** HTTP port 47100, discovery port 47101, and the datagram `TIDYTAG?`. The
  token header is `X-TidyTag-Token`. Paths are relative and use `/`.
- **Client timing:** 15 s connect, receive and send timeouts. After a failure the phone is
  "down" for 30 s, with a 300 ms discovery probe at most every 2 s. One rediscovery and retry
  happens on a failed send.
- **File layer values:**
  - read block 65536;
  - writes flushed at 1 MiB;
  - peek head 65536 and tail 8192;
  - the scan prefetches 50 files per request, and a peek holds at most 100 paths;
  - the temporary name is `<file>.tidytag-tmp`.
- **Names:** characters Windows forbids in a phone file name (`\:*?"<>|`) become U+F000 + code
  in TidyTag paths, and are mapped back for the phone (`PhoneToLocalName`/`LocalToPhoneName`).
- **Settings:** `[Phones]`, with `<id>=<name>|<host>|<port>|<token>`, the same as 1.2. Pairing
  sends `pcName` = `%COMPUTERNAME%`.
- **Texts:** all are 1.2's Danish strings: `rsTelefonSvarerIkke`, `rsTelefonFejl`,
  `rsIkkeParret`, `rsTelefonIkkeFundet`, `rsKunLaesning`, `rsTilfoejTelefon`,
  `rsIngenTelefonFundet`, `rsForkertKode`, `rsTelefon`, `rsKunPaaPc`,
  `rsIkkeMellemPcOgTelefon`, `rsTelefonensPapirkurv`, `rsParTelefon`, `rsFundneTelefoner`,
  `rsParringskode`. Rust errors are `"<text>|<arg>"`.

**Safety**
- **Tokens are secrets:**
  - never print, log or put a token in a test failure message;
  - tests use their own ini through `TIDYTAG_INI` or a temp file, never the real settings, and
    the token `tok`.
- **Test server:**
  - the tests run against `companion-desktop.jar` on ports **47240/47241**, serving a scratch
    folder under `%TEMP%`;
  - they skip (pass with a note) when `TIDYTAG_COMPANION_JAR` and `TIDYTAG_JAVA` are not set;
  - the jar is built with `companion\gradlew.bat -p companion :core:desktopJar`, with
    `JAVA_HOME=%LOCALAPPDATA%\TidyTagBuildTools\jdk17`.
- **The real phone:** used only in Task 6, and only with the owner's OK. There, only copies in a
  test folder on the phone are touched.
- **Never `std::fs` on a phone path.** Windows would look up `\\TidyTag-Phone` on the network,
  which hangs for seconds. Every core path function goes through `fsl`.

**UI automation and commits:** phase 3's rules apply, and dialogs never use `data-act`. Commits
end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No push.

## Review Focus

1. **Wi-Fi drops during a save.**
   - A rewrite never leaves a half-written file. The original stays untouched until the final
     `rename replace=1`, and the half temporary file disappears at the next listing.
   - The error reaches the batch as that file's error.

   Pinned in Task 2 by `failed_save_leaves_original` (the server is stopped mid-save).
2. **A rewrite of a big file uploads only the tag.** Less than 400 KB is sent for a 5 MB file:
   the audio is copied on the phone through `/v1/copy`. Pinned in Task 3 by
   `rewrite_does_not_upload_audio`.
3. **Stale prefetched bytes.**
   - A file changed on the phone after the scan's peek is read again, not from the peek.
   - A stream opened for writing never uses a peek.

   Pinned in Task 2 by `changed_file_is_read_anew` and `write_stream_ignores_peek`.
4. **Phone file names with `?` or `:` in them** survive listing, reading, renaming and writing.
   Pinned in Task 2 by `forbidden_characters_round_trip` and in Task 3 by `phone_names_rename`.
5. **The phone's app moves to a new address** (DHCP, or an app restart on another port). The
   next call finds it by discovery and saves the new address, without pairing again. Pinned in
   Task 1 by `follows_phone_to_new_port`.

---

### Task 0: Branch and test server

- [ ] `git checkout -b tidytag2-phase9a` from main.
- [ ] Build the jar as in *Safety*. Note its path in the ledger. Do **not** commit the jar.

### Task 1: Phone client (Rust core)

**Files:** Create `src-tauri/core/src/phone/mod.rs`, `phone/client.rs` and
`phone/testserver.rs` (`#[cfg(test)]` helper). Modify `src-tauri/core/src/lib.rs`.

**Interfaces:**
- Produces in `phone::client`:
  - **Data types:** `PhoneEntry { name, is_dir, size: i64, mtime: i64 }`,
    `PhoneInfo { id, name, host, port: u16 }` and `PhonePeek { path, size, mtime, head, tail }`.
  - **`Phone`.** `Phone::new(info, token) -> Phone` is `Send + Sync`, with requests serialised
    by an internal `Mutex`. Its methods all return `Result<_, String>`:
    - `list(rel)`, `read(rel, off, len)`, `peek(rels, head, tail)`;
    - `write(rel, off, &[u8])`, `truncate`, `create_file`;
    - `rename(from, to, replace)`, `mkdir`, `rmdir`;
    - `stat(rel) -> Option<PhoneEntry>` (`Ok(None)` on 404);
    - `copy_range(src, src_off, len, dst, dst_off)`, `trash(rels) -> refused`, `set_mtime`;
    - `bytes_sent()` and `info()`.
  - **`discover(timeout_ms, port: u16 /*0 = 47101*/) -> Vec<PhoneInfo>`.** It broadcasts and
    also sends to loopback, then de-duplicates by id.
  - **`pair(info, code) -> Option<String /*token*/>`.**
  - **Paired phones** (over `settings::Ini` at the settings path): `save_paired(info, token)`,
    `paired_names() -> Vec<String>`, `forget(name)`, and `phone_by_name(name) ->
    Option<Phone>`. The last checks the phone with `stat("")` and rediscovers it on failure.
  - **Errors:** 401 → `rsIkkeParret`; other statuses → `rsTelefonFejl|<json error or status>`;
    transport errors → `rsTelefonSvarerIkke|<code>`.
- Produces in `phone::testserver`: `Server::start(root: &Path) -> Option<Server>`, which is
  `None` when the env vars are missing. It waits up to 15 s until `discover(300, 47241)` sees
  it. Also `stop()`, `restart_on(port)`, and `Drop` kills the process.

- [ ] **Step 1: Tests in `client.rs`**, one per phoneclienttest check:
  - `discovery_gives_port`;
  - `pairing_right_and_wrong_code` (right code gives a token; wrong refused; a second pairing
    with the same code closed; the token works);
  - `list_read_write` (`Music/a.mp3` with its size; read across the end; write applied);
  - `create_rename_copy_stat` (rename into a new folder; copy on the phone; stat of a missing
    file is `None`);
  - `trash_refused_by_desktop_storage`;
  - `peek_300_files` (one request; head and tail sizes; tail from the end);
  - `wrong_token_errors_with_ikke_parret`;
  - `follows_phone_to_new_port` (an open `Phone` follows a restart on another port; the paired
    phone by name works there without pairing again; the new port is saved in the temp ini);
  - `down_then_back` (the first call after a stop fails; it works again once the server is
    back).
- [ ] **Step 2:** Run `cargo test -p tidytag-core phone::client` with the env vars set.
  Expected: FAIL (not defined). Implement.
- [ ] **Step 3:** Run it again. Expected: PASS. Also run it without the env vars. Expected:
  PASS, skipped. Commit `feat(core): TidyTag Companion client`.

### Task 2: The file layer (Rust core)

**Files:** Create `src-tauri/core/src/fsl.rs`. Modify `lib.rs`.

**Interfaces:**
- Consumes: `phone::client`.
- Produces in `fsl`:
  - **Paths:** `PHONE_PREFIX = r"\\TidyTag-Phone\"`, `is_phone_path(&Path) -> bool`
    (case-insensitive), `phone_to_local_name(&str)` and `local_to_phone_name(&str)`.
  - **Connections:** `phone_for_path(&Path) -> Result<Arc<Phone>, String>`, with the error
    `rsTelefonIkkeFundet|<name>`, and `reset_phones()`.
  - **`LFile`:** an enum `Local(std::fs::File) | Phone(PhoneStream)`. It implements
    `Read + Write + Seek` plus `len()`, `set_len(n)` and `finish() -> Result<(), String>`.
    `finish` does the final flush and the shadow rename. `Drop` calls `finish` and ignores the
    error; callers that write must call `finish` themselves.
  - **Opening:** `open_read(p)`, `open_rw(p)` and `create(p)`, each returning
    `Result<LFile, String>`.
  - **Path operations:** `exists_file`, `exists_dir`, `rename(old, new) -> Result`, `delete`
    (on a phone, `.tidytag-tmp` is accepted without a call; anything else is trashed),
    `trash(paths) -> Vec<not trashed>`, `create_dir_all`, `remove_dir`, and
    `list_dir(p) -> Result<Vec<PhoneEntry>>` (local entries too, with names mapped on phones).
  - **Phone-only:** `prefetch_tags(&[PathBuf])`, `mtime_ms(p)`, `set_mtime_ms(p, ms)`,
    `replace_file_with(temp, target)` (phone: rename replace; local: the existing
    `fileio::replace_file_with`), and `copy_on_phone(src: &mut LFile, dst: &mut LFile, from,
    count) -> bool`.
- **The stream follows `TPhoneStream` exactly:**
  - head/tail from the peek, used once, read-only, and only when size and mtime match;
  - a whole-block read window;
  - writes collected into adjacent ranges;
  - the *shadow*: an in-place save that needs more than one request goes to
    `<file>.tidytag-tmp`, copied on the phone first, then renamed over the original in
    `finish`;
  - only a final single-range flush writes straight into the original.

- [ ] **Step 1: Tests**, one per filelayertest check. Local-path tests always run; phone tests
  use the test server.
  - `phone_paths_and_names`: recognised; `?` mapped; forbidden characters round-trip; allowed
    characters unchanged.
  - `reads_by_block`: size; read across a block border; the right bytes; read stops at the
    end; `exists_file`/`exists_dir`.
  - `write_in_place_and_atomic`:
    - a write is read back through the same stream;
    - the phone file has exactly the change;
    - a two-range save is atomic;
    - no temporary file is left.
  - `changed_file_is_read_anew` and `write_stream_ignores_peek`.
  - `dirs_rename_list`:
    - `create_dir_all`;
    - rename into the new folder;
    - no rename between the phone and the PC (`Err`);
    - `list_dir`;
    - a name with `:` is listed mapped.
  - `delete_and_trash`: a temporary file is accepted; the desktop storage refuses trash, so the
    file is kept and still there.
  - `mtime`: the stamp is read from the phone, and the date is put back.
  - `failed_save_leaves_original`:
    - the server stops before `finish`;
    - the save reports an error;
    - the original is untouched;
    - after a restart, a listing removes the half temporary file.
  - `local_paths_unchanged`: a local path gives `LFile::Local`; a local rename works.
- [ ] **Step 2:** Run `cargo test -p tidytag-core fsl`. Expected: FAIL, then implement, PASS.
  Commit `feat(core): file layer for local and phone paths`.

### Task 3: The core on the file layer

**Files:** Modify every core module that touches files: `read.rs`, `write.rs`, `fileio.rs`,
`tags/*_write.rs`, `tags/*` readers, `batch.rs`, `tagremove.rs`, `id3sync.rs`, `scan.rs`,
`rename.rs`, `fileops.rs`, `dirs.rs`, `cover.rs`, `playlist.rs` and `export.rs` (the read side).
`settings.rs`, `decode.rs` and `musicanalysis.rs` stay on `std::fs`: they are PC-only.

**Interfaces:** No signature changes. Paths stay `&Path`, and the bodies call `fsl`.

The phone rules:
- **Scan** (`scanthread`): list a phone folder with `fsl::list_dir`, and call
  `fsl::prefetch_tags` for every 50 files before reading them.
- **Rewriting a file** (`TagUtils.CopyStreamRange`): when both streams are on one phone, call
  `copy_on_phone`; otherwise copy the bytes. Keeping the file date uses
  `fsl::mtime_ms`/`set_mtime_ms` on phone paths.
- **`fileops`:**
  - trash phone files with `fsl::trash`. A refused file gives the error
    `rsTelefonensPapirkurv`;
  - copy/move between the PC and a phone → `rsIkkeMellemPcOgTelefon`;
  - phone to phone: `create_dir_all`, then a phone copy (create + `copy_range`) or a rename.
- **`dirs::list_dirs`** on a phone path: `fsl::list_dir` folders. `has_children` comes from
  one listing per child, as `phonetree.NodeHasChildren`.
- **Guard:** the test `no_std_fs_on_phone_paths` greps the core sources for `std::fs::` and `File::`
  outside an allow-list constant in that test. The list holds `fsl.rs`, `settings.rs`,
  `decode.rs` and `musicanalysis.rs`, plus `#[cfg(test)]` code.

- [ ] **Step 1: Tests:**
  - `tag_scenarios_on_phone_equal_local`:
    - for mp3, flac, m4a and ogg corpus-like files made in the test (the `scenario.rs`
      writers), write scenarios 1–3 on a local copy and on the same file served by the test
      server;
    - the bytes are equal;
    - `remove_tags` is equal too.
  - `rewrite_does_not_upload_audio`: a 5 MB mp3 whose tag must grow sends less than 400 KB
    (`bytes_sent`).
  - `scan_reads_phone_folder`: the scan of a served folder gives the same `TrackDto` fields as
    the local scan.
  - `phone_names_rename`: renaming a file with `?` in its name on the phone, and back.
  - `fileops_rules`: PC↔phone copy is refused with 1.2's text; phone→phone copy works; trash
    refused → the error line.
  - `no_std_fs_on_phone_paths`: the source grep above (a new direct `std::fs` call fails it).
- [ ] **Step 2:** Run the tests. Expected: FAIL. Then migrate module by module, running
  `cargo test --workspace` and the golden tests after each module (Expected: still 0
  mismatches).
- [ ] **Step 3:** Commit per module group, `refactor(core): <modules> through the file layer`.
  The last commit is `test(core): tag writing on phone paths`.

### Task 4: Commands

**Files:** Create `src-tauri/src/phone.rs`. Modify `src-tauri/src/commands.rs` (`list_drives`),
`main.rs` and `renderer/api.js`.

**Interfaces:**
- `list_drives` appends the paired phones as
  `DirEntry { name, path: "\\TidyTag-Phone\<name>", has_children: true }`. A `kind` field,
  `'drive' | 'phone'` (serde), is added to `DirEntry`, and the drives say `'drive'`. 1.2 lists
  phones even when they cannot be reached; the error comes when a phone is opened
  (`OnPhoneError` → the status bar).
- `phone_discover() -> Vec<{ id, name }>`. It runs on `spawn_blocking` and keeps the found
  infos in state for `phone_pair`.
- `phone_pair(index, code) -> Result<bool>`:
  - on success it saves the phone and calls `fsl::reset_phones()`;
  - it refuses while a scan or batch is running (`WriteState`/scan state busy).
- `api.js`: `phoneDiscover()` and `phonePair(index, code)`.

- [ ] **Step 1:** Test `drives_then_phones`: with a temp ini holding one `[Phones]` entry,
  `list_drives` ends with that phone, with `kind: 'phone'` and the prefix path. Run: FAIL, then
  implement, then PASS. Commit `feat: phone commands`.

### Task 5: Renderer — tree, pairing, guards

**Files:** Modify `renderer/tree.js` (the root `kind` and phone icon), `renderer/renderer.js`
and `renderer/icons.js` (a `phone` icon in the house style). Create `renderer/phone.js`.
Modify `index.html`, `smoke.test.js` and `menudata` (if a text is missing, add the unit to
mkmenu at the front).

**Interfaces:**
- `PHONE.isPhonePath(p)` and `PHONE.caption(folder)` → `'TidyTag - ' + t(rsTelefon) + ': ' +
  rest` (`UpdateCaption`). Both are pure and tested in `phone.test.js`.
- `PHONE.addPhone(host)` (`ActAddPhoneExecute`):
  - the wait cursor, then `phoneDiscover`;
  - none → `rsIngenTelefonFundet` under `rsTilfoejTelefon`;
  - else the dialog `AskPhonePairing` (`rsParTelefon`: the list `rsFundneTelefoner`, the code
    field `rsParringskode`, at most 6 characters, large);
  - a wrong code → `rsForkertKode`, then ask again;
  - on success: stop the scan, refresh the tree's roots, and navigate to the phone.
- `aAddPhone` is wired. The guards come back with `rsKunPaaPc` when the open folder is a phone:
  - `aPlay`, *Afspil med*, `aShowInExplorer`, `aPlaylistChecked`, `aPlaylistAll`, `aPlayFolder`,
    `aQuickPlaylist` and `aProperties` (from mainform: ActPlayExecute, PlayWithClick, …,
    ActPropertiesExecute);
  - ReplayGain and BPM/key (phase 7's ruling, now due).
- The window title uses `PHONE.caption`.
- A phone error while expanding or opening a folder goes to the status bar (`PhoneTreeError`).

- [ ] **Step 1:** `phone.test.js`:
  - `isPhonePath` (case-insensitive, `\\TidyTag-Phone\`);
  - `caption` for a phone folder and for a local one;
  - plus the `phone.js` smoke-list entry.
- [ ] **Step 2:** Run `npm test`. Expected: FAIL. Implement, then PASS. Commit `feat(ui): phones
  in the folder tree, pairing and guards`.

### Task 6: Manual check (owner's OK) and docs

- [ ] **Step 1:** With the desktop jar serving a copy folder as *Testtelefon*, check:
  1. *Tilføj telefon...* finds it, and a wrong code then the right code pairs it (into the dev
     ini).
  2. The tree shows it; opening `Music` lists and reads the tags.
  3. Save a tag (in place, and one that grows): 1.2's tagdump on the served file shows it.
  4. Rename a file, trash a file (refused → error line), and copy to the PC (refused).
  5. *Afspil* and *Beregn ReplayGain* say `rsKunPaaPc`.
- [ ] **Step 2:** Only with the owner's OK: pair the real phone and repeat steps 2–3 on a
  copied test folder on the phone.
- [ ] **Step 3:** Update the README with phase 9a and how to run the phone tests. Run
  `npm test` and `cargo test --workspace` (with and without the jar env vars). Expected: all
  green. Commit `docs: TidyTag 2 phase 9a notes`.
