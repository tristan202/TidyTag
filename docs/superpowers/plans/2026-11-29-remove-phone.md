# Remove a paired phone — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** right-click a phone in the folder tree to remove it, and stop same-name duplicates from building up.
**Architecture:** the core already has `forget(name)`. This adds a command and a tree right-click menu, and `save_paired` replaces same-name entries.
**Tech Stack:** Rust (`tidytag-core`, `tidytag`), plain JS renderer (`node --test`).
**Spec:** `docs/superpowers/specs/2026-11-29-remove-phone-design.md`

## Global Constraints
- Tests never touch the user's `tidytag.ini`. Use `set_phone_settings_file` with a scratch ini, as the existing tests do.
- Texts: `menudata.js` holds the action and the RS entries (Danish). `languages/src/translations.json` holds the other 6 languages (indent 1, CRLF, no trailing newline). Then `python tools/mkstrings.py`.
- The menu text is "Fjern telefon...". The confirm text is "Fjern %s fra TidyTag? Den skal parres igen for at kunne bruges.", and its title is "Fjern telefon".

## Review Focus
1. A second entry with the same name but another id is replaced on pairing, not added (Task 1 test).
2. Removing one name leaves other phones untouched (Task 1 test).
3. A removal while a save runs is refused by the write lock, not raced (Task 2: `writes.claim()`).
4. Removing the phone whose folder is open leaves no dead folder open (Task 3: goes to `C:\`).
5. Every new text has all 7 languages (Task 3, `menu.test.js` translation check).

### Task 1: core — same-name entries are replaced
**Files:** `src-tauri/core/src/phone/client.rs` (`save_paired`, plus tests in `mod tests`).
- [ ] **Test** `save_paired_replaces_a_same_name_phone`:
  - Use a scratch ini, then `save_paired(&PhoneInfo{id:"old",name:"Pixel",..},"t1")`, then `save_paired(&PhoneInfo{id:"new",name:"pixel",..},"t2")`, then `save_paired(&PhoneInfo{id:"x",name:"Other",..},"t3")`.
  - `read_paired()` ids equal `["new","x"]`.
  - `forget("PIXEL")` leaves `["x"]`.
- [ ] Run `cargo test -p tidytag-core save_paired_replaces`. Expected: FAIL (`old` still there).
- [ ] **Implement:** in `save_paired`, remove the keys whose name (the first `|` field) equals `info.name` case-insensitively and whose id differs, before `set`.
- [ ] Run `cargo test -p tidytag-core`. Expected: PASS. **Commit** `fix(phone): a new pairing replaces a same-name phone`.

### Task 2: app command `phone_forget`
**Files:** `src-tauri/src/phone.rs`, `src-tauri/src/main.rs` (register), `renderer/api.js` (`phoneForget(name)`).
**Interfaces:** produces `phone_forget(name: String) -> Result<(), String>` and `API.phoneForget(name) -> Promise`.
- [ ] Implement as described in the spec. There's no unit test, because it only wires `claim` + `forget` + `reset_phones`. Run `cargo build` and `cargo test --workspace`; the app tests run with `--test-threads=1`, because of the known parallel crash. **Commit** `feat(phone): phone_forget command`.

### Task 3: renderer — right-click Remove phone
**Files:** `renderer/tree.js` (`contextmenu` on nodes → `window.TREE.onPhoneMenu?.(n, ev)` for `kind === 'phone'`), `renderer/renderer.js` (the handler and the `aRemovePhone` action), `renderer/menudata.js` (action `aRemovePhone`, `RS.rsFjernTelefon`, `RS.rsFjernTelefonSpm`), `languages/src/translations.json`, `renderer/strings.js` (generated).
- [ ] **Test** in `renderer/menu.test.js` (or extend its existing translation check): `aRemovePhone` exists in `MENUDATA.actions`, and its text and both RS texts have all 7 languages. Run `npm test`. Expected: FAIL.
- [ ] **Implement** the action:
  - `DIALOG.confirm(t(RS.rsFjernTelefon), t(RS.rsFjernTelefonSpm, name))`.
  - On yes, `await API.phoneForget(name)`.
  - If `state.folder` starts with the phone node's path, `navigate('C:\\')`.
  - `await TREE.reload()`.
  - Errors go to the status bar.
- [ ] Run `npm test`. Expected: PASS. **Commit** `feat: remove a paired phone from the folder tree`.
- [ ] **Check in the app:** run the dev app with the scratch ini (`$env:TIDYTAG_INI`), with a fake `[Phones]` entry that has no real token. Right-click the phone, remove it, and confirm it's gone. Only with the TidyTag window in front and the owner hands-off.
