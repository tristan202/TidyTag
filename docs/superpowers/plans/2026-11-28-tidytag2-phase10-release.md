# TidyTag 2 Phase 10: Settings, Installer and Release 2.0.0 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish 2.0. This phase adds:
- the complete *Indstillinger* dialog;
- the file-list options it controls;
- a per-user NSIS installer that replaces 1.2;
- the release script, the README and release 2.0.0.

After that, the Pascal code is removed.

**Architecture:**
- **Settings dialog:** a new renderer module, `renderer/settings.js`. A pure part turns the ini values into the dialog's values and back into a list of ini changes. A DOM part draws 1.2's six tabs and applies the changes through the existing toggles.
- **Installer:** Tauri's NSIS bundle with two files of our own:
  - a custom template, which is Tauri's own template with two changes: the install folder and no "delete app data";
  - a hooks file, which removes 1.2 and sets up the Explorer menu.
- **Release script:** `tools/make-release.ps1` builds with `tauri build` instead of lazbuild/Inno.

**Tech Stack:** Tauri 2 (CLI 2.12.4), Rust, plain JS (`node --test`), NSIS (bundled by Tauri), PowerShell.

**Spec:** `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md` (goal 1 parity, goal 5 shared ini, "Installer and release", phase 10).

## Global Constraints

- Settings file `%LOCALAPPDATA%\TidyTag\tidytag.ini`: same sections and keys as 1.2. It is rewritten round-trip safe, and 2.0 adds no keys of its own.
- "Tauri's NSIS bundle, per user, as in Torrentry. It has the same options as 1.2's Inno installer, among them 'Open in TidyTag' in Explorer."
- "the 2.0 setup finds an installed 1.2 (Inno AppId `{6F1E9C2A…}`) and uninstalls it silently first; it installs to the same per-user place, `%LOCALAPPDATA%\Programs\TidyTag`; it rewrites the Explorer menu keys to point at 2.0."
- "Neither uninstaller ever deletes `%LOCALAPPDATA%\TidyTag` (settings). The NSIS 'delete app data' option is turned off."
- Release files: `TidyTag-2.0.0-setup.exe` and `TidyTag-2.0.0-portable.zip`, plus the Companion APK. `tools/make-release.ps1` builds them.
- Seven languages: da, en, de, es, fr, it, sv. Danish is the source text; new texts go in `languages/src/translations.json`, followed by `python tools/mkstrings.py`.
- **Machine rules:**
  - A dev build never writes the Explorer menu. The installed 1.2 Explorer menu must not change until the user installs 2.0.
  - The installer replaces the user's installed 1.2, so it is run on this PC only with the owner's OK.
  - `%USERPROFILE%\.tidytag\release.properties` is never read or printed by the executor. A signed APK is built by the owner.
  - Tagging, pushing and publishing the GitHub release only happen with the owner's OK.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Work on branch `tidytag2-phase10`.

## Review Focus

1. **Inno's uninstaller still running when 2.0's files are copied.** `unins000.exe` relaunches itself from Temp and returns at once, and it deletes `{app}\TidyTag.exe`, which is the same file as 2.0's. The hook must wait until `unins000.exe` is gone (at most 60 s) before files are copied, and abort with a message if it is still there.
2. **1.2 installed for all users** (HKLM key; uninstall needs admin). The user may refuse the UAC prompt, and then 1.2 is still there. Setup must then stop with a message, not install a second copy beside it.
3. **Cancel in the settings dialog** writes nothing to the ini, and OK with nothing changed writes nothing either.
4. **Players lines:** a line without `=`, or with `=` first, is dropped. Paths with spaces and `=` survive the quoted `Item<N>="..."` form.
5. **List font size 24:** rows grow so text is not cut off. Scrolling and keyboard paging use the same row height.

---

### Task 0: Branch and ledger

- [ ] **Step 1:** `git checkout -b tidytag2-phase10` from `main`. Create the ledger with `sdd-workspace`.

### Task 1: File-list options (1.2's ApplyViewOptions, FileListCustomDrawSubItem)

**Files:**
- Modify: `renderer/list.js` (`cellText` 'filename'; new `displayOptions`, `cellMark`, `rowHeight`)
- Modify: `renderer/renderer.js` (`SECTIONS` + `'FileList'`, `'Tags'`; `ROW` from `rowHeight`; marks in the row HTML; `applyViewOptions()`)
- Modify: `renderer/styles.css` (`.grid-lines` cells, `.mark-low`, `.mark-nov1`)
- Test: `renderer/list.test.js`

