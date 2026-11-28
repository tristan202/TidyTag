# TidyTag 2 — Phase 8: Export/Import Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 1.2's *Eksportér/importér tags...* (Ctrl+Shift+X) works in TidyTag 2:
- export the list to CSV for Excel (semicolon), CSV (comma), text (tab), HTML or XML, with
  chosen columns;
- import tag values from CSV/TXT/XLSX, with a preview before writing.

**Architecture:**
- **Rust core, `export.rs`** (from `exportimport.pas`) handles the file formats:
  - writing a table of strings in the five formats, byte for byte as 1.2;
  - reading a table back: CSV/TXT with separator detection, UTF-8/BOM/cp1252, and XLSX through
    `calamine`.
- **Renderer, pure `exporttools.js`** (also from `exportimport.pas`): the columns, each file's
  cell text, the header mapping, and `PlanImport` (matching rows to files and working out what
  changes). The tracks live in the renderer, so this is where 1.2's in-memory work happens.
- **Renderer, `exportimport.js`** (from `exportimportform.pas`): the dialog with its two tabs.
  Writing goes through the existing `write_tags_batch`.

**Tech Stack:** Rust (tidytag-core, Tauri 2, `calamine` for XLSX, `zip` as a dev-dependency for
the XLSX test file), plain JS renderer (UMD, `node --test`).

**Spec:** `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md` (phase 8 in *Order of
work*; *Other areas*: "Export/import (CSV, text, HTML, XML; CSV/XLSX import) | exportimport,
exportimportform | `export` (`calamine` for XLSX reading)"; *Tests*: `exporttest`). Phase 1–7
plans: `docs/superpowers/plans/`.

## Global Constraints

**Same as 1.2**
- 1.2's units are the specification: `exportimport.pas`, `exportimportform.pas` (+ `.lfm` for
  captions and layout), `mainform.pas` (`ActExportImportExecute`, `TargetItems`, `AllItems`).
  Ports carry `// from: <Pascal name>` comments.
- `tools/exporttest.lpr` holds 1.2's checks. They are ported as they are: the CSV round trip,
  matching, the English headers, the missing-column message, all five formats, XML validity,
  TXT line breaks, and the XLSX cases.
- Export files are byte-identical to 1.2's `ExportFiles`:
  - CSV/TXT: UTF-8 **with** a BOM, CRLF row ends, 1.2's `CsvQuote` rule;
  - HTML/XML: no BOM, 1.2's exact markup.
- Settings keep 1.2's keys and defaults:
  - `[Export]` `Format` 0, `OpenAfter` 1, `Columns` (keys joined with `,`, each followed by
    `,`);
  - `[Import]` `EmptyClears` 0.

  They are saved on *Eksportér...*, on *Skriv tags* and on *Luk*. The default columns are
  `filename, path, title, artist, album, year, track, disc, genre, albumartist, comment,
  duration`.
- **Texts:**
  - All texts are 1.2's Danish strings, looked up with `t()`.
  - Errors from Rust use 1.2's texts (`rsRegnearketHarIntetFoersteArk`,
    `rsDetGamleXlsFormatUnderstoettes`, `rsFilenKunneIkkeLaeses`), as `"<text>|<arg>"` where
    there is a `%s`/`%d`.
  - Add `'exportimportform'` and `'exportimport'` to the **front** of `tools/mkmenu.py`'s unit
    list and regenerate `menudata.js`. The two units then have their own texts in
    `MENUDATA.unitRs` (for example, `rsAlleFilerIListenD` differs between units).
