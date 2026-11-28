//! 1.2's phonetest.lpr, in its order, with ordinary folders as the "phone", plus the plan's
//! extra cases. Everything is local under %TEMP%.

use super::mirror::Mirror;
use super::*;
use std::path::{Path, PathBuf};

fn work(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tidytag-usb2-{name}-{}", std::process::id()));
    if d.exists() {
        clear_tree(&d);
    }
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Removes a test folder (the manifest is hidden: attributes first).
fn clear_tree(d: &Path) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            clear_tree(&p);
        } else {
            let mut perm = std::fs::metadata(&p).unwrap().permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&p, perm);
            let _ = std::process::Command::new("attrib").args(["-h", "-r"]).arg(&p).status();
            let _ = std::fs::remove_file(&p);
        }
    }
    let _ = std::fs::remove_dir(d);
}

fn same(a: &Path, b: &Path) -> bool {
    std::fs::read(a).ok().is_some() && std::fs::read(a).ok() == std::fs::read(b).ok()
}

fn change(p: &Path) {
    let mut b = std::fs::read(p).unwrap();
    b[0] = b[0].wrapping_add(1);
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(p, b).unwrap();
}

/// The first scan only notes the state; the second sends what did not change in between.
fn sync_twice(m: &mut Mirror, errors: &mut Vec<String>) -> usize {
    let (a, e1) = m.sync(0, false);
    std::thread::sleep(std::time::Duration::from_millis(50));
    let (b, e2) = m.sync(0, false);
    errors.extend(e1);
    errors.extend(e2);
    a + b
}

fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf, Vec<String>) {
    let w = work(name);
    let phone = w.join("phone").join("Rock");
    let mirror = w.join("mirror").join("Rock");
    std::fs::create_dir_all(phone.join("Live")).unwrap();
    let names = vec!["a.mp3".to_string(), "b.mp3".to_string()];
    for (i, n) in names.iter().enumerate() {
        std::fs::write(phone.join(n), vec![i as u8 + 1; 3000]).unwrap();
    }
    std::fs::write(phone.join("Live").join("live.mp3"), vec![9u8; 3000]).unwrap();
    std::fs::write(phone.join(".hidden.mp3"), b"x").unwrap(); // names starting with '.' are skipped
    std::fs::write(phone.join("notes.docx"), b"x").unwrap(); // not wanted on download
    (w, phone, mirror, names)
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[test]
fn phonetest_sequence() {
    let (w, phone, mirror, names) = setup("seq");
    let mut errors = Vec::new();
    // == download
    assert_eq!(download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror), Ok(()), "download");
    assert_eq!(find_mirror_root(&mirror.join("Live")), Some(mirror.clone()), "mirror root found from a subfolder");
    let t0 = std::time::Instant::now();
    assert!(find_mirror_root(Path::new(r"\\TidyTag-Phone\Pixel\Music\Rock")).is_none() && t0.elapsed().as_millis() < 100, "no network lookup");
    for n in &names {
        assert!(same(&phone.join(n), &mirror.join(n)), "copied {n}");
    }
    assert!(same(&phone.join("Live").join("live.mp3"), &mirror.join("Live").join("live.mp3")), "subfolder copied");
    assert!(!mirror.join(".hidden.mp3").exists() && !mirror.join("notes.docx").exists(), "only wanted files");
    let mut m = Mirror::load(&mirror).unwrap();
    assert_eq!(m.sync(0, true).0, 0, "nothing to send right after the download");
    // a working copy may be named differently ('?' and ':' are not allowed here): no rename
    let other = w.join("other").join("Andet navn");
    assert_eq!(download_phone_folder(0, &s(&phone), r"Test\Rock", &other), Ok(()), "download under another name");
    let mut m2 = Mirror::load(&other).unwrap();
    assert!(m2.sync(0, true).0 == 0 && phone.exists(), "phone folder keeps its name");

    // == changed file
    change(&mirror.join(&names[0]));
    assert_eq!(m.sync(0, false).0, 0, "not sent on the first scan (may still be writing)");
    assert_eq!(m.sync(0, false).0, 1, "sent on the second scan");
    assert!(same(&phone.join(&names[0]), &mirror.join(&names[0])), "phone has the change");

    // == rename
    std::fs::rename(mirror.join(&names[0]), mirror.join("Omdøbt ÆØÅ.mp3")).unwrap();
    m.renamed(&mirror.join(&names[0]), &mirror.join("Omdøbt ÆØÅ.mp3"));
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "renamed on the phone");
    assert!(phone.join("Omdøbt ÆØÅ.mp3").exists() && !phone.join(&names[0]).exists(), "new name only");

    // == folder rename
    std::fs::rename(mirror.join("Live"), mirror.join("Koncert")).unwrap();
    m.renamed(&mirror.join("Live"), &mirror.join("Koncert"));
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "folder renamed on the phone");
    assert!(phone.join("Koncert").join("live.mp3").exists() && !phone.join("Live").exists(), "files went along");
    change(&mirror.join("Koncert").join("live.mp3"));
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "change in the renamed folder sent");
    assert!(same(&phone.join("Koncert").join("live.mp3"), &mirror.join("Koncert").join("live.mp3")), "phone has it");

    // == move into a new folder
    std::fs::create_dir_all(mirror.join("CD1")).unwrap();
    std::fs::rename(mirror.join("Omdøbt ÆØÅ.mp3"), mirror.join("CD1").join("01 Flyttet.mp3")).unwrap();
    m.renamed(&mirror.join("Omdøbt ÆØÅ.mp3"), &mirror.join("CD1").join("01 Flyttet.mp3"));
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "moved on the phone");
    assert!(phone.join("CD1").join("01 Flyttet.mp3").exists() && !phone.join("Omdøbt ÆØÅ.mp3").exists(), "in the new folder only");

    // == new and deleted files
    std::fs::write(mirror.join("folder.jpg"), b"jpeg").unwrap();
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "new file sent");
    assert!(same(&phone.join("folder.jpg"), &mirror.join("folder.jpg")), "phone has the new file");
    std::fs::remove_file(mirror.join(&names[1])).unwrap();
    sync_twice(&mut m, &mut errors);
    assert!(phone.join(&names[1]).exists(), "deleted here: still on the phone");

    // == reload and root rename
    let mut m = Mirror::load(&mirror).unwrap();
    assert_eq!(m.sync(0, true).0, 0, "nothing pending after reloading the manifest");
    let renamed = w.join("mirror").join("Rock (2024)");
    std::fs::rename(&mirror, &renamed).unwrap();
    m.renamed(&mirror, &renamed);
    let (n, e) = m.sync(0, true);
    errors.extend(e);
    assert_eq!(n, 1, "picked folder renamed on the phone");
    assert!(w.join("phone").join("Rock (2024)").exists() && !phone.exists(), "phone folder has the new name");
    // stored phone paths below the renamed folder are stale now; found again by name
    change(&renamed.join("Koncert").join("live.mp3"));
    assert_eq!(sync_twice(&mut m, &mut errors), 1, "change below the renamed folder sent");
    assert!(same(&w.join("phone").join("Rock (2024)").join("Koncert").join("live.mp3"), &renamed.join("Koncert").join("live.mp3")), "phone has it");
    assert!(errors.is_empty(), "no errors: {errors:?}");
}