**Interfaces:**
- Produces:
  - `LIST.displayOptions`: `{ hideExtensions: false }`, mutable, read by `cellText`;
  - `LIST.cellMark(track, colKey, opts) -> '' | 'mark-low' | 'mark-nov1'`, where `opts = { markLowBitrate, lowBitrate, markNoId3v1 }`;
  - `LIST.rowHeight(fontPt) -> number`.
- Produces in `renderer.js`: `applyViewOptions()`, which reads `[FileList]` (`MarkLowBitrate` default 0, `LowBitrate` default 128, `MarkNoID3v1` default 0, `HideExtensions` default 0, `GridLines` default 0, `FontSize` default 0), sets the options, row height, list and tree font size and grid class, then redraws.

- [ ] **Step 1: Write the failing tests** in `renderer/list.test.js`:

```js
test('hidden extensions show the file name without its extension', () => {
  LIST.displayOptions.hideExtensions = true;
  assert.strictEqual(LIST.cellText({ fileName: 'Song.flac' }, 1), 'Song');
  LIST.displayOptions.hideExtensions = false;
  assert.strictEqual(LIST.cellText({ fileName: 'Song.flac' }, 1), 'Song.flac');
});
test('marks: low bitrate red, MP3 without ID3v1 orange (FileListCustomDrawSubItem)', () => {
  const o = { markLowBitrate: true, lowBitrate: 128, markNoId3v1: true };
  assert.strictEqual(LIST.cellMark({ bitrate: 96 }, 'bitrate', o), 'mark-low');
  assert.strictEqual(LIST.cellMark({ bitrate: 128 }, 'bitrate', o), '');
  assert.strictEqual(LIST.cellMark({ bitrate: 0 }, 'bitrate', o), '');
  assert.strictEqual(LIST.cellMark({ fileName: 'a.MP3', tagTypes: 'ID3v2.3' }, 'filename', o), 'mark-nov1');
  assert.strictEqual(LIST.cellMark({ fileName: 'a.mp3', tagTypes: 'ID3v1 ID3v2.3' }, 'filename', o), '');
  assert.strictEqual(LIST.cellMark({ fileName: 'a.flac', tagTypes: '' }, 'filename', o), '');
  assert.strictEqual(LIST.cellMark({ bitrate: 96 }, 'bitrate', { ...o, markLowBitrate: false }), '');
});
test('row height follows the font size (0 = default)', () => {
  assert.strictEqual(LIST.rowHeight(0), 24);
  assert.strictEqual(LIST.rowHeight(9), 24);
  assert.strictEqual(LIST.rowHeight(14), 33);
  assert.strictEqual(LIST.rowHeight(24), 56);
});
```

Use the real column index of 'filename' from `LIST.COLUMNS` if it is not 1.

- [ ] **Step 2:** Run `npm test`. Expected: FAIL (`cellMark`/`rowHeight` not functions, extension shown).
- [ ] **Step 3: Implement.**
  - `rowHeight(pt)` = `pt ? Math.max(24, Math.ceil(pt * 4 / 3 * 1.75)) : 24`.
  - `ROW` becomes a `let`, set by `applyViewOptions()`. Every use of `ROW` keeps working: render, scroll-into-view and page keys.
  - Mark colours: `.mark-low { color: var(--danger) }`, `.mark-nov1 { color: var(--warn) }`. 1.2 used clRed and RGB(205,102,0); the theme tokens are the 2.0 look.
  - Grid lines: `#list.grid-lines .cell { border-right/bottom: 1px solid var(--border) }`.
  - Font size: the list and the folder tree get `font-size: <pt>pt` when not 0.
  - Call `applyViewOptions()` after `loadSettings()` at start.
- [ ] **Step 4:** Run `npm test`. Expected: PASS. Run the app with `$env:TIDYTAG_INI="$env:TEMP\tidytag-dev.ini"; npm start`. Set `[FileList] FontSize=14, GridLines=1, MarkLowBitrate=1, LowBitrate=320` in the dev ini by hand. Check by eye that the rows grow, the grid shows, low bitrates are red, and paging keys still move one page.
- [ ] **Step 5: Commit** `feat(list): 1.2's file-list options (marks, hidden extensions, grid, font size)`.

