# TidyTag 2 — Phase 7: ReplayGain and BPM/Key Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 1.2's sound analysis works in TidyTag 2:
- *Beregn ReplayGain...*: ReplayGain 2.0 track and album gain and peak;
- *Fjern ReplayGain...*;
- *Find BPM og toneart...*;
- *Skriv toneart om til valgt notation...*.

Audio is decoded the way 1.2 decodes it: WAV/AIFF read directly, everything else through
Windows Media Foundation.

**Architecture:**
- The decoding and the analysis are ported to Rust in `tidytag-core`:
  - `decode.rs` from `audiodecode.pas` + `mfdecode.pas` (MF Source Reader through the `windows`
    crate);
  - `loudness.rs` + `replaygain.rs` from `loudness.pas` + `replaygain.pas`;
  - `musicanalysis.rs` from `musicanalysis.pas`;
  - `workbatch.rs` from `workbatch.pas`: a thread pool with progress and cancel.
- A new Pascal tool, `analysisdump`, prints 1.2's results for every corpus file. A cross-check
  test requires 2.0 to give the same results.
- The renderer holds the pure planning that `mainform.pas` does around the batches (what to
  measure, which album a file belongs to, what to write), plus `KeyName`/`ParseKey`/`BpmText`.
  Writing goes through the existing `write_tags_batch`.

**Tech Stack:** Rust (tidytag-core, Tauri 2, the `windows` crate 0.61 for Media Foundation),
plain JS renderer (UMD, `node --test`), FPC 3.2.2 for the Pascal tool.

**Spec:** `docs/superpowers/specs/2026-11-26-tidytag-tauri-design.md` (phase 7 in *Order of
work*; *Other areas*: `analysis`, and `decode` through **Windows Media Foundation** plus
WAV/AIFF read directly, "exactly as in 1.2"). Phase 1–6 plans: `docs/superpowers/plans/`.

## Global Constraints

**Same as 1.2**
- 1.2's units are the specification: `loudness.pas`, `replaygain.pas`, `musicanalysis.pas`,
  `audiodecode.pas`, `mfdecode.pas`, `workbatch.pas`, `tooldialogs.pas` (`AskReplayGain`,
  `AskAnalysis`, `RunWorkBatch`) and `mainform.pas` (`ActReplayGainExecute`, `RunReplayGain`,
  `RGAlbumKey`, `ActRemoveReplayGainExecute`, `ActAnalyzeExecute`, `ActConvertKeysExecute`).
  Every port carries `// from: <Pascal name>` comments.
- Every arithmetic step is ported in 1.2's order, with `f64` where Pascal has `Double` and `f32`
  where it has `Single`, so the cross-check can match:
  - filters;
  - FFT (the same radix-2 loop);
  - windows, autocorrelation, folding and the key profiles.
- `tools/rgtest.lpr` and `tools/bpmtest.lpr` hold 1.2's expected values. Their checks are ported
  as they are.
- All texts are 1.2's Danish source strings, looked up with `t()`. Errors from Rust use 1.2's
  texts, as `"<text>|<arg>"` where there is a `%s`/`%d` (since phase 5).
- Settings keep 1.2's keys and defaults: `[Analysis]` `Bpm` 1, `Key` 1, `MinBpm` 85,
  `BpmDecimals` 0, `KeyNotation` 0, `SkipExisting` 1. ReplayGain's *album* (default on) and
  *skip existing* (default off) are remembered only while TidyTag runs (1.2's
  `FRGAlbum`/`FRGSkip`).
- Threads: at most min(CPU count, 8) and at most the number of files (`TWorkBatch.Start`).
- The written values are 1.2's: `RGGainText` (`'0.00 dB'`), `RGPeakText` (`'0.000000'`), and
  for Opus the R128 conversion that phase 2's writer already does. BPM uses `BpmText`; the key
  uses `KeyName` in the chosen notation.

**Safety**
- Analysis only reads the files. Writing uses phase 2's batch writer on copies under `%TEMP%`,
  with `TIDYTAG_INI`.