#[test]
fn kept_date_is_still_a_change() {
    let (_w, phone, mirror, names) = setup("date");
    download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror).unwrap();
    let mut m = Mirror::load(&mirror).unwrap();
    let f = mirror.join(&names[0]);
    let old = std::fs::metadata(&f).unwrap().modified().unwrap();
    change(&f);
    std::fs::File::options().write(true).open(&f).unwrap().set_modified(old).unwrap(); // "keep file date"
    let mut errors = Vec::new();
    assert_eq!(sync_twice(&mut m, &mut errors), 1);
    assert!(same(&phone.join(&names[0]), &f));
}

#[test]
fn rename_then_change_both_sent() {
    let (_w, phone, mirror, names) = setup("both");
    download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror).unwrap();
    let mut m = Mirror::load(&mirror).unwrap();
    std::fs::rename(mirror.join(&names[0]), mirror.join("Ny.mp3")).unwrap();
    m.renamed(&mirror.join(&names[0]), &mirror.join("Ny.mp3"));
    change(&mirror.join("Ny.mp3"));
    let mut errors = Vec::new();
    let n = sync_twice(&mut m, &mut errors);
    assert!(n >= 2, "rename and copy: {n}");
    assert!(!phone.join(&names[0]).exists());
    assert!(same(&phone.join("Ny.mp3"), &mirror.join("Ny.mp3")));
    assert!(errors.is_empty(), "{errors:?}");
}

/// The phone's copy can hand back a key that opens the folder, not the file (MTP: no object
/// id). A later rename then finds the file by name instead of renaming the folder.
#[test]
fn file_key_that_opens_a_folder_is_found_by_name() {
    let (_w, phone, mirror, names) = setup("folderkey");
    download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror).unwrap();
    let man = mirror.join(MANIFEST);
    let _ = std::process::Command::new("attrib").args(["-h"]).arg(&man).status();
    let text = std::fs::read_to_string(&man).unwrap();
    let bad: String = text.lines().map(|l| {
        let mut f: Vec<String> = l.split('\t').map(String::from).collect();
        if f[0] == "F" && f[1] == names[0] { f[2] = s(&phone); }
        f.join("\t") + "\r\n"
    }).collect();
    std::fs::write(&man, bad).unwrap();
    let mut m = Mirror::load(&mirror).unwrap();
    std::fs::rename(mirror.join(&names[0]), mirror.join("Ny.mp3")).unwrap();
    m.renamed(&mirror.join(&names[0]), &mirror.join("Ny.mp3"));
    let mut errors = Vec::new();
    sync_twice(&mut m, &mut errors);
    assert!(phone.exists(), "the folder was renamed");
    assert!(same(&phone.join("Ny.mp3"), &mirror.join("Ny.mp3")), "file not renamed");
    assert!(!phone.join(&names[0]).exists());
    assert!(errors.is_empty(), "{errors:?}");
}