### Task 2: The settings dialog (1.2's ActSettingsExecute)

**Files:**
- Create: `renderer/settings.js` (pure part + DOM part, UMD like `phone.js`)
- Create: `renderer/settings.test.js`
- Modify: `renderer/index.html` (script tag), `renderer/renderer.js` (`aSettings` handler, host object)
- Modify: `src-tauri/src/shell.rs`, `src-tauri/src/main.rs`, `renderer/api.js` (Explorer menu commands)
- Modify: `renderer/styles.css` only if the existing `.tabs`/`.tab-page` classes do not fit

**Interfaces:**
- Consumes:
  - `get`, `bool`, `save` and `iniList` from `renderer.js`;
  - `setLanguage(code)`;
  - `covers.toggleAutoResize`;
  - `toggleAutoFitAfterScan`;
  - the subfolder toggle used by `FActSubfolders`;
  - `editGenres`, `editWords`, `manageActions`, `tokenAction`;
  - `GENRES`' quoted rows form `['Item<i>', '"<v>"']`;
  - `applyViewOptions()` from Task 1.
- Produces:
  - `SETTINGS.read(get) -> Opts`, where `Opts` holds:
    - `{ lang, albumArtist, keepDate, id3Unicode, autoResize, maxSide, quality, toJpeg, autoFit, subfolders, markLow, lowBitrate, markNoV1, hideExt, grid, fontSize, fixedStart, startFolder, players: string[], playInternal, extInf, infoMask, fullPaths, plFolder, plName }`;
    - `explorerMenu` and `subfolders` come from live state, not the ini;
  - `SETTINGS.changes(before: Opts, after: Opts) -> [{ sec, key, value }]`, for ini keys only, in 1.2's key spelling;
  - `SETTINGS.parsePlayers(text) -> string[]`;
  - `SETTINGS.show(host) -> Promise<void>`.
- Rust commands:
  - `explorer_menu_state() -> { installed: bool, allowed: bool }`, where `allowed` = `shell::should_refresh_menu_at_start()`, so false in dev builds;
  - `explorer_menu_set(on: bool) -> Result<(), String>`, which returns `Err` when not allowed.
  - Register both in `main.rs`. In `api.js` they are `explorerMenuState`, `explorerMenuSet`.

The ini keys, from `progoptions.pas` and the existing 2.0 code:

| Opt | Section / key | Note |
|---|---|---|
| lang | Main / Language | applied through `setLanguage`, which saves |
| albumArtist | Main / AlbumArtistRule | 0..2 |
| keepDate | Editor / KeepTimestamp | |
| id3Unicode | Tags / ID3Unicode | |
| autoResize | Cover / AutoResize | applied through `covers.toggleAutoResize` when changed |
| maxSide, quality, toJpeg | Cover / MaxSide, Quality, ToJpeg | ranges 50–5000, 1–100 |
| autoFit | View / AutoFitColumns | |
| markLow, lowBitrate, markNoV1, hideExt, grid, fontSize | FileList / MarkLowBitrate, LowBitrate, MarkNoID3v1, HideExtensions, GridLines, FontSize | ranges 8–1000, 0–24 |
| fixedStart, startFolder | Main / FixedStartFolder, StartFolder | the field shows the current folder when empty |
| players | [Players] Item0..n, quoted | written with `API.settingsWriteSection` |
| playInternal | Player / Internal | disabled when the player is not available |
| extInf, infoMask, fullPaths, plFolder, plName | Playlist / ExtInf, InfoMask, FullPaths, Folder, NameMask | empty mask → `%1 - %2`, empty name → `%f` |

Booleans are written as `1`/`0`, as 1.2's `WriteBool`.

- [ ] **Step 1: Write the failing tests** (`renderer/settings.test.js`):