- A cancelled measurement writes nothing (`rsRGAfbrudt`).
- While a batch runs, `canStartBatch` is false and the window cannot close.

**UI automation and commits**
- Phase 3's rules apply: clicks only when TidyTag is in front, and manual checks only with the
  owner's OK.
- Dialog buttons never use `data-act`. Add each new dialog file to the smoke test's list.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No push.

## Review Focus

1. **The same numbers as 1.2.** On every corpus file, the track gain and peak text, the album
   gain per folder, the BPM (two decimals), steadiness and key equal `analysisdump`'s. Pinned in
   Task 4 by `golden_analysis` (0 mismatches).
2. **A file that cannot be decoded, a silent file, or one that is only a few ms long.** Each is
   its own error line (`ingen lyd`, `stille - ingen gain`, the MF error), the rest are still
   measured, and an album with a bad member gets no album gain plus `rsRGAlbumIkkeSkrevet`.
   Pinned in Task 6 by `rg plan skips album gain when a member failed`, and in Task 1 by
   `very_short_file_is_one_block`.
3. **Annuller in the middle of a batch.** The workers stop at the next buffer, nothing is
   written, the message is `rsRGAfbrudt`, and a second run starts cleanly. Pinned in Task 5 by
   `cancel_stops_and_reports_cancelled`.
4. **Mono, 5.1 and odd sample rates (22050, 96000).** Mono counts as dual mono, surround and LFE
   are weighted as 1.2 does, and K-weighting is derived for any rate. Pinned in Task 1 by
   `mono_counts_as_dual_mono` and `surround_weights`, and in Task 2 by
   `known_signals_native_and_mf`.
5. ***Spring over filer der har* with files that already have values.** For ReplayGain, an album
   group that is complete is skipped as a whole, so the album values stay consistent. For the
   analysis, a file is skipped only when every chosen field is set. Pinned in Task 6 by
   `skip existing keeps album groups whole` and `analysis skips only complete files`.

---

### Task 0: Branch

- [ ] `git checkout -b tidytag2-phase7` from main.

### Task 1: Loudness and ReplayGain math (Rust core)

**Files:** Create `src-tauri/core/src/loudness.rs`, `src-tauri/core/src/replaygain.rs`; modify
`core/src/lib.rs`

**Interfaces:**
- `loudness`:
  - `Biquad { b0, b1, b2, a1, a2: f64 }` and `k_weighting(rate) -> (Biquad, Biquad)`;
  - `LoudnessMeter::new()`, with `set_format(rate, channels) -> Result<(), String>`,
    `add_frames(&[f32])` (interleaved), `blocks() -> Vec<f64>`, `peak() -> f64` and
    `frames() -> u64`;
  - `gated_loudness(&[f64]) -> f64`, which is `f64::NEG_INFINITY` for silence;
  - `RG2_REFERENCE = -18.0` and `SILENCE_LOUDNESS = -70.0`.
- `replaygain`:
  - `Measure { path: String, blocks: Vec<f64>, peak: f64, loudness: f64, error: String }`;
  - `track_gain_text(&Measure) -> String` ('' for silence/NaN);
  - `album_values(&[&Measure]) -> (String /* gain or '' */, String /* peak */)`.
  - Both use phase 2's `model::rg_gain_text` / `rg_peak_text`.

- [ ] **Step 1: Write the tests.** Feed generated 1 kHz sines straight into the meter:
  - `ebu_3341_known_signals`: stereo at -23 and -33 dBFS (20 s, 48 kHz), and 1.2's gate cases
    t3 and t4. Each is within 0.1 LU of its expectation (-23, -33, -23, -23).
  - `mono_counts_as_dual_mono`: mono at -23 dBFS → -23 ± 0.1.
  - `surround_weights`: the same -23 dBFS sine on only one channel, index 3:
    - with 6 channels (that is LFE) the result is silence (`NEG_INFINITY`);
    - with 5 channels it is 10·log10(1.41) ≈ 1.49 LU louder (± 0.01) than the same sine on
      only index 0.
  - `odd_rates`: 22050 and 96000 Hz, -23 ± 0.1.
  - `silence_gives_no_gain`: 5 s of zeros → `track_gain_text` = ''.
  - `album_is_the_energy_mean`: -23 and -33 → album gain `7.60 dB` ± 0.02 (via `parse_rg_gain`).
  - `very_short_file_is_one_block`: 100 ms of -23 dBFS → `blocks().len() == 1`, with a finite
    loudness.

  Run `cargo test -p tidytag-core --lib loudness replaygain`. Expected: FAIL (modules missing).