- The import matches against **all files in the list** (`state.items`, 1.2's `AllItems`). The
  export scope is the ticked files, else the selected ones (`TargetItems`), or all files in the
  list.

**Safety**
- Export writes only the file the user picks in the save dialog.
- Import writes tags only after the confirmation `rsSkrivDeImporteredeVaerdierI`. It uses phase
  2's batch writer, which keeps the file date when *Bevar filens dato* is on. Testing is on
  copies under `%TEMP%` with `TIDYTAG_INI`.

**UI automation and commits**
- Phase 3's rules apply: clicks only when TidyTag is in front, and manual checks only with the
  owner's OK.
- Dialog buttons never use `data-act`. Add `exportimport.js` to the smoke test's list.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No push.

## Review Focus

1. **A CSV edited in Excel and saved again.**
   - Danish Excel saves with `;`, and older Excel saves in cp1252 without a BOM. Both read
     correctly, including æøå.
   - A cell with a line break, a quote or a separator survives the round trip.

   Pinned in Task 2 by `csv_round_trip_as_exporttest` and `cp1252_csv_is_decoded`.
2. **Numbers, empty cells and rich text in XLSX.** A number cell `7` reads as `"7"`, not
   `"7.0"`. An empty cell between two filled ones keeps the columns in place. Rich text in
   several runs is joined. Pinned in Task 2 by `xlsx_cells_as_exporttest`.
3. **Matching by file name when two folders have the same name.** The row is marked *Flere
   filer passer* and nothing is written to either file. A path that matches no file is *Ingen
   fil passer*. Pinned in Task 4 by `only file name: english headers and ambiguity`.
4. **A file whose type cannot be saved** (`.dsf`: listed, but neither read nor written) shows
   *Filtypen kan ikke gemmes* and is not written. Pinned in Task 4 by
   `read-only types are not written`.
5. **Write results per row.** After *Skriv tags*, each row says *Gemt* or *Fejl: <reason>*. A
   failed file does not mark the others as failed, even when two failed files share a name.
   Pinned in Task 4 by `write results map by path`.

---

### Task 0: Branch

- [ ] `git checkout -b tidytag2-phase8` from main.

### Task 1: Writing the five formats (Rust core)

**Files:** Create `src-tauri/core/src/export.rs`; modify `src-tauri/core/src/lib.rs`.

**Interfaces:**
- Produces: `pub enum ExportFormat { CsvSemicolon, CsvComma, Txt, Html, Xml }` made from 1.2's `RadioFormat.ItemIndex` (0–4) by `ExportFormat::from_index(i: u32) ->
  Option<Self>`.
- Produces: `pub fn export_bytes(fmt: ExportFormat, headers: &[String], keys: &[String],
  rows: &[Vec<String>]) -> Vec<u8>`.
  - `headers` are the captions, used by CSV/TXT/HTML; `keys` are the XML element names.
  - `rows` hold each file's cell texts, already made by the renderer.
  - The HTML title count is `rows.len()`.
- `// from: CsvQuote, XmlEscape, SaveText, ExportFiles`.

- [ ] **Step 1: Tests in `export.rs`** (from exporttest's `-- CSV` and `-- HTML / XML / TXT`, plus
  exact bytes):
  - `csv_bytes_are_1_2s`:
    - `export_bytes(CsvSemicolon, ["Filnavn","Titel"], ["filename","title"],
      [["a.mp3","Semi;kolon \"citat\""],["b.flac"," mellemrum foran"]])` equals BOM +
      `"Filnavn;Titel\r\na.mp3;\"Semi;kolon \"\"citat\"\"\"\r\nb.flac;\" mellemrum foran\"\r\n"`;
    - a cell ending in a space is quoted too.
  - `txt_replaces_line_breaks_and_tabs`: the cell `"Linje 1\r\nLinje 2\tx"` becomes
    `Linje 1 / Linje 2 x`, with a tab as the separator and a BOM.
  - `html_is_1_2s`: the output starts with `<!DOCTYPE html>\r\n<html lang="da"><head><meta
    charset="utf-8"><title>Musikfiler</title>`. It contains `<h1>Musikfiler (2)</h1>`, `<th>Titel</th>`
    and `Linje 1<br>Linje 2` (the CRLF in a cell becomes `<br>` after escaping). There is no
    BOM.
  - `xml_skips_empty_cells`:
    - the output starts `<?xml version="1.0" encoding="UTF-8"?>\r\n<files>\r\n  <file>\r\n`;
    - a value comes out as `    <title>Semi;kolon &quot;citat&quot;</title>\r\n`;
    - an empty cell writes no element;
    - the output ends `</files>\r\n`.
- [ ] **Step 2:** Run `cargo test -p tidytag-core --lib export`. Expected: FAIL (not defined).
- [ ] **Step 3:** Implement as `ExportFiles`.
- [ ] **Step 4:** Run the same command. Expected: PASS. Commit `feat(core): export to CSV, text, HTML
  and XML`.

### Task 2: Reading a table back (Rust core)

**Files:** Modify `src-tauri/core/src/export.rs` and `src-tauri/core/Cargo.toml` (`calamine` as
a dependency, `zip` under `[dev-dependencies]`).

**Interfaces:**
- Produces: `pub type Table = Vec<Vec<String>>`.
- Produces: `pub fn parse_csv(text: &str) -> Table` (`// from: DetectSeparator, ParseCsv`). It
  skips completely empty lines. Quoted line breaks come back as CRLF.
- Produces: `pub fn decode_text(bytes: &[u8]) -> String`:
  - a UTF-8 BOM is stripped;
  - valid UTF-8 is used as it is;
  - anything else is cp1252 (`Cp1252ToUTF8`), with the 0x80–0x9F table written out.
- Produces: `pub fn read_xlsx(path: &Path) -> Result<Table, String>` through `calamine`'s
  `open_workbook_auto`, first sheet.
  - Cell text: a string as it is; `Float` printed with Rust's `{}` (so `7.0` → `"7"`); `Int`
    as an integer; `Bool` as `"1"`/`"0"`; `DateTime` as the serial number `{}`; `Error` as its
    `#` text; empty as `""`.
  - Rows keep their absolute column positions (`worksheet_range` from A1), so a sheet whose
    first column is empty still lines up as in 1.2.
  - Line breaks are stored as CRLF.
  - No sheet → `rsRegnearketHarIntetFoersteArk`'s text.
- Produces: `pub fn read_table_file(path: &Path) -> Result<Table, String>`
  (`// from: ReadTableFile`):
  - `.xlsx`/`.xlsm` → `read_xlsx`;
  - `.xls` → `rsDetGamleXlsFormatUnderstoettes`'s text;
  - anything else → `parse_csv(&decode_text(..))`.

  An I/O error gives its text.

- [ ] **Step 1: Tests:**
  - `csv_round_trip_as_exporttest`: export 1.2's three items as CSV (semicolon), then
    `read_table_file`. Using the same cells as exporttest's `MakeInfo` items over the columns
    Filnavn, Sti, Mappe, Titel, Kunstner:
    - 4 rows;
    - `T[0][0]=="Filnavn"`, `T[1][4]=="Ærø Ålborg"`, `T[1][3]=="Semi;kolon \"citat\""`;
    - `T[2][3]=="Linje 1\r\nLinje 2"`, `T[2][4]=="漢字"`, `T[3][3]==" mellemrum foran"`.

    Then the TXT file read back gives `T[2][3]=="Linje 1 / Linje 2"`.
  - `separator_is_detected`: the header line alone decides. `"a,b;c,d\nx,y;z,w"` gives 3
    columns (`,`). A tab line wins over both. A `;` inside quotes does not count.
  - `cp1252_csv_is_decoded`: the bytes `b"Titel;Kunstner\r\n\xC6r\xF8;\x80\r\n"` give `"Ærø"` and
    `"€"`.
  - `xlsx_cells_as_exporttest`: write a minimal xlsx in the test with `zip`. It needs
    `[Content_Types].xml`, `_rels/.rels`, `xl/workbook.xml`, `xl/_rels/workbook.xml.rels`,
    `xl/sharedStrings.xml` and `xl/worksheets/sheet1.xml`.
    - Row 1: shared strings `Sti`, `Titel`, `Spor`.
    - Row 2: `C:\a.mp3` (shared), `Titel æøå` (shared), the number `7`.
    - Row 3: `C:\b.mp3`, a rich-text shared string in two runs `Rich` + ` text`, C3 missing, and
      D3 an inline string `inline`.

    Expected:
    - 3 rows;
    - `T[0][0]=="Sti"`, `T[1][1]=="Titel æøå"`, `T[1][2]=="7"`;
    - `T[2][1]=="Rich text"`, `T[2][2]==""`, `T[2][3]=="inline"`.
  - `xls_is_refused`: `read_table_file("x.xls")` errors with 1.2's text (the file does not
    need to exist).