```js
const SETTINGS = require('./settings.js');
const ini = (o) => (sec, key, def = '') => o[`${sec}/${key}`] ?? def;

test('defaults are 1.2\'s', () => {
  const o = SETTINGS.read(ini({}));
  assert.deepStrictEqual([o.lowBitrate, o.fontSize, o.infoMask, o.plName, o.playInternal, o.extInf], [128, 0, '%1 - %2', '%f', true, true]);
});
test('nothing changed writes nothing (Review Focus 3)', () => {
  const o = SETTINGS.read(ini({ 'FileList/LowBitrate': '192', 'Players/Item0': '"mp3=C:\\P\\a.exe"' }));
  assert.deepStrictEqual(SETTINGS.changes(o, structuredClone(o)), []);
});
test('changes use 1.2\'s keys and values', () => {
  const a = SETTINGS.read(ini({}));
  const b = { ...a, grid: true, lowBitrate: 160, infoMask: '', plName: '  ' };
  assert.deepStrictEqual(SETTINGS.changes(a, b), [
    { sec: 'FileList', key: 'LowBitrate', value: '160' },
    { sec: 'FileList', key: 'GridLines', value: '1' },
  ]); // empty masks fall back to the defaults, which did not change
});
test('players: lines need a name before = (Review Focus 4)', () => {
  assert.deepStrictEqual(SETTINGS.parsePlayers('mp3=C:\\Program Files\\x=y.exe\n=bad\nnoequals\n  *=C:\\p.exe  \n'),
    ['mp3=C:\\Program Files\\x=y.exe', '*=C:\\p.exe']);
});
```

Order the `changes` output by the table above, so the test's order is the table's.

- [ ] **Step 2:** Run `npm test`. Expected: FAIL (`Cannot find module './settings.js'`).
- [ ] **Step 3: Implement the pure part** (`read`, `changes`, `parsePlayers`) in `renderer/settings.js`.
- [ ] **Step 4:** Run `npm test`. Expected: PASS.
- [ ] **Step 5: Rust commands.** First write a test in `shell.rs`: `explorer_menu_set(true)` in a test build returns `Err` and writes nothing (debug build = not allowed). Check it with `explorer_menu_installed` on a test `classes` root if the function takes one, like the existing menu tests. Watch it fail, then implement, then run `cargo test -p tidytag shell`.
- [ ] **Step 6: The DOM dialog**, `SETTINGS.show(host)`.
  - `FORMS.modal` with the title `rsIndstillingerTitel`, OK/Annuller, and the tabs below, using the `.tabs`/`.tab-page` pattern of `exportimport.js`.
  - Controls and texts, in 1.2's order:
    - **rsGenerelt:**
      - language radios (`rsAutomatiskWindowsSprog` + `I18N.LANGS`);
      - album artist radios (`rsAlbumkunstnerVedGem`: Ingen/HvisTom/Altid);
      - `rsBevarFilernesDatoVedGem`, `rsID3Unicode`;
      - `rsStifinderMenu`, disabled with a tooltip when `!allowed`;
      - a `rsGenreliste` button.
    - **rsCoverFane:** `rsSkalerStoreCoverAutomatisk`, `rsStoersteSideSetting` + number, `rsJpegKvalitetSetting` + number, `rsKonverterPngTilJpegSetting`.
    - **rsFillisteFane:** `rsTilpasKolonnerEfterMappeskift`, `rsSoegIUndermapper`, `rsMarkerLavBitrate`, `rsGraenseKbit` + number, `rsMarkerUdenID3v1`, `rsSkjulFiltypenavne`, `rsGitterlinjer`, `rsSkriftstoerrelse` + number, and `rsStartmappe` radios (`rsSidsteMappe`/`rsFastMappe`) + text field.
    - **rsOmdoebningOgWeb:** buttons `rsOrdudskiftningerMenu`, `rsAdministrerHandlinger`, `rsDiscogsTokenMenu`.
    - **rsAfspillereFane:** `rsAfspillereHjaelp` text, a textarea with one player per line, `rsAfspilIntern`.
    - **rsPlaylisterFane:** `rsSkrivExtinf`, `rsExtinfTekst` + field, `rsFuldeStier`, `rsPlaylisteMappe` + field, `rsHurtigGemNavn` + field, and the muted `rsPlaylisteVarHjaelp`.
  - The buttons open the existing dialogs on top, as 1.2 did.
  - Number fields clamp to the ranges in the table.
  - **On OK**, apply in 1.2's order:
    1. Write `changes()` with `save`.
    2. Run toggles for `autoResize`, `autoFit` and `subfolders` where they changed; subfolders rescans.
    3. If the Explorer menu changed, call `explorerMenuSet`. On an error, show `rsStifinderMenuFejl` with the text.
    4. Write `[Players]` when `players` changed.
    5. Call `applyViewOptions()`.
    6. Call `setLanguage` last, if the language changed.
  - **On Annuller:** nothing.
  - Wire `aSettings: () => SETTINGS.show(host)` in `renderer.js`.