- [ ] **Step 2: Implement both modules,** step for step as the Pascal.
  - The ring of four 100 ms sub-blocks, `FSubLen = max(1, round(rate / 10))`.
  - The channel weights (1 → 2.0; 5 → [3] [4] 1.41; ≥ 6 → [3] 0, [4] [5] 1.41).
  - The two gates.

  Run the tests. Expected: PASS.
- [ ] **Step 3:** Commit `feat(core): loudness and ReplayGain`.

### Task 2: Decoding: WAV/AIFF directly, the rest through Media Foundation (Rust core)

**Files:** Create `src-tauri/core/src/decode.rs`; modify `core/Cargo.toml` (`windows = { version
= "0.61", features = ["Win32_Foundation", "Win32_Media_MediaFoundation", "Win32_System_Com",
"Win32_System_Com_StructuredStorage", "Win32_System_Variant"] }` for Windows), `core/src/lib.rs`

**Interfaces:**
- `trait PcmSink { fn format(&mut self, rate: u32, channels: u32) -> Result<(), String>; fn data(&mut self, interleaved: &[f32]); }`.
- `decode_pcm_file(path, sink, cancel: &AtomicBool) -> Result<(), DecodeError>`, from
  `DecodePcmFile`:
  - exactly the sample formats and chunk handling 1.2's `DecodePcmFile` accepts, nothing more;
  - `DecodeError::NotPcm` where 1.2 sets `NotPcm` (so the caller tries MF), else
    `DecodeError::Text(1.2's text)`.
- `decode_with_media_foundation(path, sink, cancel) -> Result<(), String>`, from
  `DecodeWithMediaFoundation`:
  - the first audio stream; ask for `MFAudioFormat_Float`;
  - re-read the format on `CURRENTMEDIATYPECHANGED`;
  - COM `COINIT_MULTITHREADED` per thread; `MFStartup` once per process;
  - errors are 1.2's `rsKanIkkeAabnes|<hex>` and `rsAfkodningsfejl|<x>`.
- `decode_audio(path, sink, cancel) -> Result<(), String>`, from `DecodeAudio`: WAV/AIFF first,
  then MF on `NotPcm` or other extensions.
- `media_foundation_available() -> bool`.
- Cancel gives 1.2's `afbrudt`.

- [ ] **Step 1: Write the tests.** A test helper ports `rgtest`'s `WriteTestFile`: a sine, WAV
  16/24/32-float or AIFF 16, any rate and channels, given segments.
  - `known_signals_native_and_mf`: 1.2's `Known` list:
    - `t1_48k_16`, `t2_48k_16`, `t3_gate`, `t4_gate`;
    - `t1_44k_24`, `t1_96k_float`, `t1_44k_16.aif`, `t1_mono`.

    Natively each is within 0.1 of the expectation; for WAV, MF is within 0.01 of native
    (skipped if `!media_foundation_available()`).
  - `cancel_stops_decoding`: cancel set before the call → `Err("afbrudt")`.
  - `unknown_file_is_an_error`: 100 random bytes as `.wav` → an error, no panic.

  Run `cargo test -p tidytag-core --lib decode`. Expected: FAIL.
- [ ] **Step 2: Implement it.** Run it. Expected: PASS.
- [ ] **Step 3:** Commit `feat(core): audio decoding (WAV/AIFF and Media Foundation)`.

### Task 3: BPM and key (Rust core)

**Files:** Create `src-tauri/core/src/musicanalysis.rs`; modify `core/src/lib.rs`

