//! The core on phone paths (phase 9a): tag writing, scanning, renaming and file operations on
//! files served by the Companion's desktop jar must give exactly what they give on the PC.

use crate::fsl::{is_phone_path, reset_phones};
use crate::phone::client::{discover, save_paired, set_phone_settings_file};
use crate::phone::testserver::{scratch, Server, DISCOVERY, PORT};
use std::path::{Path, PathBuf};

const P: &str = r"\\TidyTag-Phone\Testtelefon\";

fn pp(rel: &str) -> PathBuf {
    PathBuf::from(format!("{P}{rel}"))
}

fn setup(name: &str) -> Option<(Server, PathBuf, PathBuf)> {
    let work = scratch(name);
    let root = work.join("root");
    std::fs::create_dir_all(root.join("Music")).unwrap();
    std::fs::create_dir_all(work.join("local")).unwrap();
    let server = Server::start(&root)?; // holds the test lock before the shared settings file changes
    set_phone_settings_file(Some(work.join("phones.ini")));
    let info = discover(1500, DISCOVERY).into_iter().find(|i| i.port == PORT).expect("no phone");
    save_paired(&info, "tok");
    reset_phones();
    Some((server, root, work.join("local")))
}

fn corpus_file(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("TIDYTAG_CORPUS").ok()?).join("files").join(name);
    p.exists().then_some(p)
}

// one file per writer: ID3, FLAC, MP4, Ogg, APE, RIFF/AIFF, ASF
const FILES: [&str; 7] = ["mp3-2.mp3", "flac-1.flac", "m4a-4.m4a", "ogg-1.ogg", "ape-1.ape", "aif-1.aif", "wma-1.wma"];

#[test]
fn tag_scenarios_on_phone_equal_local() {
    let Some((_s, root, local)) = setup("scen") else { return };
    if corpus_file(FILES[0]).is_none() {
        eprintln!("TIDYTAG_CORPUS not set: skipped");
        return;
    }
    for f in FILES {
        let src = corpus_file(f).unwrap();
        for s in 1..=3u8 {
            let (l, r) = (local.join(f), root.join("Music").join(f));
            std::fs::copy(&src, &l).unwrap();
            std::fs::copy(&src, &r).unwrap();
            reset_phones(); // changed behind TidyTag's back: what it knew of the file is forgotten
            for path in [l.clone(), pp(&format!(r"Music\{f}"))] {
                let mut info = crate::read::read_audio_info(&path, true);
                assert!(info.error.is_empty(), "{f}: {}", info.error);
                crate::scenario::apply(&mut info, s);
                crate::write::write_audio_tags(&mut info, &crate::write::WriteOptions::default()).unwrap_or_else(|e| panic!("{f} {s}: {e}"));
            }
            assert!(std::fs::read(&l).unwrap() == std::fs::read(&r).unwrap(), "{f} scenario {s}: phone bytes differ from local");
        }
        crate::tagremove::remove_all_tags(&local.join(f), &crate::write::WriteOptions::default()).unwrap();
        crate::tagremove::remove_all_tags(&pp(&format!(r"Music\{f}")), &crate::write::WriteOptions::default()).unwrap();
        assert!(std::fs::read(local.join(f)).unwrap() == std::fs::read(root.join("Music").join(f)).unwrap(), "{f}: remove tags differs");
        assert!(!root.join("Music").join(format!("{f}.tidytag-tmp")).exists());
    }
}

#[test]
fn rewrite_does_not_upload_audio() {
    let Some((_s, root, _l)) = setup("upload") else { return };
    let Some(src) = corpus_file("mp3-2.mp3") else { return };
    std::fs::copy(&src, root.join("Music").join("big.mp3")).unwrap();
    let path = pp(r"Music\big.mp3");
    let phone = crate::fsl::phone_for_path(&path).unwrap();
    let mut info = crate::read::read_audio_info(&path, true);
    info.set_field(crate::model::TagField::Lyrics, &"x".repeat(100_000), true); // the tag must grow
    let before = phone.bytes_sent();
    crate::write::write_audio_tags(&mut info, &crate::write::WriteOptions::default()).unwrap();
    let sent = phone.bytes_sent() - before;
    assert!(sent < 400_000, "a 7 MB file sent {sent} bytes");
    assert_eq!(crate::read::read_audio_info(&path, false).field(crate::model::TagField::Lyrics).len(), 100_000);
}

#[test]
fn scan_reads_phone_folder() {
    let Some((_s, root, local)) = setup("scan") else { return };
    let Some(_) = corpus_file(FILES[0]) else { return };
    for f in FILES {
        std::fs::copy(corpus_file(f).unwrap(), root.join("Music").join(f)).unwrap();
        std::fs::copy(corpus_file(f).unwrap(), local.join(f)).unwrap();
    }
    let no = std::sync::atomic::AtomicBool::new(false);
    let run = |dir: &Path| {
        let mut all = Vec::new();
        crate::scan::scan(dir, false, &no, |b| all.extend(b), |_, _| {});
        all.sort_by_key(|i| i.path.file_name().unwrap().to_owned());
        all
    };
    let (ph, lo) = (run(&pp("Music")), run(&local));
    assert_eq!(ph.len(), FILES.len());
    for (a, b) in ph.iter().zip(&lo) {
        assert!(is_phone_path(&a.path));
        assert_eq!(a.path.file_name(), b.path.file_name());
        assert_eq!(a.fields, b.fields, "{:?}", a.path);
        assert_eq!((a.duration, a.bitrate, a.file_size, a.error.as_str()), (b.duration, b.bitrate, b.file_size, b.error.as_str()));
    }
}