- [ ] **Step 7:** Run `npm test` and `cargo test --workspace`. Expected: PASS. Then open the dialog in the dev app and change one value per tab. Check the dev ini with `Select-String` after OK, and that Annuller leaves the file's bytes unchanged (`Get-FileHash` before and after).
- [ ] **Step 8: Commit** `feat: the settings dialog (1.2's six tabs)`.

### Task 3: About text for 2.0

**Files:** `languages/src/translations.json`, `renderer/menudata.js` (the two `rs` entries), `renderer/strings.js` (generated), `renderer/renderer.js` (`showAbout`).

- [ ] **Step 1:** Add two new source texts to `translations.json`, with all seven languages written by the executor:
  - `TidyTag - tag-editor og musikorganisator\nLavet med Tauri, Rust og JavaScript.`
  - `Web-data: MusicBrainz (musicbrainz.org), Cover Art Archive og Discogs.`

  The second drops the Lazarus icon credit: 2.0 draws its own line icons. Point the two `rs` keys in `menudata.js` at the new texts, then run `python tools/mkstrings.py`.
- [ ] **Step 2:** Run `npm test`. `strings.test.js` checks every rs text has all languages. Expected: PASS. Check the About box in the dev app in da and en.
- [ ] **Step 3: Commit** `feat: About text for 2.0`.

### Task 4: The installer (NSIS template + hooks)