**Interfaces:**
- `AnalysisOptions { do_bpm, do_key: bool, min_bpm: f64 }`; `DEFAULT_MIN_BPM = 85.0`.
- `AnalysisResult { path: String, bpm: f64, bpm_steady: bool, key: i32 /* 0..11 major, 12..23 minor, -1 */, key_clarity: f64, error: String, chroma: [f64; 12], bass_chroma: [f64; 12] }`,
  with serde camelCase.
- `analyze_file(path, &AnalysisOptions, cancel: &AtomicBool) -> AnalysisResult`, which uses
  Task 2's `decode_audio`.
- `estimate_bpm(env: &[f32], frame_rate, min_bpm) -> (f64, bool)` and
  `estimate_key(&[f64; 12], &[f64; 12]) -> (i32, f64)`.

- [ ] **Step 1: Port `bpmtest.lpr`'s `TestSynthetic`.** Write `MakeTrack` as a test helper (a
  kick on each beat, a hi-hat between, chords per bar, detune in cents, a 16-bit mono WAV at
  44100 Hz). The noise is a fixed-seed LCG of our own, since the exact noise does not matter.
  - `am-128` → 128 ± 0.1, key 21;
  - `d-174` (87 BPM) → 87 ± 0.1, key 2;
  - `am-122.5` → 122.5 ± 0.1, key 21;
  - `d-96-detuned` (+35 cents) → 96 ± 0.1, key 2;
  - `am-140-short` (20 s) → 140 ± 0.1, key not checked.

  Run `cargo test -p tidytag-core --lib musicanalysis`. Expected: FAIL.
- [ ] **Step 2: Port `musicanalysis.pas` in its order.**
  - `TargetRate` 11025 through the `LowPass` biquads;
  - the onset envelope (FFT 1024, hop 128);
  - `PrepareEnvelope`, `AutoCorr`, `CoarseBpm`, `FoldSharpness`, `EstimateBpm`;
  - the chroma (FFT 8192, hop 2048, 10-cent steps, 63–2100 Hz), the tuning, the bass chroma
    below 260 Hz, `Compressed`, `Correlation` and `EstimateKey` with 1.2's profiles and
    `BassWeight` 0.25.

  Run it. Expected: PASS.
- [ ] **Step 3:** Commit `feat(core): BPM and key analysis`.

### Task 4: Cross-check against 1.2 on the corpus

**Files:** Create `tools/analysisdump.lpr`, `tools/make-analysis-corpus.ps1`,
`src-tauri/core/tests/golden_analysis.rs`

**Interfaces:**
- `analysisdump <file>` (1.2) prints one JSON line:
  `{"file", "error", "loudness" (%.6f, or "-inf"), "trackGain", "trackPeak", "bpm" (%.4f), "steady", "key", "clarity" (%.4f)}`
  with `MinBpm` 85 and both analyses on.
