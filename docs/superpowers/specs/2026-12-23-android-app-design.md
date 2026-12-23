# TidyTag for Android - design

**Why:** tag music directly on the phone, without the PC. Asked for: tags from file name, file name
from tags, covers, MP3Gain, cleaning tags, and repairing text shown in the wrong character set.

**Not in version 1:** player, BPM/key, export, playlists, whole-album lookup, Discogs, deleting files.

## Approach
1. **Tauri with a phone screen (chosen):** the PC's Rust core and commands, a new touch page. As
   Torrentry for Android.
2. Kotlin screens on the Rust core: a more native feel, but an extra layer between two languages.
3. All Kotlin: the tag readers and writers again from scratch; most work, most risk to files.

## Parts
- `android/src-tauri`: own crate `tidytag-android` (id `dk.tidytag.mobile`, Android 11+). It uses
  `src-tauri/core` and compiles the PC's `src-tauri/src/{commands,edit,rename,analysis,web}.rs` directly.
- `renderer/mobile.{html,css,js}`: the page; texts come from `strings.js` like the PC's.
- `renderer/tagfix.js`: cleaning and character repair, pure functions with tests.
- `MainActivity.kt`: "all files" access, storage volumes, media scan, installing an update.

## Behaviour
- Folder -> pick files -> tool. Every tool that changes many files shows before/after first; each
  file can be left out. Renaming can be undone.
- **MP3Gain** changes `global_gain` in the MP3 frames (1.5 dB steps, no re-encoding). The steps are
  kept in the file as TXXX:MP3GAIN_UNDO, so it can be undone exactly, also later. The change is made
  in a copy that then replaces the file. Other formats get ReplayGain tags.
- **Clean:** spaces, invisible characters, web addresses, underscores, upper/lower case.
- **Characters:** the broken text is shown in every likely character set, and the user taps the one
  that looks right. File names can be repaired too. MP3 text can be stored as UTF-16 or UTF-8.
- **Updates:** `TidyTag-Android-<version>.apk` on the normal releases, same version as the PC.
