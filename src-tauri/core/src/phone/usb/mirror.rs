//! The working copy ("mirror") of a phone folder and its manifest (.tidytag-phone.txt, the same
//! format as 1.2's, so a mirror made by either opens in the other).
// from: phonesync.pas (TPhoneMirror)

use super::shell::*;
use super::{file_fingerprint, file_stamp, set_hidden, MANIFEST, MAPPEN_FINDES_IKKE};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use windows::Win32::UI::Shell::IShellItem;

const FINDES_IKKE: &str = "%s findes ikke på telefonen";

/// One file or folder of the working copy.
// from: TPhoneEntry
#[derive(Debug, Clone)]
struct Entry {
    /// path relative to the mirror root, as it is now (folders end in '\')
    rel: String,
    /// the phone item's key
    key: String,
    /// its path on the phone (differs after a rename until synced)
    phone_rel: String,
    /// size/write time/change time when last in step with the phone
    stamp: String,
    /// fingerprint of the start and end of the file (where tags live)
    hash: u64,
    is_dir: bool,
}

pub struct Mirror {
    entries: Vec<Entry>,
    /// last scan's stamps: a file is sent once it stops changing
    prev_stamps: HashMap<String, String>,
    pub root: PathBuf,
    /// the picked phone folder
    pub root_key: String,
    /// its name on the phone
    pub root_phone_name: String,
    /// the working copy's own name when last in step (may differ: '?' or ':')
    pub root_local_name: String,
    /// shown to the user: 'Pixel 9 Pro XL\...\Music\Rock'
    pub title: String,
}