- [ ] **Step 2:** Run `cargo test -p tidytag-core --lib export`. Expected: the new tests FAIL.
- [ ] **Step 3:** Implement. Expected: PASS. Commit `feat(core): reading CSV and XLSX tables`.

### Task 3: Commands

**Files:** Create `src-tauri/src/exportcmd.rs`; modify `src-tauri/src/main.rs` and `renderer/api.js`.

**Interfaces:**
- Produces: `#[tauri::command] export_table(path: String, format: u32, headers: Vec<String>,
  keys: Vec<String>, rows: Vec<Vec<String>>) -> Result<(), String>`.
  - It writes with the same atomic write as `write_file`.
  - The error is `"<file name>: <io error>"`, as `write_file`.
- Produces: `#[tauri::command] read_table(path: String) -> Result<Vec<Vec<String>>, String>`.
  Both run on `spawn_blocking`.
- Produces in `api.js`: `exportTable(path, format, headers, keys, rows)` and `readTable(path)`.

- [ ] **Step 1:** Test `export_then_read_table` in `exportcmd.rs`:
  - export to `%TEMP%\tidytag-export-<pid>\x.csv` through the command function body (a plain
    `fn` the command calls);
  - read it back: same cells;
  - an unknown format index → `Err`.
- [ ] **Step 2:** Run `cargo test -p tidytag exportcmd`. Expected: FAIL, then implement, PASS.
  Commit `feat: export and table commands`.