#[test]
fn phone_names_rename() {
    let Some((_s, root, _l)) = setup("ren") else { return };
    std::fs::write(root.join("Music").join("a.mp3"), b"x").unwrap();
    // the desktop jar stores on Windows, which refuses '?' (Android allows it): 1.2's filelayertest
    // name; the '?' mapping itself is pinned by fsl's phone_paths_and_names
    let q = "Æblegrød & co (100%).mp3";
    let mut plan = vec![crate::rename::PlanItem {
        old_name: pp(r"Music\a.mp3").to_string_lossy().into(),
        new_name: pp(&format!(r"Music\Ny\{q}")).to_string_lossy().into(),
        status: crate::rename::RenameStatus::Ok,
        detail: String::new(),
    }];
    let log = crate::rename::execute_rename(&mut plan);
    assert_eq!(log.len(), 1, "{plan:?}");
    assert!(crate::fsl::exists_file(&pp(&format!(r"Music\Ny\{q}"))));
    let mut errors = Vec::new();
    crate::rename::undo_rename(&log, &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    assert!(root.join("Music").join("a.mp3").exists(), "renamed back");
}

#[test]
fn fileops_rules() {
    let Some((_s, root, local)) = setup("ops") else { return };
    std::fs::write(root.join("Music").join("a.mp3"), b"abc").unwrap();
    std::fs::write(local.join("pc.mp3"), b"pc").unwrap();
    let r = crate::fileops::copy_or_move_files(&[local.join("pc.mp3")], &pp("Music"), false);
    assert_eq!(r.count, 0);
    assert!(r.errors[0].ends_with("kan ikke kopieres eller flyttes mellem pc'en og telefonen"), "{:?}", r.errors);
    let r = crate::fileops::copy_or_move_files(&[pp(r"Music\a.mp3")], &pp(r"Music\Kopi"), false);
    assert_eq!(r.count, 1, "{:?}", r.errors);
    assert_eq!(std::fs::read(root.join("Music").join("Kopi").join("a.mp3")).unwrap(), b"abc", "phone to phone copy");
    let mut errors = Vec::new();
    assert_eq!(crate::fileio::recycle_files(&[pp(r"Music\a.mp3")], &mut errors), 0);
    assert!(errors[0].starts_with("a.mp3: ") && errors[0].contains("telefonens papirkurv"), "{errors:?}"); // the desktop storage refuses the trash
    assert!(root.join("Music").join("a.mp3").exists());
}

/// Every file access of the core goes through fsl: a direct std::fs call on a phone path would
/// make Windows look up \\TidyTag-Phone on the network.
#[test]
fn no_std_fs_on_phone_paths() {
    // PC-only modules: settings, decoding/analysis (refused on phones), the export/import files,
    // and the layer itself
    const ALLOWED: [&str; 9] = ["fsl.rs", "settings.rs", "decode.rs", "mediacodec.rs", "musicanalysis.rs", "export.rs", "phone_tests.rs", "testserver.rs", "shell.rs"];
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    // the app crate's commands too; shell.rs is PC-only (Explorer, Properties: guarded on phones)
    let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("src");
    let mut bad = Vec::new();
    let mut stack = vec![src, app];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".rs") || ALLOWED.contains(&name.as_str()) || name.ends_with("_tests.rs") || p.components().any(|c| c.as_os_str() == "bin") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            let code = text.split("#[cfg(test)]").next().unwrap(); // tests may use std::fs on local files
            for (i, line) in code.lines().enumerate() {
                let l = line.trim_start();
                if l.starts_with("//") {
                    continue;
                }
                if ["std::fs::", "File::open", "File::create", "OpenOptions::new", "fs::read_dir", "fs::metadata", ".exists()", ".is_file()", ".is_dir()", "metadata()"].iter().any(|k| l.contains(k)) {
                    bad.push(format!("{name}:{}: {l}", i + 1));
                }
            }
        }
    }
    assert!(bad.is_empty(), "direct file access outside fsl:\n{}", bad.join("\n"));
}

/// 1.2's scan thread ends at the first phone error and the status bar shows it; the tracks
/// read so far are kept (scanthread.pas, mainform ErrorText).
#[test]
fn scan_stops_when_the_phone_goes() {
    let Some((mut s, root, _l)) = setup("scanlost") else { return };
    for i in 0..120 {
        std::fs::write(root.join("Music").join(format!("{i:03}.mp3")), b"not really audio").unwrap();
    }
    let no = std::sync::atomic::AtomicBool::new(false);
    let mut stopped = false;
    let (count, error) = crate::scan::scan(&pp("Music"), false, &no, |_| {}, |_, _| {
        if !stopped {
            s.stop(); // gone after the listing, before the first prefetch
            stopped = true;
        }
    });
    assert_eq!(count, 0, "nothing read after the phone went");
    assert!(error.starts_with("Telefonen svarer ikke"), "{error}");
    reset_phones();
    let (_, error) = crate::scan::scan(&pp("Music"), false, &no, |_| {}, |_, _| {});
    assert!(!error.is_empty(), "a folder that cannot be listed is an error too");
}