fn ci(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
fn starts_ci(s: &str, prefix: &str) -> bool {
    s.to_lowercase().starts_with(&prefix.to_lowercase())
}
/// ExtractFilePath on a rel path: 'CD1\01.mp3' -> 'CD1\', 'a.mp3' -> ''.
fn dir_part(rel: &str) -> String {
    rel.rfind('\\').map_or(String::new(), |i| rel[..=i].to_string())
}
fn name_part(rel: &str) -> String {
    rel.trim_end_matches('\\').rsplit('\\').next().unwrap_or("").to_string()
}
fn parent_dir(rel_dir: &str) -> String {
    dir_part(rel_dir.trim_end_matches('\\'))
}

/// Writes the manifest: CRLF lines, UTF-8 without BOM, hidden (as 1.2's TStringList.SaveToFile).
pub(crate) fn write_manifest(root: &Path, lines: &[String]) -> Result<(), String> {
    let f = root.join(MANIFEST);
    set_hidden(&f, false);
    let mut text = lines.join("\r\n");
    text.push_str("\r\n");
    let mut out = crate::fsl::create(&f)?;
    out.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    out.finish()?;
    drop(out);
    set_hidden(&f, true);
    Ok(())
}

impl Mirror {
    // from: TPhoneMirror.Load
    pub fn load(root: &Path) -> Result<Mirror, String> {
        let root = PathBuf::from(root.to_string_lossy().trim_end_matches('\\'));
        let text = String::from_utf8_lossy(&crate::fsl::read_all(&root.join(MANIFEST))?).into_owned();
        let mut m = Mirror {
            entries: Vec::new(),
            prev_stamps: HashMap::new(),
            root_local_name: root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            root,
            root_key: String::new(),
            root_phone_name: String::new(),
            title: String::new(),
        };
        for line in text.lines() {
            let p: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            if p.len() < 4 {
                continue;
            }
            if p[0] == "R" {
                m.root_key = p[1].into();
                m.root_phone_name = p[2].into();
                m.title = p[3].into();
                if p.len() >= 5 {
                    m.root_local_name = p[4].into();
                }
                continue;
            }
            let is_dir = p[0] == "D";
            let (stamp, hash) = if p.len() >= 6 && !is_dir { (p[4].to_string(), p[5].parse().unwrap_or(0)) } else { (String::new(), 0) };
            m.entries.push(Entry { is_dir, rel: p[1].into(), key: p[2].into(), phone_rel: p[3].into(), stamp, hash });
        }
        Ok(m)
    }

    // from: TPhoneMirror.Save
    pub fn save(&self) -> Result<(), String> {
        let mut lines = vec![format!("R\t{}\t{}\t{}\t{}", self.root_key, self.root_phone_name, self.title, self.root_local_name)];
        for e in &self.entries {
            lines.push(if e.is_dir {
                format!("D\t{}\t{}\t{}", e.rel, e.key, e.phone_rel)
            } else {
                format!("F\t{}\t{}\t{}\t{}\t{}", e.rel, e.key, e.phone_rel, e.stamp, e.hash)
            });
        }
        write_manifest(&self.root, &lines)
    }

    fn index_of(&self, rel: &str) -> Option<usize> {
        self.entries.iter().position(|e| ci(&e.rel, rel))
    }

    /// A file or folder in the mirror was renamed or moved by TidyTag.
    // from: TPhoneMirror.Renamed
    pub fn renamed(&mut self, old: &Path, new: &Path) {
        let root = self.root.to_string_lossy().into_owned();
        let (old, new) = (old.to_string_lossy().trim_end_matches('\\').to_string(), new.to_string_lossy().trim_end_matches('\\').to_string());
        if ci(&old, &root) {
            // the mirror root itself: sent as a rename of the picked phone folder
            self.root = PathBuf::from(new);
            return;
        }
        let r = format!("{root}\\");
        if !starts_ci(&old, &r) || !starts_ci(&new, &r) {
            return;
        }
        let (old_rel, new_rel) = (old[r.len()..].to_string(), new[r.len()..].to_string());
        if crate::fsl::exists_dir(Path::new(&new)) {
            let (o, n) = (format!("{old_rel}\\"), format!("{new_rel}\\"));
            for e in &mut self.entries {
                if starts_ci(&e.rel, &o) {
                    e.rel = format!("{n}{}", &e.rel[o.len()..]);
                }
            }
        } else if let Some(i) = self.index_of(&old_rel) {
            self.entries[i].rel = new_rel;
        }
        let _ = self.save();
    }

    /// Finds an item by its path on the phone, name by name from the picked folder.
    // from: TPhoneMirror.ResolvePhone
    fn resolve_phone(&self, phone_rel: &str) -> Option<IShellItem> {
        let mut cur = item_from(&self.root_key)?;
        for part in phone_rel.trim_end_matches('\\').split('\\') {
            cur = find_child(&cur, part)?;
        }
        Some(cur)
    }

    /// Entry i's phone item: by its stored key, else by name (a stored path goes stale when a
    /// parent folder is renamed).
    // from: TPhoneMirror.PhoneItem
    fn phone_item(&self, i: usize) -> Option<IShellItem> {
        let e = &self.entries[i];
        // the phone's copy can hand back a key that opens the folder (MTP: no object id)
        item_from(&e.key).filter(|it| e.is_dir || !is_folder(it)).or_else(|| if self.entries[i].phone_rel.is_empty() { None } else { self.resolve_phone(&self.entries[i].phone_rel) })
    }

    fn op(owner: isize) -> Option<Op> {
        Op::new(owner, FOF_NOCONFIRMATION | FOF_NOCONFIRMMKDIR | FOFX_EARLYFAILURE | if owner == 0 { FOF_SILENT_UI } else { 0 })
    }

    /// The phone folder for `rel_dir` ('' = the root, else ending in '\'), created on the phone
    /// when missing. Err holds the folder that could not be found or made.
    // from: TPhoneMirror.FolderItem
    fn folder_item(&mut self, owner: isize, rel_dir: &str, err: &mut String) -> Option<IShellItem> {
        err.clear();
        if rel_dir.is_empty() {
            return item_from(&self.root_key);
        }
        if let Some(i) = self.entries.iter().position(|e| e.is_dir && ci(&e.phone_rel, rel_dir)) {
            let r = self.phone_item(i);
            if r.is_none() {
                *err = rel_dir.into();
            }
            return r;
        }
        let parent = self.folder_item(owner, &parent_dir(rel_dir), err)?;
        let name = name_part(rel_dir);
        let mut op = Self::op(owner)?;
        op.new_folder(&parent, &name);
        let res = op.perform();
        let made = res.created.get(&format!("{}\\{name}", item_key(&parent))).and_then(|k| item_from(k));
        let Some(made) = made else {
            *err = rel_dir.into();
            return None;
        };
        self.entries.push(Entry { is_dir: true, rel: rel_dir.into(), phone_rel: rel_dir.into(), key: item_key(&made), stamp: String::new(), hash: 0 });
        Some(made)
    }

    /// Sends what changed; `force` sends files even if they changed since the last scan.
    /// Returns the number of files sent or renamed, and the problems.
    // from: TPhoneMirror.Sync, DoSync
    pub fn sync(&mut self, owner: isize, force: bool) -> (usize, Vec<String>) {
        let mut errors = Vec::new();
        let mut n = 0;
        let Some(mut root_item) = item_from(&self.root_key) else {
            return (0, vec![MAPPEN_FINDES_IKKE.into()]);
        };
        // new files here: not on the phone yet
        let known: std::collections::HashSet<String> = self.entries.iter().filter(|e| !e.is_dir).map(|e| e.rel.to_lowercase()).collect();
        let mut fresh = Vec::new();
        new_files(&self.root, "", &known, &mut fresh);
        for rel in fresh {
            self.entries.push(Entry { is_dir: false, rel, key: String::new(), phone_rel: String::new(), stamp: String::new(), hash: 0 });
        }
        // 1. the picked folder itself was renamed (only a rename done here counts: the working
        //    copy's name may differ from the phone's)
        let local_name = self.root.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        if !ci(&local_name, &self.root_local_name) {
            if let Some(mut op) = Self::op(owner) {
                op.rename(&root_item, &local_name);
                let r = op.perform();
                errors.extend(r.errors);
                if let Some(k) = r.created.get(&self.root_key) {
                    self.root_key = k.clone();
                    self.root_phone_name = local_name.clone();
                    self.root_local_name = local_name.clone();
                    self.title = format!("{}{local_name}", dir_part(&self.title));
                    n += 1;
                }
                let _ = self.save();
                match item_from(&self.root_key) {
                    Some(r) => root_item = r,
                    None => return (n, errors),
                }
            }
        }
        let _ = &root_item;
        // 2. folders renamed or moved, parents first
        for depth in 1..=32usize {
            let count = self.entries.len();
            for i in 0..count {
                let e = &self.entries[i];
                if !(e.is_dir && e.rel != e.phone_rel && e.rel.split('\\').count() == depth + 1) {
                    continue;
                }
                let (rel, phone_rel) = (e.rel.clone(), e.phone_rel.clone());
                let item = self.phone_item(i);
                let mut err = String::new();
                let dest = self.folder_item(owner, &parent_dir(&rel), &mut err);
                let (Some(item), Some(dest)) = (item, dest) else {
                    errors.push(format!("{FINDES_IKKE}|{phone_rel}"));
                    continue;
                };
                let Some(mut op) = Self::op(owner) else { continue };
                if ci(&parent_dir(&rel), &parent_dir(&phone_rel)) {
                    op.rename(&item, &name_part(&rel));
                } else {
                    op.move_to(&item, &dest, &name_part(&rel));
                }
                let r = op.perform();
                errors.extend(r.errors);
                let Some(new_key) = r.created.get(&item_key(&item)).cloned() else { continue };
                // the files and folders inside went along
                for (j, x) in self.entries.iter_mut().enumerate() {
                    if j != i && starts_ci(&x.phone_rel, &phone_rel) {
                        x.phone_rel = format!("{rel}{}", &x.phone_rel[phone_rel.len()..]);
                    }
                }
                self.entries[i].key = new_key;
                self.entries[i].phone_rel = rel;
                n += 1;
                let _ = self.save();
            }
        }
        // 3. files: renamed/moved, and changed content
        let mut copies = Vec::new();
        let mut stamps = HashMap::new();
        for i in 0..self.entries.len() {
            if self.entries[i].is_dir {
                continue;
            }
            let rel = self.entries[i].rel.clone();
            let local = self.root.join(&rel);
            if !crate::fsl::exists_file(&local) {
                continue; // deleted or moved out here: left alone on the phone
            }
            let stamp = file_stamp(&local);
            stamps.insert(rel.to_lowercase(), stamp.clone());
            if !self.entries[i].key.is_empty() && rel != self.entries[i].phone_rel {
                let phone_rel = self.entries[i].phone_rel.clone();
                let item = self.phone_item(i);
                let mut err = String::new();
                let dest = self.folder_item(owner, &dir_part(&rel), &mut err);
                if item.is_none() {
                    errors.push(format!("{FINDES_IKKE}|{phone_rel}"));
                }
                if !err.is_empty() {
                    errors.push(err);
                }
                if let (Some(item), Some(dest), Some(mut op)) = (item, dest, Self::op(owner)) {
                    if ci(&dir_part(&rel), &dir_part(&phone_rel)) {
                        op.rename(&item, &name_part(&rel));
                    } else {
                        op.move_to(&item, &dest, &name_part(&rel));
                    }
                    let r = op.perform();
                    errors.extend(r.errors);
                    if let Some(k) = r.created.get(&item_key(&item)).cloned() {
                        self.entries[i].key = k;
                        self.entries[i].phone_rel = rel.clone();
                        n += 1;
                        let _ = self.save();
                    }
                }
            }
            if stamp == self.entries[i].stamp {
                continue;
            }
            // send only what has stopped changing (a save may still be writing)
            if !force && self.prev_stamps.get(&rel.to_lowercase()) != Some(&stamp) {
                continue;
            }
            let h = file_fingerprint(&local);
            if !self.entries[i].key.is_empty() && h == self.entries[i].hash {
                self.entries[i].stamp = stamp; // touched, not changed
                continue;
            }
            copies.push(i);
        }
        self.prev_stamps = stamps;
        for i in copies {
            let rel = self.entries[i].rel.clone();
            let local = self.root.join(&rel);
            let item = item_from(&local.to_string_lossy());
            let mut err = String::new();
            let dest = self.folder_item(owner, &dir_part(&rel), &mut err);
            if !err.is_empty() {
                errors.push(err);
            }
            if dest.is_none() {
                errors.push(format!("{FINDES_IKKE}|{}", dir_part(&rel)));
            }
            let (Some(item), Some(dest), Some(mut op)) = (item, dest, Self::op(owner)) else { continue };
            let (stamp, h) = (file_stamp(&local), file_fingerprint(&local));
            op.copy_to(&item, &dest); // replaces the phone's file of the same name
            let r = op.perform();
            errors.extend(r.errors);
            let Some(k) = r.created.get(&item_key(&item)).cloned() else { continue };
            // by name: the key the phone's copy hands back may not open the file
            let k = find_child(&dest, &name_part(&rel)).map(|c| item_key(&c)).unwrap_or(k);
            let e = &mut self.entries[i];
            e.key = k;
            e.phone_rel = rel;
            e.stamp = stamp;
            e.hash = h;
            n += 1;
            let _ = self.save();
        }
        let _ = self.save();
        (n, errors)
    }
}

/// The child of `folder` named `name` (Explorer may hide extensions: a unique stem match counts).
fn find_child(folder: &IShellItem, name: &str) -> Option<IShellItem> {
    let kids = children(folder);
    let names: Vec<String> = kids.iter().map(|k| item_name(k, NAME_NORMAL)).collect();
    let exact = names.iter().position(|n| ci(n, name));
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let loose: Vec<usize> = names.iter().enumerate().filter(|(_, n)| ci(n, &stem)).map(|(i, _)| i).collect();
    let i = exact.or(if loose.len() == 1 { Some(loose[0]) } else { None })?;
    kids.into_iter().nth(i)
}

/// The files of the working copy that the manifest does not know yet.
fn new_files(root: &Path, rel_dir: &str, known: &std::collections::HashSet<String>, out: &mut Vec<String>) {
    for e in crate::fsl::list_dir(&root.join(rel_dir)).unwrap_or_default() {
        if e.name == MANIFEST {
            continue;
        }
        let rel = format!("{rel_dir}{}", e.name);
        if e.is_dir {
            new_files(root, &format!("{rel}\\"), known, out);
        } else if !known.contains(&rel.to_lowercase()) && !e.name.to_lowercase().ends_with(".tmp") && !e.name.to_lowercase().ends_with(".tidytag-tmp") {
            // .tidytag-tmp: TidyTag's own save in progress
            out.push(rel);
        }
    }
}
