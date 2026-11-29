# Remove a paired phone (short design)

**Why:** TidyTag (1.2 and 2.0) can't remove a paired phone. Two "Pixel 9 Pro XL" entries appeared after the
phone got a new id. TidyTag finds a phone by name and takes the first, so the second entry can never be used.

**Goal:** right-click a phone in the folder tree, choose *Remove phone...*, confirm, and it is gone from
TidyTag. A new pairing replaces an earlier entry with the same name, so duplicates can't build up again.
**Non-goals:** touching the phone's own *Paired PCs* list, or keeping one of two same-name entries.

## Approaches
1. Right-click menu on the phone in the tree (picked; owner approved). The phone is chosen where it is shown.
2. A *File* menu item. Needs a separate way to pick the phone.
3. Show the host to tell duplicates apart. Doesn't help, since only the first one by name can ever be used.

## Design
- **Core** `phone::client`:
  - `forget(name)` (exists) removes every entry with that name, case-insensitively.
  - `save_paired` first removes other ids with the same name.
- **App command** `phone_forget(name)`: claims the write lock as `phone_pair` does, calls `forget`, then
  `fsl::reset_phones()`.
- **Renderer**:
  - A right-click on a phone node in the tree opens a menu with `aRemovePhone` ("Fjern telefon...").
  - It confirms with "Fjern %s fra TidyTag? Den skal parres igen for at kunne bruges.", then calls the
    command and reloads the tree.
  - If the open folder is on that phone, TidyTag goes to `C:\`.
- **Texts** in all 7 languages, through `translations.json` and `menudata.js`.
