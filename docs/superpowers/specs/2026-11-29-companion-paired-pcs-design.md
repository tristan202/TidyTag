# Companion: which pairing is which (short design)

**Why:** the Companion app's *Paired PCs* card lists every pairing by the PC's Windows name, so three
pairings from one PC all read "LAPTOP". The owner can't tell which are TidyTag, which is the Total
Commander plugin, or which are dead and can be removed.

**Goal:** each row says what paired and when it was last used.
**Non-goals:** renaming in the app, changes to the HTTP protocol, telling apart pairings made before
this change (they keep their old name; "last used" sorts them out).

## Approaches
1. Program name in the pairing: clients send `pcName` "TidyTag (LAPTOP)" or "Total Commander (LAPTOP)".
   No protocol or app change, but only new pairings get it.
2. "Last used" date per pairing in the app. Also works for existing pairings, from their first use after
   the update.
3. Rename in the app. More UI, and the owner still has to know which is which.

**Picked:** 1 + 2 (the owner's choice), so both what and when show without naming anything by hand.

## Design
- **TidyTag 2.0** (`src-tauri/core/src/phone/client.rs`, pairing) sends `pcName` = `TidyTag (<COMPUTERNAME>)`.
- **Total Commander plugin** (`TidyTag-tcplugin`, its own repository) sends `Total Commander (<COMPUTERNAME>)`.
  These two names are program names and are not translated.
- **Companion core** `TokenStore`: each token gets a last-used time (epoch millis, 0 = unknown).
  - A request with a valid token sets it to now.
  - It's saved to `tokens.txt` only when the day changes, so not on every request.
  - Pairing sets it to now.
  - File line: `token\tname\tlastUsed`. Old two-field lines read as unknown.
  - `paired()` returns name and last used.
- **Companion app** *Paired PCs* row: the name, and below it in muted text "Last used: <date>" (the phone's
  date format, date only) or "Not used since the update" for unknown. New strings in all 7 languages.
- **Versions:** the Companion app goes to 2.1.0, and TidyTag to 2.0.1 for the name change. The release
  (APK, setup, tag) happens only with the owner's OK, as usual.

## Left to the builder
The exact layout of the second line, and the tests: a core unit test for last-used and the old file format,
plus the pairing-name tests on both PC sides.

## Known cost
An older app reading the new three-field file would show "name\t<number>" as the name. That only matters
on a downgrade, which isn't supported.
