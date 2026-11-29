# Companion paired PCs: program name + last used — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the Companion app's *Paired PCs* card shows which program paired (TidyTag / Total Commander) and when each pairing was last used.

**Architecture:**
- The PC clients put the program name into the existing `pcName` field, so the protocol is unchanged.
- The Companion core's `TokenStore` keeps a last-used time per token. The server updates it on every request with a valid token, and the app shows it as a second line per PC.

**Tech Stack:** Kotlin (companion core + Android app), Rust (`tidytag-core`), Free Pascal (TC plugin on branch `tc-plugin`).

**Spec:** `docs/superpowers/specs/2026-11-29-companion-paired-pcs-design.md`

## Global Constraints
- Names sent: `TidyTag (<COMPUTERNAME>)` and `Total Commander (<COMPUTERNAME>)`; not translated.
- `tokens.txt` line: `token\tname\tlastUsed` (epoch millis, 0 = unknown). An old two-field line reads as lastUsed 0.
- The file is saved on a touch only when the UTC day of lastUsed changes. Pairing and removal save at once, as today.
- App row: the name, then muted "Last used: <date>" (the phone's short date format), or "Not used since the update" when lastUsed is 0. Both strings in all 7 languages (values, -da, -de, -es, -fr, -it, -sv).
- Version 2.0.1 for TidyTag and the Companion APK. `tools/make-release.ps1` gives the APK package.json's version, so the spec's "Companion 2.1.0" can't be set on its own. *Ruling:* the Companion app follows TidyTag as 2.0.1. Cost if wrong: a version label only.
- No release, tag or push without the owner's OK. Nothing is deleted on the phone. Never print tokens.
- Companion Gradle runs need `JAVA_HOME=C:\Users\allan\TidyTagBuildTools\jdk17` and `--no-watch-fs`.

## Review Focus
1. A PC name containing a tab or newline must not break `tokens.txt`. `add` replaces them with spaces (test in Task 1).
2. A `tokens.txt` with an old two-field line or a junk third field loads with lastUsed 0, and the pairing still works (Task 1).
3. Requests with a valid token must not write the file each time: only the first touch of a new UTC day saves (Task 1, "touch saves once a day").
4. A request with an invalid token must not update anything (Task 1).
5. A PC with an empty name still shows "PC", as today (Task 2, kept as it is).

---

### Task 1: TokenStore last used (companion core)

**Files:**
- Modify: `companion/core/src/main/kotlin/dk/tidytag/companion/core/TokenStore.kt`
- Modify: `companion/core/src/main/kotlin/dk/tidytag/companion/core/Server.kt:66` (after the token check)
- Create: `companion/core/src/test/kotlin/dk/tidytag/companion/core/TokenStoreTest.kt`
- Modify: `companion/core/src/test/kotlin/dk/tidytag/companion/core/PairingTest.kt:61` (`.second` → `.name`)

**Interfaces:**
- Produces: `data class PairedPc(val token: String, val name: String, val lastUsed: Long)`; `fun paired(): List<PairedPc>`; `fun add(token: String, pcName: String = "", now: Long = System.currentTimeMillis())`; `fun touch(token: String, now: Long = System.currentTimeMillis())`.

- [ ] **Step 1: Write the failing tests** in `TokenStoreTest.kt` (JUnit 5, `@TempDir`):
  - `old two-field lines load with lastUsed 0`: the file holds `"t1\tLAPTOP\n"` and `"t2\tPC\tjunk\n"`. Then `paired()` equals `[PairedPc("t1","LAPTOP",0), PairedPc("t2","PC",0)]` and `isValid("t1")`.
  - `add records now and survives a reload`: `add("t","TidyTag (LAPTOP)", 1_000)`. A new `TokenStore(file).paired()` equals `[PairedPc("t","TidyTag (LAPTOP)",1_000)]`.
  - `tabs and newlines in a name become spaces`: `add("t","a\tb\nc",1)`. The reloaded name is `"a b c"`.
  - `touch saves once a day`: after `add("t","x",0)`, call `touch("t", 1_000)`. The file is unchanged, since it's the same UTC day. In memory `paired()[0].lastUsed == 1_000`. Then `touch("t", 86_400_000 + 5)`. The reloaded lastUsed is `86_400_005`.
  - `touch of an unknown token does nothing`: `touch("nope", 5)`. `paired()` stays empty and no file is created.
  - In `PairingTest`, add `requestUpdatesLastUsed`: pair, then `tokens.paired()[0].lastUsed > 0`. Call `list(token)` with a valid token and check the lastUsed is `>=` the earlier value. A `list("bad")` gives 401 and changes nothing.
- [ ] **Step 2: Run** `companion\gradlew.bat -p companion :core:test --no-watch-fs`. Expected: compile FAIL (`PairedPc`, `touch` unknown).
- [ ] **Step 3: Implement** in `TokenStore.kt`: a `linkedMapOf<String, PairedPc>`, read with `split('\t', limit = 3)` and `toLongOrNull() ?: 0`. `touch` saves when `old / 86_400_000 != now / 86_400_000`. `add` cleans the name with `replace(Regex("[\t\r\n]"), " ")`. In `Server.kt`, call `tokens.touch(token)` right after the `isValid` check passes.
- [ ] **Step 4: Run** the same command. Expected: all core tests PASS.
- [ ] **Step 5: Commit** `feat(companion): last used per paired PC`.

### Task 2: Paired PCs row shows last used (companion app)

**Files:**
- Modify: `companion/app/src/main/kotlin/dk/tidytag/companion/MainActivity.kt:248-261`
- Modify: `companion/app/src/main/res/values{,-da,-de,-es,-fr,-it,-sv}/strings.xml`

**Interfaces:** Consumes `PairedPc` and `paired()` from Task 1.

- [ ] **Step 1: Strings** `last_used` / `not_used`:
  - en "Last used: %1$s" / "Not used since the update"
  - da "Sidst brugt: %1$s" / "Ikke brugt siden opdateringen"
  - de "Zuletzt verwendet: %1$s" / "Seit dem Update nicht verwendet"
  - es "Último uso: %1$s" / "Sin usar desde la actualización"
  - fr "Dernière utilisation : %1$s" / "Pas utilisé depuis la mise à jour"
  - it "Ultimo utilizzo: %1$s" / "Non usato dall\'aggiornamento"
  - sv "Senast använd: %1$s" / "Inte använd sedan uppdateringen"
- [ ] **Step 2: Row:** the name text becomes a vertical `LinearLayout`.
  - Line 1: the name as today (`ifEmpty { "PC" }`).
  - Line 2: `text(13f, R.color.muted)`, either `getString(R.string.last_used, android.text.format.DateFormat.getDateFormat(this).format(Date(pc.lastUsed)))` or `getString(R.string.not_used)` when lastUsed is 0.
  - `Remove` uses `pc.token`.
- [ ] **Step 3: Build** `companion\gradlew.bat -p companion :app:assembleDebug :app:lintDebug --no-watch-fs`. Expected: BUILD SUCCESSFUL, with no missing-translation lint error.
- [ ] **Step 4: Commit** `feat(companion): show last used under each paired PC`.
- [ ] **Step 5 (owner):** install on the phone and look. Only with the owner's OK.

### Task 3: TidyTag sends "TidyTag (<PC>)" (Rust)

**Files:** Modify `src-tauri/core/src/phone/client.rs:361-365`, tests in its `mod tests`.

**Interfaces:** Produces `fn pair_name(computer: &str) -> String`.

- [ ] **Step 1: Test** `pair_name_names_the_program`: `assert_eq!(pair_name("LAPTOP"), "TidyTag (LAPTOP)"); assert_eq!(pair_name(""), "TidyTag");`
- [ ] **Step 2: Run** `cargo test -p tidytag-core pair_name` from `src-tauri`. Expected: FAIL (not found).
- [ ] **Step 3: Implement** `pair_name`, then use `pair_name(&std::env::var("COMPUTERNAME").unwrap_or_default())` in `pair`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(phone): pair as "TidyTag (<PC>)"`.

### Task 4: Total Commander plugin sends "Total Commander (<PC>)" (branch `tc-plugin`, worktree `..\TidyTag-tcplugin`)

**Files:**
- Modify: `src/phoneclient.pas:75-80,539` (the shared unit)
- Modify: `tcplugin/TidyTagPhone.lpr` (its init)
- Test: `tools/phoneclienttest.lpr`

**Interfaces:**
- Produces: `PairAppName: string = 'TidyTag'` and `function PairName(const Computer: string): string`. `PairName` returns `PairAppName + ' (' + Computer + ')'`, or `PairAppName` alone when `Computer` is empty.

- [ ] **Step 1: Test** in `phoneclienttest.lpr`:
  - `Check(PairName('LAPTOP') = 'TidyTag (LAPTOP)', 'pair name')`
  - set `PairAppName := 'Total Commander'`, then `Check(PairName('LAPTOP') = 'Total Commander (LAPTOP)', 'plugin pair name')`
  - restore `PairAppName` afterwards
- [ ] **Step 2: Build and run** the test with the plugin's FPC, as `tcplugin\build.ps1` finds it. Expected: compile FAIL (`PairName` unknown).
- [ ] **Step 3: Implement** `PairName` and use it in `PairPhone`. Set `PairAppName := 'Total Commander'` in the plugin's initialisation, in `TidyTagPhone.lpr` near `PhoneSettingsFile`.
- [ ] **Step 4: Run** the test, then `tcplugin\build.ps1`. Expected: tests pass and `bin\TidyTagPhone.wfx64` is built.
- [ ] **Step 5: Commit** on `tc-plugin`: `feat(tcplugin): pair as "Total Commander (<PC>)"`. The owner installs the plugin in Total Commander.

### Task 5: Version 2.0.1

**Files:**
- Modify: `package.json`, `src-tauri/Cargo.toml` (and `Cargo.lock` via build), `src-tauri/core/Cargo.toml` if it carries the version
- Modify: `README.md`, only if it names a version

- [ ] **Step 1:** set `2.0.1`, then run `npm test` and `cargo test --workspace`. Expected: all pass, and `make-release.ps1`'s version check matches.
- [ ] **Step 2: Commit** `chore: version 2.0.1`. Release notes, tag and publishing come afterwards, only with the owner's OK.