**Files:**
- Create: `installer/tidytag.nsi` (Tauri's template, two changes)
- Create: `installer/hooks.nsh`
- Create: `tools/installer.test.js`
- Modify: `package.json` (`test` also runs `tools/*.test.js`), `src-tauri/tauri.conf.json`

**Interfaces:**
- `tauri.conf.json` gets:
  - `"mainBinaryName": "TidyTag"`;
  - under `bundle.windows.nsis`: `"template": "../installer/tidytag.nsi"`, `"installerHooks": "../installer/hooks.nsh"`, `"languages": ["Danish","English","German","French","Italian","Swedish","Spanish"]`, `"displayLanguageSelector": false`;
  - `bundle.publisher` `"tristan202"`, `bundle.license`/`licenseFile` `../LICENSE`, `bundle.homepage` `https://github.com/tristan202/TidyTag`.

- [ ] **Step 1: Write the failing test** `tools/installer.test.js`:

```js
const fs = require('fs'), path = require('path'), test = require('node:test'), assert = require('node:assert');
const nsi = fs.readFileSync(path.join(__dirname, '..', 'installer', 'tidytag.nsi'), 'utf8');
const hooks = fs.readFileSync(path.join(__dirname, '..', 'installer', 'hooks.nsh'), 'utf8');
const conf = JSON.parse(fs.readFileSync(path.join(__dirname, '..', 'src-tauri', 'tauri.conf.json'), 'utf8'));
test('per user into Programs\\TidyTag, never the settings folder', () => {
  assert.match(nsi, /StrCpy \$INSTDIR "\$LOCALAPPDATA\\Programs\\\$\{PRODUCTNAME\}"/);
  assert.doesNotMatch(nsi, /StrCpy \$INSTDIR "\$LOCALAPPDATA\\\$\{PRODUCTNAME\}"/);
});
test('no "delete app data" in the uninstaller', () => {
  assert.doesNotMatch(nsi, /DeleteAppData/);
  assert.doesNotMatch(nsi + hooks, /RmDir \/r "\$LOCALAPPDATA\\(\$\{PRODUCTNAME\}|TidyTag)"/i);
});
test('hooks: remove 1.2 and wait for it, Explorer menu on/off', () => {
  assert.match(hooks, /\{6F1E9C2A-4B7D-4E59-9D3A-2C8B1F0E7A41\}_is1/);
  assert.match(hooks, /\/VERYSILENT \/SUPPRESSMSGBOXES \/NORESTART/);
  assert.match(hooks, /unins000\.exe/); // waits until it is gone
  assert.match(hooks, /--explorer-menu=on/);
  assert.match(hooks, /--explorer-menu=off/);
});
test('config points at both files', () => {
  const n = conf.bundle.windows.nsis;
  assert.strictEqual(n.installMode, 'currentUser');
  assert.strictEqual(n.template, '../installer/tidytag.nsi');
  assert.strictEqual(n.installerHooks, '../installer/hooks.nsh');
  assert.strictEqual(conf.mainBinaryName, 'TidyTag');
});
```

- [ ] **Step 2:** Run `npm test`. Expected: FAIL (`ENOENT installer/tidytag.nsi`).
- [ ] **Step 3: The template.**
  - Fetch Tauri's own `crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi`: at the bundler version that CLI 2.12.4 ships, it is `https://raw.githubusercontent.com/tauri-apps/tauri/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi`. If the tag differs, find it in the CLI's CHANGELOG.md. Save it as `installer/tidytag.nsi`.
  - Change exactly two things, each marked `; TidyTag:`:
    1. the `currentUser` default `StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"` becomes `"$LOCALAPPDATA\Programs\${PRODUCTNAME}"`;
    2. the uninstaller's "delete app data" checkbox, its variable and the `RmDir` lines it guards are removed.
  - Leave everything else as Tauri has it.
- [ ] **Step 4: The hooks** (`installer/hooks.nsh`).
  - `NSIS_HOOK_PREINSTALL`:
    1. Note whether the Explorer menu exists: `HKCU\Software\Classes\Directory\shell\<VERB_KEY>`, where `VERB_KEY` is the value from `src-tauri/src/shell.rs`.
    2. Note whether this is a fresh install: no 1.2 uninstall key and no `$INSTDIR\TidyTag.exe`.
    3. Look for `Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1E9C2A-4B7D-4E59-9D3A-2C8B1F0E7A41}_is1`, first in HKCU, then in HKLM. If it is found, run its `UninstallString` with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` and wait until `<InstallLocation>\unins000.exe` no longer exists (poll every 500 ms, at most 60 s).
    4. If it still exists, or the key is still there, show a message box that 1.2 could not be removed (in the installer's language: add a `LangString` per language) and `Abort`.
  - `NSIS_HOOK_POSTINSTALL`: if the menu existed or it is a fresh install (1.2's task was checked by default), run `ExecWait '"$INSTDIR\TidyTag.exe" --explorer-menu=on'`.
  - `NSIS_HOOK_PREUNINSTALL`: run `ExecWait '"$INSTDIR\TidyTag.exe" --explorer-menu=off'`.
- [ ] **Step 5:** Run `npm test`. Expected: PASS.
- [ ] **Step 6:** Run `npm run dist`. Expected: `src-tauri\target\release\bundle\nsis\TidyTag_2.0.0_x64-setup.exe` is made without NSIS errors. **Do not run it** (Task 5).
- [ ] **Step 7: Commit** `feat(installer): per-user NSIS that replaces 1.2`.

**Ruling recorded here:** Tauri's NSIS has no task page, so 1.2's "Explorer menu" check box becomes "keep what the user had; on for a fresh install". The menu is switched in Settings > Generelt. Cost if wrong: one more custom page in the template.

### Task 5: Release script and the installer test

**Files:** `tools/make-release.ps1` (rewritten), `.gitignore` (`release/` if not there).

- [ ] **Step 1: Rewrite `make-release.ps1`**, keeping the structure and messages of the 1.2 script.
  - The version comes from `package.json`. Throw if `src-tauri/Cargo.toml` `version` differs.
  - Throw if `TidyTag.exe` from `src-tauri\target\release` is running.
  - Run `npm run dist`.
  - Check `(Get-Item src-tauri\target\release\TidyTag.exe).VersionInfo.ProductVersion` starts with the version.
  - Copy the NSIS setup to `release\TidyTag-<v>-setup.exe`.
  - Portable zip `release\TidyTag-<v>-portable.zip` with `TidyTag.exe`, `LICENSE.txt` and `README.md`.
  - The Companion part stays as it is, plus a `-NoApk` switch that skips it.
  - Finish with the SHA-256 list.
- [ ] **Step 2:** Run `powershell -ExecutionPolicy Bypass -File tools\make-release.ps1 -NoApk`. Expected: both files listed with sizes and hashes, and the zip holds the three files (`Expand-Archive` to `%TEMP%\tt2-portable`, then list it).
  - **Do not start the release exe** before Step 3: a release build refreshes the Explorer menu at start, so it would repoint the installed 1.2 menu at itself.
- [ ] **Step 3: Installer test on this PC. Stop and ask the owner first.**
  - It uninstalls the installed 1.2 and puts 2.0 in its place.
  - With an OK: note the Explorer menu entry's command (`reg query`) and back up `%LOCALAPPDATA%\TidyTag\tidytag.ini` to `%TEMP%` first. Then run the setup.
  - Check:
    - `%LOCALAPPDATA%\Programs\TidyTag\TidyTag.exe` is 2.0, and `unins000.exe` is gone;
    - 1.2's uninstall key is gone;
    - the Explorer menu points at the new exe;
    - `tidytag.ini` has the same hash as the backup until TidyTag is started.
  - Then uninstall 2.0 from Settings > Apps and check `%LOCALAPPDATA%\TidyTag` is still there and the menu entry is removed. Reinstall 2.0 afterwards.
- [ ] **Step 4: Commit** `build: make-release.ps1 for Tauri`.

### Task 6: README for 2.0 and removing the Pascal code

**Files:**
- Modify: `README.md`, `.gitignore`, `package.json` (if it names Pascal paths)
- Delete:
  - `src/` (all `.pas`/`.lfm`);
  - `TidyTag.lpi`, `TidyTag.lpr`, `TidyTag.res`, if present;
  - `tools/*.lpr`;
  - the corpus scripts that call 1.2's tools (`tools/make-*-corpus.ps1`);
  - `tools/mkpot.py` and `tools/addtranslations.py` only if they serve the `.po` files alone;
  - `installer/tidytag.iss`;
  - `languages/*.po`, `languages/*.pot`;
  - `bin/`, if tracked.

- [ ] **Step 1:** Run `git grep -n -I -E "\.pas|\.lpr|lazbuild|\.po\b|bin\\\\"` outside `docs/`. Every hit in kept code or scripts gets fixed or is itself on the delete list. The golden tests stay: they read an existing corpus from `TIDYTAG_CORPUS` and skip without it. Their doc comments say the corpus was made by 1.2.0's tools (git tag `v1.2.0`).
- [ ] **Step 2: Rewrite the README** for 2.0:
  - Install, using the setup, which replaces 1.2 and keeps settings; or the portable zip.
  - Features: the 1.2 list stays, as it is the parity checklist.
  - Build: `npm install`, `npm start`, `npm test`, `cargo test --workspace` in `src-tauri`, and `tools\make-release.ps1`.
  - The phone test env vars.
  - The phase notes are folded into one "History" paragraph.
  - Remove the Lazarus build section and the Pascal test-tool table.
- [ ] **Step 3:** Delete the files. Then run `npm test`, `cargo test --workspace` and `npm run dist`. Expected: all PASS, and the build works.
- [ ] **Step 4: Commit** `chore: remove the Pascal code (1.2 lives on in tag v1.2.0)` and `docs: README for 2.0`.

### Task 7: Release 2.0.0 (owner's steps)

- [ ] **Step 1:** Final whole-branch review, as executing-plans says. Then merge to `main` and push, **each only with the owner's OK**.
- [ ] **Step 2:** The owner runs `tools\make-release.ps1` without `-NoApk`, so the APK is signed with their key.
- [ ] **Step 3:** **With the owner's OK:** tag `v2.0.0` and create the GitHub release with `gh release create`. Attach the three files and use the SHA-256 list as notes. Release 1.2.0 stays.

---

## Rulings made while planning

- **`--selftest` is not carried over.** The spec asks for it "in the same form". 1.2's version drives the main form end to end (filter, covers, rename/undo, extensions, playlists, ReplayGain, copy/move). In 2.0 each of these steps is covered by unit and golden tests that run on every `cargo test`/`npm test`, and the renderer has no headless mode to drive. Cost if wrong: a `--selftest` that scripts the renderer, about one task.
- **The About text names Tauri/Rust/JavaScript and drops the Lazarus icon credit.** This settles the open question from earlier phases.
- **Mark colours use the theme's `--danger`/`--warn`**, not 1.2's exact RGB, to follow goal 2's look.
