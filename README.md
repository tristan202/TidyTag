# TidyTag

A tag editor and music organizer for Windows, built with Tauri 2 (Rust and plain JavaScript). It
is inspired by the feature set of Tag&Rename 3.9.15, which is no longer maintained. TidyTag is an
independent clean-room implementation that contains no code or artwork from Tag&Rename, and it is
not affiliated with Softpointer. See [docs/missing-features.md](docs/missing-features.md) for how
the two compare.

The user interface is available in English, Danish, German, French, Italian, Swedish and Spanish.
The source code comments are in English; the source language of the UI texts is Danish (see
[Translations](#translations)).

## Download
Get the latest version from [Releases](https://github.com/tristan202/TidyTag/releases):
- `TidyTag-<version>-setup.exe` installs TidyTag for you (no administrator rights) in
  `%LOCALAPPDATA%\Programs\TidyTag`, with a Start menu entry, "Open in TidyTag" in Explorer and an
  uninstaller. It replaces TidyTag 1.x: the old version is removed first, and its settings are kept.
- `TidyTag-<version>-portable.zip` runs without installation: unpack it anywhere and start
  `TidyTag.exe`.

- `TidyTag-Android-<version>.apk` is TidyTag for the phone itself (Android 11 or newer); see
  [TidyTag for Android](#tidytag-for-android).

Settings are kept in `%LOCALAPPDATA%\TidyTag` in both cases, and neither the setup nor the
uninstaller deletes them. The program is not code-signed, so Windows SmartScreen may warn about an
unknown publisher the first time. TidyTag needs Microsoft Edge WebView2, which Windows 10 and 11
normally have; the setup installs it if it is missing.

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
- Tag directly on an Android phone with the Pocket Server app (formerly TidyTag Companion;
  `PocketServer-<version>.apk` on the release page, Android 11 or newer). It also works with the
  Total Commander plugin. The main screen has two cards:
  - **Status**: a switch and a dot that turns green ("Ready") when the app is on. It switches itself
    off after 30 minutes without use (Settings > Battery), and its notification has a Switch off button.
  - **Paired PCs**: each PC with Rename and Remove, and **Add PC**, which shows a six-digit code to
    type in TidyTag under File > Add phone...
  - An **Access** card appears only while access to the files or Android's trash is missing.
  - The gear opens Settings: language, battery and updates (the app updates itself from the release page).

  <img src="docs/images/companion-app.png" alt="Pocket Server: status and paired PCs" width="420">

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

### TidyTag for Android
Tags the music files on the phone, without a PC. Open a folder, tick files (or none for all of them)
and choose a tool. Every tool shows the changes first, and each file can be left out.
- **Edit tags** in one or several files.
- **Tags from file name** and **File name from tags** with the PC's masks; renaming can be undone.
- **Cover**: from the web (MusicBrainz / Cover Art Archive), a picture on the phone or the folder's
  cover; save as folder.jpg, resize, remove.
- **MP3Gain**: changes the volume in the MP3 files themselves in 1.5 dB steps without re-encoding, per
  song or per album. The steps are kept in the file (`MP3GAIN_UNDO`), so it can be undone later. Other
  formats get ReplayGain tags.
- **Clean tags**: extra spaces, invisible characters, web addresses, underscores, upper/lower case.
- **Fix characters**: text such as `BlÃ¥` or `R°dgr°d` becomes `Blå` and `Rødgrød`, automatically or with
  a character set picked from examples; file names too. MP3 text can be saved as UTF-16 or UTF-8.

It asks for "All files access", which it needs to change music files, and updates itself from the
release page.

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
  measurement and playback of compressed formats.
- To build: [Node.js](https://nodejs.org/) and [Rust](https://rustup.rs/) (MSVC toolchain).

## Building
```
npm install
npm start
```
`npm start` runs a development build. To try it out without touching your real settings, point it
at a copy of the settings file:
```
$env:TIDYTAG_INI = "$env:TEMP\tidytag-dev.ini"; npm start
```
A development build never changes the Explorer menu: only an installed (release) TidyTag does.
`npm run dist` makes the release build and the installer in `src-tauri\target\release\bundle\nsis\`.

**Layout:**
- `src-tauri/core/`: the engine, without UI: tag readers and writers, rename, export/import,
  ReplayGain and BPM/key, phones, the settings file.
- `src-tauri/src/`: the Tauri commands and Windows shell integration.
- `android/`: TidyTag for Android; `companion/`: Pocket Server.
- `renderer/`: plain JavaScript, no framework or bundler. `menudata.js` holds the menus, actions and
  texts taken from 1.2; `strings.js` is generated (see [Translations](#translations)).
- `installer/`: the NSIS template (Tauri's own, changed to install into `Programs\TidyTag` and never
  to delete settings), the hooks that replace 1.x, and the Danish texts for Tauri's own pages.

## Tests
```
npm test
cd src-tauri; cargo test --workspace
```
The Rust tests are ports of 1.2's test tools (`tagtest`, `renametest`, `tooltest`, `bpmtest`,
`rgtest`, `exporttest`, `webtest`, `phoneclienttest`, `filelayertest`, `phonetest`). They work on
**copies** in the user's Temp folder. A live MusicBrainz search can be tried by hand with
`cargo test -p tidytag-core --lib live_musicbrainz_search -- --ignored`.

**Cross-checks against 1.2.** TidyTag 2 was checked against 1.2 on a corpus of copied music files:
reading (`golden`), writing byte for byte (`golden_write`), renaming (`golden_rename`) and
ReplayGain/BPM/key (`golden_analysis`). The corpus is made by 1.2's tools and the scripts
`tools\make-*corpus.ps1` from git tag `1.2.0`. With a corpus in place the checks run with
```
$env:TIDYTAG_CORPUS = "$env:TEMP\tidytag-corpus"; cargo test -p tidytag-core --test golden --test golden_write --test golden_rename --test golden_analysis
```
Without `TIDYTAG_CORPUS` they are skipped.

**Phone tests.** They run against the phone app's desktop jar, which serves a folder like a phone
(build it with `companion\gradlew.bat -p companion :core:desktopJar` and JDK 17). Without the two
variables they are skipped; with `TIDYTAG_CORPUS` too, tag writing on the phone is compared byte
for byte with the PC:
```
$env:TIDYTAG_COMPANION_JAR = "companion\core\build\libs\companion-desktop.jar"
$env:TIDYTAG_JAVA = "$env:LOCALAPPDATA\TidyTagBuildTools\jdk17\bin\java.exe"
cd src-tauri; cargo test -p tidytag-core phone
```

### TidyTag for Android (the app)
The app is in `android\`: a Tauri project that uses `src-tauri\core` and the PC app's command files
directly. Its screen is `renderer\mobile.html`, `mobile.css` and `mobile.js`; cleaning and character
repair are in `renderer\tagfix.js`. It needs the Android SDK with NDK 27, JDK 21 and Rust's Android targets:
```
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"; $env:NDK_HOME = "$env:ANDROID_HOME\ndk\27.3.13750724"; $env:JAVA_HOME = "<path to JDK 21>"
cd android; npm run tauri -- android build --debug --target x86_64 --apk
cd android\src-tauri; cargo test --lib
```
`tools\build-android.ps1` builds the signed APK alone.

### Pocket Server (Android app)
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
1. Set the new version in `package.json` and `src-tauri\Cargo.toml` (they must match).
2. Run `powershell -ExecutionPolicy Bypass -File tools\make-release.ps1`. It builds the release, the
   installer (`TidyTag-<version>-setup.exe`), a portable zip and the signed phone app
   (`PocketServer-<version>.apk`, plus the same file as `TidyTag-Companion-<version>.apk` for apps
   2.1.4 and older, which look for that name), TidyTag for Android (`TidyTag-Android-<version>.apk`), and prints their SHA-256 checksums. The files end up in
   `release\`. `-NoApk` skips the Android apps.
   - The APK is signed with the key in `%USERPROFILE%\.tidytag` (`release.jks` and
     `release.properties`, never in the repository). Create it once with
     `powershell -ExecutionPolicy Bypass -File tools\make-key.ps1`, which asks for the password.
     Without it the script makes a debug-signed APK. Back up the key and its password: updates to
     an installed app must be signed with the same key.
3. On GitHub: *Releases > Draft a new release*, create the tag (e.g. `2.0.0`), attach the files
   and publish.

## Translations
The UI texts in the source are Danish. `languages\src\translations.json` holds the translations
(`{Danish text: {language: text}}`). After adding or changing texts there, run
```
python tools\mkstrings.py
```
which writes `renderer\strings.js`. `npm test` checks that every text has all seven languages.

## History
TidyTag 1.x was written in Lazarus / Free Pascal (git tag `1.2.0` has its source). Version 2.0 is
the same program rebuilt with Tauri, so it looks like the owner's other apps: the readers and
writers, the rename engine, ReplayGain and BPM/key, export/import and the phone support are ports
of the Pascal units, checked against 1.2 on the corpus above. 2.0 uses the same settings file, so
settings, masks, rename actions, word replacements, the Discogs token and paired phones carry over.
One difference is deliberate: 1.2 turned characters outside Windows-1252 (such as 漢字) into `?` in
new file names and then could not rename the file, while 2.0 keeps them.

## License
Copyright (C) 2026 tristan202

TidyTag is free software: you can redistribute it and/or modify it under the terms of the
[GNU General Public License version 3](LICENSE) or (at your option) any later version. It is
distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; see the license for details.

Third-party parts: [Tauri](https://tauri.app/) and the Rust crates listed in `src-tauri\Cargo.lock`
(MIT/Apache-2.0 and similar licences).

## Roadmap
1. Rating (POPM) and more picture types in the editor
2. ReplayGain for Ogg Vorbis and Opus without a Windows codec
3. Ogg FLAC writing and DSF (ID3 in DSD files)
4. A setting for contact info in the MusicBrainz User-Agent (recommended by MusicBrainz)