- `make-analysis-corpus.ps1` writes `%TEMP%\tidytag-corpus\analysis.jsonl` for every file in
  `files\`. It adds one line `{"album": "<folder>", "gain", "peak"}` for the whole folder
  (`AlbumValues` over all measured files).

- [ ] **Step 1: Write `golden_analysis.rs`.** It skips without `TIDYTAG_CORPUS`, as `golden.rs`
  does. Per file:
  - the error kind is the same (both '' or both not);
  - `trackGain` and `trackPeak` texts are equal;
  - the loudness is within 0.0005;
  - the bpm is within 0.005, and steady is equal;
  - the key is equal, and the clarity is within 0.001;
  - the album gain/peak texts are equal.

  It prints each mismatch and asserts 0.
- [ ] **Step 2:** Build `analysisdump` with the fpc command in the README, run the script, then
  run the test.
  - Expected: 0 mismatches. Fix the port, not the expectations.
  - If a key flips on a near-tie (clarity < 0.001), record it as a ruling with the two values.
  - Note the file count in the ledger.
- [ ] **Step 3:** Commit `test: analysis cross-check against 1.2`.

### Task 5: The work batch and commands (Tauri)

**Files:** Create `src-tauri/core/src/workbatch.rs`, `src-tauri/src/analysis.rs`; modify
`src-tauri/src/main.rs`, `renderer/api.js`

**Interfaces:**
- `workbatch::run<T: Send>(files: &[String], cancel: &AtomicBool, threads: usize, progress: impl Fn(usize, usize) + Sync, work: impl Fn(&str, &AtomicBool) -> T + Sync) -> Option<Vec<T>>`.
  It returns `None` when cancelled; the results are in file order.
- Commands. Each claims `WriteState` while it runs (as a batch), runs on `spawn_blocking`, and
  emits `analysis-progress { batchId, done, total }`.
  - `rg_measure_batch(paths, groups: Vec<usize>, batchId) -> Option<{ files: [{ trackGain, trackPeak, error }], albums: [{ gain, peak, bad }] }>`:
    - `groups[i]` is file i's album group;
    - an album is computed over its members with a track gain; `bad` counts the others;
    - `None` means cancelled.
  - `analyze_batch(paths, opt: { doBpm, doKey, minBpm }, batchId) -> Option<[AnalysisResult]>`.
  - `analysis_cancel()`.

- [ ] **Step 1: Write the tests.**
  - `pool_keeps_file_order_and_counts_progress`: 20 fake files with a work function that sleeps
    a varying few ms → the results are in input order, and the last progress is (20, 20).
  - `cancel_stops_and_reports_cancelled`: cancel after 3 done → `None`, and the work function
    is not called for more than threads + 3 files. A second `run` afterwards completes.
  - `album_over_good_members_only`: in the app crate, a helper computes `albums` from measures
    where one is an error → `bad: 1`, with the gain from the other two.

  Run them. Expected: FAIL.
- [ ] **Step 2:** Implement and register the commands, and add the API wrappers `rgMeasureBatch`,
  `analyzeBatch` and `analysisCancel`. Run `cargo test --workspace`. Expected: PASS.
- [ ] **Step 3:** Commit `feat: analysis batch and commands`.

### Task 6: Planning the batches, and key notation (renderer)

**Files:** Create `renderer/analysistools.js`, `renderer/analysistools.test.js`

**Interfaces:**
- `ANALYSISTOOLS`, which is pure:
  - `keyName(key, notation /* 0 musical, 1 Camelot, 2 Open Key */)`, from `KeyName`;
  - `parseKey(s)`, from `ParseKey`;
  - `bpmText(bpm, decimals)`, from `BpmText`;
  - `rgAlbumKey(tr)`: lower-case folder + '|' + lower-case trimmed album;
  - `rgTodo(items, album, skipExisting) -> { todo, groups /* index per todo item */, groupNames }`,
    from `RunReplayGain`'s first half;
  - `rgItems(todo, groups, result, album) -> { items /* write batch */, errors }`, from its
    second half:
    - track values only for files with a gain;
    - album values only for groups with `bad === 0` and a gain, else `rsRGAlbumIkkeSkrevet`;
    - 'stille - ingen gain' for silence;
  - `rgRemoveItems(items)`: the files with any RG field, values '' for all four;
  - `analysisTodo(items, opt)`, from `ActAnalyzeExecute`'s skip rule;
  - `analysisItems(todo, results, opt) -> { items, vary, noKey, errors }`;
  - `convertKeyItems(items, notation) -> { items, total, unknown }`, from
    `ActConvertKeysExecute`.
- The RG field keys are those of `MENUDATA.fieldCaptions` (`rgTrackGain`, `rgTrackPeak`,
  `rgAlbumGain`, `rgAlbumPeak`); check the names there.

- [ ] **Step 1: Write the tests.**
  - `key notation`: every `TestNames` line from `bpmtest.lpr` (`Am`, `8A`, `1m`, `8B`, `F#`,
    `2B`, `12d`, `12A`; the parse cases `8A` 21, `12B` 4, `1d` 0, `6m` 20, `Bbm` 22,
    `F# minor` 18, `Db` 1, `x` -1; `bpmText(127.996, 0)` = `128`, `bpmText(127.996, 2)` =
    `128.00`).
  - `skip existing keeps album groups whole`: an album of 3 where 2 have values and 1 has none
    → all 3 are in `todo`. A complete album → none.
  - `rg plan skips album gain when a member failed`: one error in a group of 3 → its 2 good
    files get track values only, and the errors include the album text with 1.
  - `analysis skips only complete files`: with BPM and key chosen, a file with only a BPM is
    still done, but its BPM is not overwritten.
  - `convert keys`: `Am` → `8A` with Camelot; `8A` already Camelot is not rewritten; `x` is
    reported as unknown; the totals.

  Run `npm test`. Expected: FAIL.
