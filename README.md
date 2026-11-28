# TidyTag

A tag editor and music organizer for Windows, written in Lazarus / Free Pascal. It is inspired by
the feature set of Tag&Rename 3.9.15, which is no longer maintained. TidyTag is an independent
clean-room implementation that contains no code or artwork from Tag&Rename, and it is not affiliated
with Softpointer. See [docs/missing-features.md](docs/missing-features.md) for how the two compare.

The user interface is available in English, Danish, German, French, Italian, Swedish and Spanish.
The source code comments are in English; the source language of the UI texts is Danish (see
[Translations](#translations)).

## Download
Get the latest version from [Releases](https://github.com/tristan202/TidyTag/releases):
- `TidyTag-<version>-setup.exe` installs TidyTag (for you only, or for all users) with a Start menu
  entry and an uninstaller.
- `TidyTag-<version>-portable.zip` runs without installation: unpack it anywhere and start
  `TidyTag.exe`.

Settings are kept in `%LOCALAPPDATA%\TidyTag` in both cases. The program is not code-signed, so
Windows SmartScreen may warn about an unknown publisher the first time.

## Features

### File list and browsing
- Folder tree and a fast virtual file list with 23 columns; click a column header to sort, with
  secondary sort, random order and "fit column widths".
- Tags are read in a background thread (optionally including subfolders), so the window never freezes.
- Address bar with history, favourites, new folder, tag-type filter, and a search filter on one field
  or all fields ("whole words", "match case"). The status bar shows count and playing time for all,
  selected and checked files.
- Check boxes (☑ column): most tools work on the checked files, otherwise on the selected ones.
- Copy/paste tags (Ctrl+Shift+C/V, choose which fields to paste), play a file or the whole folder
  (optionally with a chosen player per file type), show in Explorer, Windows properties (Alt+Enter),
  move files up/down for a manual order, delete to the Recycle Bin, copy/move to a folder, change the
  extension (.mp4 → .m4a, → .m4b audiobook and back, with undo).
- Optional colours: low bitrates in red, MP3 files without ID3v1 in orange; grid lines, hidden file
  extensions, font size, a fixed start folder, a "Recent folders" menu, expand/collapse folders.
- Playlists (.m3u8/.m3u) with configurable #EXTINF text, relative or full paths, a playlist folder and
  a quick save without a dialog.
- Tag directly on an Android phone with the TidyTag Companion app (`TidyTag-Companion-<version>.apk`
  on the release page, Android 11 or newer). The app is one screen of cards:
  - **Status**: a switch and a dot that turns green ("Ready") when the app is on, with the phone's
    address on the network.
  - **Access**: shown only while something is missing. Step 1 gives access to the files, step 2 to
    Android's trash, each with its own button.
  - **Pairing code**: six large digits, shown only while TidyTag can pair. In TidyTag choose
    File > Add phone... and type the code; keep the phone's screen on meanwhile.
  - **Paired PCs**: each PC with a Remove button.

  <img src="docs/images/companion-app.png" alt="TidyTag Companion: status, pairing code and paired PCs" width="420">

  The colours follow the phone's light or dark mode. The app speaks English, Danish, German, Spanish,
  French, Italian and Swedish: it follows the phone's language, or pick one on the app's own
  Language card (Android 13 or newer). Once paired, the phone appears in TidyTag's folder tree beside the
  drives.
  - Tags, covers, renames and moves work directly on the phone's files over Wi-Fi. Only the bytes
    that are needed travel: listing a folder reads the tag parts, a save sends only the changed bytes,
    and when a tag has to grow the phone copies the audio itself.
  - "Delete files" moves files to Android's trash, where they can be restored for about 30 days.
  - After every change the phone's music library is updated, so music apps show the new tags.
  - BPM/key, ReplayGain and playback work on PC files only.
  - Known limit of version 1: the connection is plain HTTP on the local network, protected by the
    pairing token but not encrypted. Use it on your own Wi-Fi.
- Android phones over USB without the app: File > Open folder on phone copies a folder from the phone (or any device
  without a drive letter) to a working copy; everything works as usual, and changed, renamed or moved
  files are sent back automatically a few seconds after each save, through Windows' own copying.
  Nothing is ever deleted on the phone. Unsent changes are sent when the folder is left or TidyTag
  closes.
- "Open in TidyTag" in the Explorer context menu for folders, drives, folder backgrounds and audio
  files (chosen in the installer or in Settings, per user). Selected files open in their folder and are
  selected; when TidyTag is already running, the files go to that window instead of a new one. On
  Windows 11 the entry is under "Show more options".

### Editing tags
- **Tag editor** for one file: all common fields plus lyrics, conductor, lyricist, original
  artist, remixer, label, catalog number, ISRC, copyright, encoded by, URL, grouping, subtitle, mood,
  key, five sort fields, "part of a compilation", "podcast" and ReplayGain; cover pictures
  (add/remove/save), "Save and previous/next", "Keep file date".
- **Multi-file tag editor**: common values are shown, differing values appear as hints; only ticked
  fields are saved. Replace or remove the cover in all files.
- **Tag tools**: swap artist/title/album or any two fields, copy one field to another, clean up spaces,
  artist name tools ("The Beatles" ↔ "Beatles, The", "Carl Nielsen" ↔ "Nielsen, Carl"),
  ID3v1 ↔ ID3v2 sync for MP3, automatic album artist on save, and **remove tags**.
- **Track numbers**: format existing numbers (`7`, `07`, `007`, `7/12`, `07/12`) or number files in
  list order (start number, restart per folder).
- **Cover tools**: embed the folder's folder.jpg/cover.jpg, save embedded covers as folder.jpg,
  delete folder covers, resize covers in files and folders (largest side, JPEG quality, PNG → JPEG),
  optional automatic resizing on save.

### Renaming
- **Rename files** from tags with a mask (`%1 - %2`; `%1\%3\%6 - %2` creates folders), case
  conversion, spaces → `_`, two-digit track numbers, live preview (unchanged / missing field / already
  exists / duplicate), and **undo** (also removes folders that became empty).
- **Tags from file name** with a mask (`%6 - %1 - %2`, `%d` skips a part, `\` uses folder names).
- **Rename folders** from tags (`%1 - %4 - %3`, `%f` = current name), with undo.
- Rename a single file or folder by hand (F6), with "previous/next" and undo.
- Mask editor with saved masks; around 30 variables, including release date, bit depth, encoder,
  sample rate and a random number.
- **Rename actions**: named presets with a file mask and/or a folder mask, run from the Tools menu.
- **Word replacements**: text to replace and words with a fixed spelling (AC/DC, ABBA) for every rename.

### Online lookup
- **MusicBrainz**: search by artist and album, pick a release (date, country, format, label, catalog
  number). Files are matched by disc/track number or by order, and the chosen fields plus the front
  cover from the Cover Art Archive are written. The 1-request-per-second limit is respected.
- **Find the album of a single song**: enter artist and song instead of album. The results show one
  row per album with the original studio album first (then singles, compilations, live), and the
  file is matched to the right track by its title.
- **Batch lookup**: select several files and press Ctrl+W. TidyTag asks whether they are albums or
  loose songs and shows one lookup per album or per file. Each lookup searches by itself; "Write
  tags" saves and moves on to the next, with "Skip" and "Stop" in between.
- **Discogs** as a second source in the same dialog. Searching needs a personal token
  (discogs.com > Settings > Developers), which is stored only in the local settings file.
- Networking uses Windows' WinInet, so no OpenSSL DLLs are needed.

### ReplayGain 2.0
- Tools > ReplayGain measures loudness according to EBU R128 / ITU-R BS.1770-4 (-18 LUFS reference,
  sample peak) and writes track and album gain. An album is the files in one folder with the same
  album name. Several files are measured at once on worker threads.
- No external programs: WAV/AIFF are read directly, everything else is decoded by Windows Media
  Foundation (MP3, AAC/ALAC, WMA, FLAC). Ogg, Opus, APE, WavPack, Musepack and OptimFROG need a
  codec installed in Windows.
- Opus files get `R128_TRACK_GAIN`/`R128_ALBUM_GAIN` (RFC 7845). "Remove tags" keeps ReplayGain values.
- Tools > BPM and key analyses the audio (no external programs, same decoding as ReplayGain) and
  writes the BPM and key fields. The tempo is searched within a one-octave range you choose
  (85-170, 100-200 for drum & bass, 70-140 for hip-hop ...), so half/double tempo is avoided, and is
  refined over the whole track to about ±0.05 BPM; tracks whose tempo changes are listed afterwards.
  Keys are written as musical notation (Am, F#), Camelot (8A, 2B) or Open Key (1m, 7d), and existing
  keys in any of these notations can be converted to the chosen one.

### Export and import
- Export to CSV (Excel: semicolon + BOM), CSV (comma), text, HTML and XML with selectable columns.
- Import from CSV/XLSX with a preview, matched on path or file name.

### Supported formats
| Format | Read | Write | Tags |
|---|---|---|---|
| MP3 | ✓ | ✓ | ID3v2.2/2.3/2.4, ID3v1, APEv2; duration/bitrate incl. VBR (Xing/Info/VBRI) |
| FLAC | ✓ | ✓ | Vorbis comments, pictures |
| Ogg Vorbis, Opus | ✓ | ✓ | Vorbis comments (new pages, sequence numbers and CRCs on write) |
| Ogg FLAC | ✓ | – | Vorbis comments |
| MP4 / M4A / M4B (AAC, ALAC) | ✓ | ✓ | iTunes atoms, incl. freeform `----` items; chunk offsets are fixed when audio moves |
| WAV, AIFF/AIFC | ✓ | ✓ | ID3 chunk, RIFF LIST/INFO, AIFF text chunks |
| Monkey's Audio, WavPack, Musepack (SV7/SV8), OptimFROG | ✓ | ✓ | APEv2 (+ ID3v1) |
| WMA / ASF | ✓ | ✓ | Content Description, WM/* attributes, Metadata Library (large pictures) |

When writing, fields TidyTag does not edit (MusicBrainz IDs, iTunes data, and so on) are kept
unchanged. Tags are rewritten in place when there is room (padding / `free` atoms); otherwise a
temporary file replaces the original.

### Other
- Settings dialog (Ctrl+Alt+O) for language, album artist rule, keeping file dates, ID3v2 text
  encoding, cover resizing, the file list, players, playlists, word replacements, rename actions and
  the Discogs token. A genre list editor hides standard genres and adds your own.
- Settings are stored in `%LOCALAPPDATA%\TidyTag\tidytag.ini`. Settings from the program's former
  working name, TagKlon, are copied over automatically on first start.
- Windows adapt to longer translated texts (wider buttons, fields that move).

## Requirements
- Windows 10 or 11, 64-bit. Windows "N" editions need the Media Feature Pack for ReplayGain
  measurement of compressed formats.
- To build: [Lazarus](https://www.lazarus-ide.org/) 4.x with Free Pascal 3.2.2 (64-bit).

## Building
```
C:\lazarus\lazbuild.exe TidyTag.lpi
```
The result is `bin\TidyTag.exe`. The project can also be opened in the Lazarus IDE (`TidyTag.lpi`).
The program finds its `languages\` folder next to the exe or in `..\languages`.

Note: `lazbuild` does not rebuild a form when only its `.lfm` file has changed. Save the matching
`.pas` file as well.

The toolbar icons are linked from the precompiled `res\icons.res`. After changing `res\icons.rc` or the
PNG files in `res\icons`, run `powershell -ExecutionPolicy Bypass -File tools\make-icons-res.ps1`
(FPC 3.2.2 cannot compile `.rc` files when the project path contains spaces).

### TidyTag 2 (in progress)
TidyTag 2 is the same program rebuilt with Tauri 2, with the look of the owner's other apps. The
design is `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md`.

**Done so far:**
- **Phase 1:** the window, folders, file list and reading tags in every format.
- **Phase 2:** writing tags in every format. The *Multi-fil-tag-editor* tab can now save. The
  writers are ports of 1.2's, and every file they write is byte for byte what 1.2 writes for the
  same edit.
- **Phase 3:** the editing tools:
  - the tag editor (*Rediger tag*, Enter or a double-click) and *Rediger flere filer*;
  - copy and paste of tags, the field tools and the artist name tools;
  - *Spornumre*, MP3 tag sync and *Fjern tags*;
  - the cover tools, and pictures dragged onto the cover panels.

  Removing tags is also byte for byte what 1.2 does.
- **Phase 4:** renaming:
  - files from tags (the *Omdøb filer* tab and its preview dialog);
  - tags from the file name (the tab and its preview dialog);
  - folders from tags;
  - one file or folder by hand (F6);
  - rename actions, word replacements and the mask editor;
  - undo (Ctrl+Z).

  The rename engine gives the same names as 1.2 for every case in the rename cross-check. One
  difference is deliberate: 1.2 turns characters outside Windows-1252 (such as 漢字) into `?` and
  then cannot rename the file, while 2.0 keeps them.
- **Phase 5:** file operations:
  - the Recycle Bin, copy/move to a folder, new folder, deleting folder covers;
  - *Skift filtype* (`.mp4 → .m4a` and so on), which Ctrl+Z undoes;
  - the filter row, *Find / filtrér*, hiding files, manual and random order, fitting the columns;
  - playlists, the built-in player (Media Foundation) and *Afspil med*;
  - *Vis i Stifinder*, *Egenskaber*, *Seneste mapper*, and expanding and collapsing the tree;
  - *Åbn i TidyTag* from Explorer (single instance), the genre list, *Tastaturgenveje* and *Om
    TidyTag*.

  `tidytag.exe --explorer-menu=on|off` sets up or removes the Explorer menu (the installer's
  switch). Only a release build refreshes the menu at start, so a dev build never takes over the
  menu of an installed TidyTag.
- **Phase 6:** *Web-opslag* on MusicBrainz and Discogs (one album, one song, or several albums or
  songs in a batch), pairing the files with the release's tracks, the front cover in the files
  or as folder.jpg, and *Discogs-token...*. The parsers are tested offline on 1.2's own JSON from
  `tools\webtest.lpr`. A live search can be tried by hand with
  `cargo test -p tidytag-core --lib live_musicbrainz_search -- --ignored`.
- **Phase 7:** *Beregn ReplayGain* (track and album gain, ReplayGain 2.0 at -18 LUFS), *Fjern
  ReplayGain*, *Find BPM og toneart* and *Skriv toneart om*. Files are decoded through Windows'
  Media Foundation (WAV and AIFF directly) and measured on several threads, with progress and
  *Annuller*. The numbers are cross-checked against 1.2 (see *Analysis cross-check* below).
- **Phase 8:** *Eksportér/importér tags...* (Ctrl+Shift+X): export the list to CSV for Excel,
  CSV, tab text, HTML or XML with chosen columns (byte for byte as 1.2), and import tag values
  from CSV/TXT/XLSX with a preview before writing. XLSX is read with `calamine`; CSV files saved
  by older Excel in cp1252 are read too.
- **Phase 9a:** phones with TidyTag Companion over Wi-Fi: *Tilføj telefon...* pairs a phone, which
  then shows in the folder tree; its files are read, tagged, renamed and trashed in place through
  the file layer (`core/src/fsl.rs`), as 1.2's `filelayer.pas`. Actions that only work on the PC
  say so on a phone folder.
- **Phase 9b:** phones over USB without the app (*Åbn mappe på telefon...*), as 1.2's
  `phonesync.pas`: the folder is copied to a working copy under `%LOCALAPPDATA%\TidyTag\Phone`,
  and changes, renames and moves are sent back through the Windows shell (`IFileOperation`) every
  two seconds, when the folder is left and before TidyTag closes. The working copy's
  `.tidytag-phone.txt` has 1.2's format, so a working copy made by 1.2 opens in 2.0. Code in
  `core/src/phone/usb/`; the tests use ordinary folders as the "phone".

**Layout:**
- `src-tauri/core/`: the engine, without UI. It holds the tag readers ported from the Pascal units,
  the folder scan, and the settings file.
- `src-tauri/src/`: the Tauri commands.
- `renderer/`: plain JavaScript, no framework.

**Running it.** It needs Node.js and Rust:
```
npm install
npm start
```
For trying it out, point it at a copy of the settings file instead of the real one:
```
$env:TIDYTAG_INI = "$env:TEMP\tidytag-dev.ini"; npm start
```

**Tests:**
```
npm test
cd src-tauri; cargo test --workspace
```

**Cross-check against 1.2.** This compares 2.0's reading with 1.2's:
1. Build 1.2's `bin\tagdump.exe` and `bin\tagset.exe` (see *Development and test tools*).
2. Make a test corpus of **copies**:
   ```
   powershell -File tools\make-corpus.ps1 -Source <folders with music>
   ```
3. Run the cross-check:
   ```
   $env:TIDYTAG_CORPUS = "$env:TEMP\tidytag-corpus"; cargo test -p tidytag-core --test golden
   ```

Every file must read the same as in 1.2's `tagdump --json`.

**Write cross-check.** After the corpus is made, let 1.2 run tagtest's three write scenarios on every
file and then *Fjern tags* (step `s3`). Then compare 2.0's result byte for byte after each step:
```
powershell -File tools\make-write-corpus.ps1
$env:TIDYTAG_CORPUS = "$env:TEMP\tidytag-corpus"; cargo test -p tidytag-core --test golden_write
```
`TIDYTAG_ONLY=mp3,flac` limits the run to some extensions. Both `bin\tagset.exe` (1.2) and
`cargo run -p tidytag-core --bin tagset` (2.0) take `--scenario N <file>`, `--remove <file>` and
`field=value` arguments.

**Rename cross-check.** 1.2's `bin\renamedump.exe` writes what its rename engine makes of every
corpus file (file and folder masks in all case modes, and tags from file name). 2.0 must give the
same:
```
powershell -File tools\make-rename-corpus.ps1
$env:TIDYTAG_CORPUS = "$env:TEMP\tidytag-corpus"; cargo test -p tidytag-core --test golden_rename
```

**Analysis cross-check.** 1.2's `bin\analysisdump.exe` (from `tools\analysisdump.lpr`) measures every
corpus file: loudness, track gain and peak, BPM, steadiness and key, plus the album values over
all files. 2.0 must give the same:
```
powershell -File tools\make-analysis-corpus.ps1
$env:TIDYTAG_CORPUS = "$env:TEMP\tidytag-corpus"; cargo test -p tidytag-core --test golden_analysis
```

**Phone tests.** They run against the Companion's desktop jar, which serves a folder like a phone
(build it with `companion\gradlew.bat -p companion :core:desktopJar` and JDK 17). Without the two
variables they are skipped; with `TIDYTAG_CORPUS` too, tag writing on the phone is compared byte
for byte with the PC:
```
$env:TIDYTAG_COMPANION_JAR = "companion\core\build\libs\companion-desktop.jar"
$env:TIDYTAG_JAVA = "$env:LOCALAPPDATA\TidyTagBuildTools\jdk17\bin\java.exe"
cd src-tauri; cargo test -p tidytag-core phone
```

**Generated files.** `renderer/strings.js` comes from `languages/src/translations.json`, and
`renderer/menudata.js` comes from 1.2's menus and texts in `src/mainform.pas` and the dialog units.
Regenerate them with
`python tools\mkstrings.py` and `python tools\mkmenu.py`.

### TidyTag Companion (Android app)
The app is in `companion\`. It needs JDK 17 and the Android SDK (platform 35, build-tools 35):
```
set JAVA_HOME=<path to JDK 17>
companion\gradlew.bat -p companion :core:test :app:assembleDebug
```
`companion\core` is plain Kotlin and holds the server, the protocol (`docs\phone-protocol.md`) and
the file rules. `companion\gradlew.bat -p companion :core:desktopJar` builds
`companion-desktop.jar`, which serves any folder like a phone; TidyTag's phone tests use it.

The app screen is built in code in `companion\app\...\MainActivity.kt`; colours are in
`res\values\colors.xml` (light) and `res\values-night\colors.xml` (dark), texts in
`res\values\strings.xml` (English, the default) and `res\values-<language>\strings.xml` (da, de, es,
fr, it, sv); `res\xml\locales_config.xml` lists them for Android's per-app language setting.

## Making a release
1. Set the new version in Lazarus under *Project > Project Options > Version Info* (the numbers and
   the *Product version* string must match), or edit `VersionInfo` in `TidyTag.lpi`.
2. Run `powershell -ExecutionPolicy Bypass -File tools\make-release.ps1`. It builds the optimized
   *Release* build mode, the installer with [Inno Setup 6](https://jrsoftware.org/isinfo.php)
   (`installer/tidytag.iss`), a portable zip and the signed companion APK
   (`TidyTag-Companion-<version>.apk`), and prints their SHA-256 checksums. The files end up in
   `release\`.
   - The APK is signed with the key in `%USERPROFILE%\.tidytag` (`release.jks` and
     `release.properties`, never in the repository). Create it once with
     `powershell -ExecutionPolicy Bypass -File tools\make-key.ps1`, which asks for the password.
     Without it the script makes a debug-signed APK. Back up the key and its password: updates to
     an installed app must be signed with the same key.
3. On GitHub: *Releases > Draft a new release*, create the tag (e.g. `1.2.0`), attach the three files
   and publish.

## Development and test tools
The console tools in `tools\` are built with the Free Pascal compiler directly (create `lib\tools`
first; the compiler does not create its output folder):
```
mkdir lib\tools
C:\lazarus\fpc\3.2.2\bin\x86_64-win64\fpc.exe -Mobjfpc -Sh -Fusrc -FUlib\tools -FEbin tools\tagtest.lpr
```

| Tool | Purpose |
|---|---|
| `tagdump` | Prints the tags of files or folders: `bin\tagdump.exe "D:\Music\Album" -r` |
| `tagtest` | Write test. It works on **copies** in a test folder and checks fields, pictures, tag removal and that the audio data is unchanged: `bin\tagtest.exe C:\Temp\tagtest song.mp3 song.flac`. With `-phone companion-desktop.jar java.exe` at the end every check runs on phone paths. |
| `renametest` | Renaming of files and folders, tags from file names, track numbers (creates empty test files): `bin\renametest.exe C:\Temp\renametest`; with `-phone companion-desktop.jar java.exe` after the folder the disk part runs on phone paths, plus the trash and PC/phone checks. |
| `tooltest` | Field tools, ID3 sync, Recycle Bin (puts one tiny test file in the Recycle Bin): `bin\tooltest.exe C:\Temp\tt song.mp3` |
| `bpmtest` | Tempo and key: notation checks and synthetic tracks with a known tempo and key; with files or folders given, analyses them (several threads, only reads) and compares with the BPM and key in their tags: `binpmtest.exe C:\Temppm D:\Music` |
| `phoneclienttest` | Phone client against the companion's desktop jar: discovery, pairing, list/read/write, batch head/tail read, finding a phone again on a new port: `bin\phoneclienttest.exe C:\Temp\pc companion-desktop.jar java.exe` |
| `filelayertest` | File layer on phone paths: reads across blocks, in-place writes, a rewrite that does not send the audio, cache freshness, renames, file dates, a connection lost mid-rewrite, code pages: `bin\filelayertest.exe C:\Temp\fl companion-desktop.jar java.exe` |
| `phonetest` | Phone sync with an ordinary folder standing in for the phone: download, changed file, renames, folder renames, moves, new and deleted files, renamed root: `bin\phonetest.exe C:\Temp\ph song.mp3 song.flac` |
| `rgtest` | ReplayGain: EBU Tech 3341 test signals written as WAV/AIFF and measured directly and through Media Foundation, plus measurement of given files: `bin\rgtest.exe C:\Temp\rg song.flac` |
| `exporttest` | Export and import |
| `webtest` | Offline test of MusicBrainz responses and track matching |
| `mbtest`, `dgtest` | Live MusicBrainz search (`bin\mbtest.exe "Gasolin'" "Gas 5"`) and Discogs release (`bin\dgtest.exe 249504`) |
| `tagset` | Set fields from the command line: `bin\tagset.exe song.mp3 artist=X album=Y track=1` |
| `icon_cut.py` | Rebuilds `TidyTag.ico` from the logo artwork (needs Pillow and numpy) |

The program itself has two developer switches:
```
bin\TidyTag.exe --layoutcheck C:\Temp\layout.txt
bin\TidyTag.exe --selftest C:\Temp\copies\album C:\Temp\selftest.txt
```
- `--layoutcheck` creates every window and dialog in the current language and reports texts that do
  not fit, overlap or stick out. To check a language, set `Language=xx` under `[Main]` in the
  settings file first.
- `--selftest` runs the main window's tools (field tools, covers, a rename action with undo,
  ReplayGain, remove tags, copy/move) without dialogs and writes the fields after each step to the
  report. Use a folder with **copies** of music files.

## Translations
The UI texts in the source are Danish. Texts in code are `resourcestring`s; form texts come from the
`.lfm` files. `languages\src\translations.json` is the source of the translations
(`{Danish text: {language: text}}`). After changing texts or translations:
```
C:\lazarus\lazbuild.exe TidyTag.lpi
python tools\mkpot.py
```
`mkpot.py` builds `languages\TidyTag.pot` from the compiler's `.rsj` files and the forms, and writes
`languages\TidyTag.<lang>.po` (format codes such as `%d`/`%s` are checked).
`python tools\addtranslations.py new.json` merges new translations and lists missing ones.

To add a language, add its code in `src\language.pas`, add translations to the JSON file, and copy
`lclstrconsts.<lang>.po` from `C:\lazarus\lcl\languages` (the LCL's dialog buttons).

## Project structure
| File | Contents |
|---|---|
| `src/audiotypes.pas` | `TAudioInfo`, the format-independent result; field list and helpers |
| `src/audiotags.pas` | Picks the reader by file extension |
| `src/mp3reader.pas` | ID3v2/ID3v1 and MPEG audio info |
| `src/vorbisreader.pas` | FLAC and Ogg (Vorbis/Opus/FLAC) |
| `src/mp4reader.pas` | MP4/M4A atoms |
| `src/wavreader.pas`, `src/wavwriter.pas` | WAV/AIFF chunks: audio info, ID3 chunk, LIST/INFO |
| `src/apetag.pas`, `src/apereader.pas` | APEv2 tags; audio info for APE/WavPack/Musepack/OptimFROG |
| `src/asfreader.pas`, `src/asfwriter.pas` | WMA/ASF header objects |
| `src/tagutils.pas` | Byte helpers, text decoding, ID3 genre list |
| `src/scanthread.pas` | Background thread: find files and read tags |
| `src/tagwriter.pas` | Picks the writer by file extension, optionally keeps the timestamp |
| `src/id3writer.pas` | ID3v2 (+ ID3v1) for MP3 |
| `src/flacwriter.pas` | FLAC metadata blocks and Vorbis comments |
| `src/mp4writer.pas` | MP4 atom tree, `ilst`, chunk offsets |
| `src/oggwriter.pas` | Ogg Vorbis/Opus: comment packet, new paging, CRC |
| `src/musicanalysis.pas` | Tempo (onset envelope, autocorrelation, beat folding) and key (pitch-class profile) detection |
| `src/workbatch.pas` | Runs one job per file on several threads (ReplayGain, BPM/key) |
| `src/phoneclient.pas` | TidyTag Companion protocol client: HTTP with the pairing token, UDP discovery, paired phones in the settings |
| `src/filelayer.pas` | One way to open and change files for local paths and `\\TidyTag-Phone\<phone>\...` paths |
| `src/phonetree.pas` | The folder tree with paired phones beside the drives |
| `companion/` | TidyTag Companion: `core` (Kotlin server, protocol, storage rules) and `app` (Android) |
| `src/phonesync.pas` | Phone folders (MTP): working copy, manifest, sending changes back with IFileOperation |
| `src/shellintegration.pas` | Explorer context menu entries, hand-over of paths to a running TidyTag |
| `src/batchwrite.pas` | Saves selected fields/cover in one file (tabs, paste tag, drag and drop) |
| `src/tagremove.pas` | Remove tags |
| `src/id3sync.pas` | ID3v1 ↔ ID3v2 sync |
| `src/fieldtools.pas` | Swap/copy fields, clean spaces, name tools (planned per file) |
| `src/fileops.pas` | Recycle Bin, copy/move files |
| `src/coverimage.pas` | Cover resizing |
| `src/loudness.pas` | Loudness meter for ReplayGain 2.0 (BS.1770-4 K-weighting, gating) |
| `src/audiodecode.pas`, `src/mfdecode.pas` | Decoding to PCM: WAV/AIFF directly, everything else through Windows Media Foundation |
| `src/replaygain.pas` | Measures many files on threads; track and album values |
| `src/renamecore.pas` | Mask → file/folder name, sanitizing, plan/execute/undo |
| `src/filenametags.pas` | File name → tags (mask matching) |
| `src/trackcore.pas` | Track numbers: format and number |
| `src/trackmatch.pas` | Matching files to release tracks, filling fields |
| `src/musicbrainz.pas` | HTTP (WinInet), MusicBrainz search/release, Cover Art Archive |
| `src/discogs.pas` | Discogs search/release/picture (same data structures as MusicBrainz) |
| `src/exportimport.pas` | Export (CSV/TXT/HTML/XML), CSV/XLSX reading, import plan |
| `src/settingsfile.pas` | Location of the settings file (and moving settings from the old TagKlon name) |
| `src/appsettings.pas` | Mask history, word replacements, rename actions |
| `src/progoptions.pas` | Options from the Settings dialog: file list look, start folder, genres, players, playlists |
| `src/language.pas` | Language choice and loading of `.po` files (LCLTranslator) |
| `src/layoutfit.pas` | Makes room for longer translated texts when a window is shown |
| `src/layoutcheck.pas` | The `--layoutcheck` developer check |
| `src/mainform.pas/.lfm` | Main window (menu and toolbar are built in code from one action table) |
| `src/tageditform.pas/.lfm` | Tag editor for one file |
| `src/multieditform.pas/.lfm` | Multi-file editor dialog |
| `src/renameform.pas/.lfm` | Rename files / rename folders dialog |
| `src/filetotagform.pas/.lfm` | Tags from file name dialog |
| `src/tracktoolsform.pas/.lfm` | Track numbers dialog |
| `src/weblookupform.pas/.lfm` | Web lookup dialog (MusicBrainz/Discogs) |
| `src/exportimportform.pas/.lfm` | Export/import dialog |
| `src/tooldialogs.pas` | Dialogs built in code: field choice, word replacements, rename actions, mask editor, ReplayGain |
| `languages/` | `TidyTag.pot`, `TidyTag.<lang>.po`, `lclstrconsts.<lang>.po`, `src/translations.json` |
| `tools/` | Test and helper tools (see above) |
| `res/icons/`, `res/icons.rc` | Toolbar icons (Lazarus general_purpose set by Roland Hahn, CC0) |
| `TidyTag.ico`, `res/logo/tidytag.png` | Program icon |
| `docs/` | [Feature overview](docs/feature-overview.md) of Tag&Rename and the [list of its features and their state in TidyTag](docs/missing-features.md) |

## License
Copyright (C) 2026 tristan202

TidyTag is free software: you can redistribute it and/or modify it under the terms of the
[GNU General Public License version 3](LICENSE) or (at your option) any later version. It is
distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; see the license for details.

Third-party parts: the Lazarus Component Library (modified LGPL with a static linking exception)
and the toolbar icons from the Lazarus general_purpose set by Roland Hahn (CC0 1.0).

## Roadmap
1. Rating (POPM) and more picture types in the editor
2. ReplayGain for Ogg Vorbis and Opus without a Windows codec
3. Ogg FLAC writing and DSF (ID3 in DSD files)
4. A setting for contact info in the MusicBrainz User-Agent (recommended by MusicBrainz)