/// A mirror made by 1.2 opens in 2.0 and is written back byte for byte.
#[test]
fn manifest_round_trips_1_2_lines() {
    let w = work("manifest");
    let root = w.join("Rock");
    std::fs::create_dir_all(root.join("Live")).unwrap();
    std::fs::write(root.join("a.mp3"), b"abc").unwrap();
    std::fs::write(root.join("Live").join("l.mp3"), b"live").unwrap();
    let stamp = file_stamp(&root.join("a.mp3"));
    let lstamp = file_stamp(&root.join("Live").join("l.mp3"));
    let text = format!(
        "R\tP:14001F50E04FE0\tRock\tPixel 9 Pro XL\\Intern delt lager\\Music\\Rock\tRock\r\n\
         D\tLive\\\tP:AA00\tLive\\\r\n\
         F\ta.mp3\tP:BB00\ta.mp3\t{stamp}\t{}\r\n\
         F\tLive\\l.mp3\tP:CC00\tLive\\l.mp3\t{lstamp}\t{}\r\n",
        file_fingerprint(&root.join("a.mp3")),
        file_fingerprint(&root.join("Live").join("l.mp3"))
    );
    std::fs::write(root.join(MANIFEST), &text).unwrap();
    let m = Mirror::load(&root).unwrap();
    assert_eq!(m.title, r"Pixel 9 Pro XL\Intern delt lager\Music\Rock");
    m.save().unwrap();
    assert_eq!(std::fs::read_to_string(root.join(MANIFEST)).unwrap(), text, "saved as 1.2 wrote it");
}

/// The phone folder gone (unplugged): reported, nothing changed; back again: sent.
#[test]
fn gone_root_reports_and_keeps() {
    let (w, phone, mirror, names) = setup("gone");
    download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror).unwrap();
    let mut m = Mirror::load(&mirror).unwrap();
    change(&mirror.join(&names[0]));
    let away = w.join("phone").join("away");
    std::fs::rename(&phone, &away).unwrap();
    let (n, e) = m.sync(0, true);
    assert_eq!(n, 0);
    assert_eq!(e, vec!["mappen findes ikke længere på telefonen (er den tilsluttet og låst op?)".to_string()]);
    assert!(mirror.join(&names[0]).exists(), "the working copy is kept");
    std::fs::rename(&away, &phone).unwrap();
    let (n, e) = m.sync(0, true);
    assert_eq!((n, e.len()), (1, 0), "{e:?}");
    assert!(same(&phone.join(&names[0]), &mirror.join(&names[0])));
}

#[test]
fn names_and_wanted() {
    assert!(wanted_on_download("a.MP3") && wanted_on_download("cover.jpeg") && wanted_on_download("x.lrc") && wanted_on_download("noext"));
    assert!(!wanted_on_download("a.docx"));
    assert!(mirror_folder_for(r"Pixel\Music:Rock?").ends_with(r"Phone\Pixel_Music_Rock_"));
}

/// TidyTag's own temporary files (a save in progress) never go to the phone.
#[test]
fn own_temp_files_are_not_sent() {
    let (_w, phone, mirror, names) = setup("tmp");
    download_phone_folder(0, &s(&phone), r"Test\Rock", &mirror).unwrap();
    let mut m = Mirror::load(&mirror).unwrap();
    std::fs::write(mirror.join(format!("{}.tidytag-tmp", names[0])), b"half").unwrap();
    let (n, e) = m.sync(0, true);
    assert_eq!((n, e.len()), (0, 0), "{e:?}");
    assert!(!phone.join(format!("{}.tidytag-tmp", names[0])).exists());
}

/// The download empties its folder first: never a drive root or a nameless path (which would be
/// all of Phone\, with other working copies). Only paths are checked here; nothing is deleted.
#[test]
fn working_copy_folder_must_have_a_name() {
    assert!(!is_working_copy_folder(Path::new(r"C:\")));
    assert!(!is_working_copy_folder(Path::new("")));
    assert!(!is_working_copy_folder(Path::new(r"\\server\share")));
    assert!(is_working_copy_folder(&std::env::temp_dir().join("x").join("Rock")));
}