- [ ] **Step 2: Implement it.** Run `npm test`. Expected: PASS.
- [ ] **Step 3:** Commit `feat(ui): planning ReplayGain and analysis batches`.

### Task 7: Dialogs and actions (renderer)

**Files:** Create `renderer/analysis.js`; modify `renderer/renderer.js`, `renderer/index.html`,
`renderer/styles.css`, `renderer/smoke.test.js`

- **`ANALYSIS.askReplayGain({ album, skip })`**, from `AskReplayGain`: the radio *Spor og album*
  / *Kun spor*, the check box *Spring over…* and the help text. It resolves to the new values or
  null.
- **`ANALYSIS.askAnalysis(opts)`**, from `AskAnalysis`:
  - *Find BPM* with *Tempointerval* (1.2's ranges) and *Decimaler*;
  - *Find toneart* with *Skrives som*;
  - *Spring over…*.

  It saves `[Analysis]`.
- **`ANALYSIS.progress(title, text, total)`**, from `RunWorkBatch`: `Måler lydstyrke: %d af %d
  filer` / `Analyserer: %d af %d filer`, a bar and *Annuller* (`analysis_cancel`). It updates
  from `analysis-progress`, and the window cannot close while it is open.
- **Actions:**
  - `aReplayGain` (`ActReplayGainExecute` + `RunReplayGain`): ask, plan, measure, write through
    `startWrite(t(rsReplayGainTitel), …)`, then the errors under `rsRGNogleFiler`; cancelled →
    the message `rsRGAfbrudt`, and nothing is written;
  - `aRemoveRG`: `rsRGIngenHarRG`, or ask `rsRGFjernSpm`, then write;
  - `aAnalyze`: ask, plan, analyse, write, then 1.2's report (`rsTempoVarierer`,
    `rsIngenToneart`, `rsAnalyseFejl`);
  - `aConvertKeys`: write, then the message `rsToneartOmskrevet` and the unknown keys under
    `rsUkendteToneart`.

  Each needs `requireTargets`.
- [ ] **Step 1:** Add `analysis.js` to the smoke list and run it. Expected: FAIL (the file is
  missing). Then implement, and run `npm test`. Expected: PASS.
- [ ] **Step 2:** Commit `feat(ui): ReplayGain and BPM/key actions`.

### Task 8: Manual check (with the owner's OK) and docs

- [ ] **Step 1:** Ask the owner for a hands-off session. On copies in `%TEMP%\tidytag-an7`, check:
  1. ReplayGain *Spor og album* on a folder of mp3/flac/opus copies. 1.2's tagdump shows the
     same gain/peak values as `analysisdump`, and the Opus file has R128 tags.
  2. *Annuller* during a measurement: nothing is written, and the message is `rsRGAfbrudt`.
  3. *Fjern ReplayGain* → the fields are gone.
  4. *Find BPM og toneart* → BPM and key written in Camelot; the report lists files with a
     varying tempo.
  5. *Skriv toneart om…* to musical notation, then back.
- [ ] **Step 2:** Update the README's TidyTag 2 section with phase 7 and the analysis
  cross-check. Run `npm test`, `cargo test --workspace`, and the four golden tests with the
  corpus. Expected: all green, 0 mismatches.
- [ ] **Step 3:** Commit `docs: TidyTag 2 phase 7 notes`.