### Task 4: Columns, cells and the import plan (renderer, pure)

**Files:** Create `renderer/exporttools.js` and `renderer/exporttools.test.js`; modify
`tools/mkmenu.py` and `renderer/menudata.js` (regenerated).

**Interfaces:**
- Consumes: `MENUDATA.fieldCaptions` (37 keys in `TTagField` order), `LIST.formatDuration`,
  `TOOLS.canWriteTags`. Track shape: `{ path, folder, fileName, fileSize, fields, tagTypes, codec,
  hasCover, duration, bitrate, sampleRate }`.
- Produces `EXPORTTOOLS`:
  - **`FIELD_KEYS`:** 1.2's `FieldKeys` in field order: `title artist album year track disc
    genre comment albumartist composer bpm lyrics conductor lyricist origartist remixer label
    catalog isrc copyright encodedby url grouping subtitle mood key sorttitle sortartist
    sortalbumartist sortalbum sortcomposer compilation podcast replaygain_track_gain
    replaygain_track_peak replaygain_album_gain replaygain_album_peak`. They pair one-to-one with
    `Object.keys(MENUDATA.fieldCaptions)`.
  - **`columns(t)`:** `[{ caption, key, kind, field }]` (`AllExportColumns`):
    - `Filnavn/filename`, `Sti/path`, `Mappe/folder`;
    - the 37 fields (caption `t(fieldCaptions[k])`);
    - `Varighed/duration`, `Bitrate/bitrate`, `Samplerate/samplerate`, `Codec/codec`,
      `Størrelse (byte)/size`, `Cover/cover`, `Tag-typer/tagtypes`.
  - **`DEFAULT_COLS`.**
  - **`cellText(tr, col, t)`** (`ExportCellText`):
    - duration through `formatDuration`;
    - bitrate and sample rate are `''` when 0;
    - cover is `t('Ja')`/`t('Nej')`.
  - **`exportTable(items, cols, t)`** → `{ headers, keys, rows }`.
  - **`savedColumns(ini)`** → `Set` of keys (`LoadOptions`; empty or none checked → the
    defaults), and **`columnsIni(keys)`** → `'k1,k2,'`.
  - **`mapHeader(h)`** → `{ kind: 'ignore'|'path'|'fileName'|'field', field }`
    (`NormalizeHeader`, `MapHeader` with the 20 aliases).
  - **`planImport(table, items, emptyClears, t)`** → `{ rows, info }` (`PlanImport`):
    - each row is `{ rowNo, track|null, values, fields: [keys], status, detail }`;
    - status is one of `'change','unchanged','noMatch','ambiguous','notWritable','saved','failed'`;
    - `values` hold only the changed fields;
    - `info` is the header line or the error text.
  - **`changeText(row, t)`** (`ChangeText`: `' / '` for CRLF, 28 characters + `…` over 30,
    `rsTom`).
  - **`summary(rows, t)`** (`ShowImportRows`' two texts) and **`writeItems(rows)`** →
    `[{ path, values, cover: null }]` for the `change` rows.
  - **`applyWriteResult(rows, msg)`:**
    - a `change` row whose path is among `msg.tracks` becomes `saved`;
    - otherwise it becomes `failed`, with the error from `msg.errors` (matched by file name, with
      `''` when absent).

- [ ] **Step 1: Tests**, ported from exporttest with the same three items (`C:\Musik\a.mp3`,
  `C:\Musik\b.flac`, `C:\Andet\a.mp3`):
  - **`import plan as exporttest`:**
    - the round-trip table gives 3 rows, all `unchanged`;
    - after `T[1][3]='Ny titel'` and `T[3][4]=''`: row 0 matches `a.mp3` by path, `title` changes
      to `'Ny titel'`, and the empty artist is ignored;
    - with `emptyClears` the empty artist changes.
  - **`only file name: english headers and ambiguity`:**
    - headers `['Filnavn','Track #','Album Artist']`;
    - `b.flac` is matched, and `track` and `albumArtist` change;
    - `a.mp3` is `ambiguous`;
    - a row with an unknown path is `noMatch`, and its `detail` is the path.
  - **`missing Sti or Filnavn explains`:** `[['Titel','Kunstner'],...]` gives `rows=[]`, and `info`
    contains `Sti`. With no field columns, `info` is
    `rsIngenKolonneoverskrifterSvarerTilTag`.
  - **`read-only types are not written`:** a matched `.dsf` row with a change is `notWritable`,
    and `writeItems` leaves it out.
  - **`write results map by path`:**
    - two `change` rows, `C:\x\a.mp3` and `C:\y\a.mp3`;
    - `msg = { tracks: [{ path: 'C:\\x\\a.mp3' }], errors: [{ file: 'a.mp3', error: 'låst' }] }`;
    - the result is `saved` and `failed`, with detail `'låst'`.
  - **`cells and columns`:**
    - duration 61 → `'1:01'`;
    - bitrate 0 → `''`;
    - cover → `'Ja'`;
    - `columns().length === 47`;
    - `savedColumns('')` equals `DEFAULT_COLS`;
    - `columnsIni(['title','artist'])` → `'title,artist,'`.
- [ ] **Step 2:** Run `node --test renderer/exporttools.test.js`. Expected: FAIL (module
  missing).
- [ ] **Step 3:** Add `'exportimportform', 'exportimport'` to the front of mkmenu's unit list.
  Run `python tools\mkmenu.py`, then implement.
- [ ] **Step 4:** Run `npm test`. Expected: PASS. Commit `feat(ui): export columns and import
  planning`.

### Task 5: The dialog and the action (renderer)

**Files:** Create `renderer/exportimport.js`. Modify `renderer/renderer.js`
(`SECTIONS += 'Export','Import'`, `ACTIONS.aExport`, `ENABLED.aExport`), `renderer/index.html`,
`renderer/styles.css` and `renderer/smoke.test.js`.

**Interfaces:**
- Consumes: `EXPORTTOOLS`, `API.exportTable`, `API.readTable`, `API.openDefault`,
  `window.__TAURI__.dialog`, and `startWrite`/`get`/`save`/`bool` from renderer.js.
- Produces: `EXPORTIMPORT.open({ all, subset, subsetCaption, prefer, host })`. `host` is
  `{ get, save, bool, write(items) → Promise<write-done msg|null>, t }`.

The dialog is `exportimportform.lfm`, laid out as phase 6's wide dialogs.

**Export tab (*Eksport*):**
- the *Format* radio (5 names);
- the *Filer* radio: `subsetCaption` / `rsAlleFilerIListenD`. The first is chosen when `prefer`
  and the subset is not empty (`Execute`);
- *Åbn filen bagefter*;
- *Kolonner:* as a two-column check list, with *Alle*, *Ingen*, *Standard*;
- *Eksportér...*:
  - with no column chosen → `rsVaelgMindstEnKolonne`;
  - the save dialog defaults to the first file's folder and `<folder name>.<ext>`, with a
    filter of the format's name;
  - then `exportTable`;
  - an error → `rsEksportenMislykkedes` plus the text;
  - otherwise open the file (`openDefault`) or show `rsDFilerEksporteretTilS`.

**Import tab (*Import (CSV / XLSX)*):**
- *Fil:* (read-only), *Vælg fil...* (1.2's filter: *Regneark og CSV (\*.xlsx;\*.csv;\*.txt)* and *Alle
  filer (\*.\*)*);
- *Tomme celler rydder felterne*, which re-plans on change;
- the info line (the .lfm's help text until a file is chosen);
- the list with columns *Række*, *Fil*, *Ændringer*, *Status*. The status text is
  `rsAendres`, `rsUaendret`, …, plus `': ' + detail` when the row has a file and a detail;
- the summary;
- *Skriv tags*, enabled when there are `change` rows. It asks `rsImporterTags` /
  `rsSkrivDeImporteredeVaerdierI`, saves the options, then `host.write(writeItems(rows))`,
  `applyWriteResult`, and shows the list again with `rsDFilerGemtDFejl`.
- A read error shows `rsFilenKunneIkkeLaeses + error`, with an empty list.

***Luk*** saves the options and closes. *Luk* and Escape are refused while writing.

**`aExport`** (`ActExportImportExecute`):
- it returns if `!SAVE.canStartBatch(state) || !state.items.length`;
- subset:
  - the checked files, with caption `rsAfkrydsedeFilerD` and `prefer` true;
  - else the selected files, with caption `rsMarkeredeFilerD` and `prefer` = more than one;
- `host.write` is `startWrite(t(rsImporterTags), id => API.writeTagsBatch(items, id), { quiet:
  true })`.

- [ ] **Step 1:** Add `exportimport.js` to the smoke list and run `npm test`. Expected: FAIL (file
  missing).
- [ ] **Step 2:** Implement and wire it. Run `npm test`. Expected: PASS. Commit `feat(ui):
  export/import dialog`.

### Task 6: Manual check (with the owner's OK) and docs

- [ ] **Step 1:** Ask the owner for a hands-off session. On copies in `%TEMP%\tidytag-ex8`
  (mp3, flac, ape), check:
  1. Export in all five formats. The CSV opens in the default program, and the bytes equal 1.2's
     export of the same files (export from 1.2 too and compare with `fc /b`).
  2. Edit the CSV (a title, an empty artist) and import it. The preview shows the changes.
     *Tomme celler rydder felterne* changes the preview. The .ape row is written too (2.0 writes
     APE). *Skriv tags* gives *Gemt*, and 1.2's tagdump shows the new values.
  3. Import an `.xls` file → 1.2's message.
- [ ] **Step 2:** Update the README's TidyTag 2 section with phase 8. Run `npm test` and
  `cargo test --workspace`. Expected: all green.
- [ ] **Step 3:** Commit `docs: TidyTag 2 phase 8 notes`.
