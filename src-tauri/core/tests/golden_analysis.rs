//! Analysis cross-check against TidyTag 1.2: every file in $TIDYTAG_CORPUS\analysis.jsonl
//! (written by tools\make-analysis-corpus.ps1 (git tag 1.2.0) with 1.2's analysisdump) must give the same
//! ReplayGain values, BPM and key in 2.0, and the album values over all files must match.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use tidytag_core::model::rg_peak_text;
use tidytag_core::musicanalysis::{analyze_file, AnalysisOptions, DEFAULT_MIN_BPM};
use tidytag_core::replaygain::{album_values, measure_file, track_gain_text, Measure};

/// Rust errors are "<text>|<arg>"; 1.2 prints them formatted.
fn formatted(e: &str) -> String {
    let mut parts = e.split('|');
    let mut t = parts.next().unwrap_or("").to_string();
    for a in parts {
        if let Some(i) = t.find("%s").or_else(|| t.find("%d")) {
            t.replace_range(i..i + 2, a);
        }
    }
    t
}

fn num(x: f64, digits: usize) -> String {
    if x.is_infinite() {
        return if x < 0.0 { "-inf".into() } else { "inf".into() };
    }
    format!("{x:.digits$}")
}

fn close(a: &str, b: &str, tol: f64) -> bool {
    if a == b {
        return true; // also "-inf" against "-inf"
    }
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) => (x - y).abs() <= tol,
        _ => a == b,
    }
}

#[test]
fn golden_analysis() {
    let Ok(corpus) = std::env::var("TIDYTAG_CORPUS") else {
        eprintln!("TIDYTAG_CORPUS not set: skipped");
        return;
    };
    let text = std::fs::read_to_string(Path::new(&corpus).join("analysis.jsonl")).expect("run tools\\make-analysis-corpus.ps1 (git tag 1.2.0) first");
    let opt = AnalysisOptions { do_bpm: true, do_key: true, min_bpm: DEFAULT_MIN_BPM };
    let no = AtomicBool::new(false);
    let (mut files, mut bad) = (0, Vec::new());
    let mut measured: Vec<Measure> = Vec::new();
    for line in text.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        if v.get("album").is_some() {
            let refs: Vec<&Measure> = measured.iter().collect();
            let (gain, peak) = album_values(&refs);
            if gain != s("gain") || peak != s("peak") {
                bad.push(format!("album: {gain} {peak} vs {} {}", s("gain"), s("peak")));
            }
            continue;
        }
        files += 1;
        let path = Path::new(&corpus).join("files").join(s("file"));
        let m = measure_file(&path, &no);
        let r = analyze_file(&path, &opt, &no);
        let mut diff = Vec::new();
        let mut check = |what: &str, ours: String, theirs: String, ok: bool| {
            if !ok {
                diff.push(format!("{what}: {ours} vs {theirs}"));
            }
        };
        check("error", formatted(&m.error), s("error"), formatted(&m.error) == s("error"));
        let l = num(m.loudness, 6);
        check("loudness", l.clone(), s("loudness"), close(&l, &s("loudness"), 0.0005));
        check("trackGain", track_gain_text(&m), s("trackGain"), track_gain_text(&m) == s("trackGain"));
        check("trackPeak", rg_peak_text(m.peak), s("trackPeak"), rg_peak_text(m.peak) == s("trackPeak"));
        let bpm = num(r.bpm, 4);
        check("bpm", bpm.clone(), s("bpm"), close(&bpm, &s("bpm"), 0.005));
        check("steady", r.bpm_steady.to_string(), v["steady"].to_string(), Some(r.bpm_steady) == v["steady"].as_bool());
        check("key", r.key.to_string(), v["key"].to_string(), Some(r.key as i64) == v["key"].as_i64());
        let cl = num(r.key_clarity, 4);
        check("clarity", cl.clone(), s("clarity"), close(&cl, &s("clarity"), 0.001));
        check("keyError", formatted(&r.error), s("keyError"), formatted(&r.error) == s("keyError"));
        if !diff.is_empty() {
            bad.push(format!("{}: {}", s("file"), diff.join("; ")));
        }
        if m.error.is_empty() {
            measured.push(m);
        }
    }
    for b in &bad {
        eprintln!("MISMATCH {b}");
    }
    eprintln!("{files} files, {} mismatches", bad.len());
    assert!(files > 0);
    assert!(bad.is_empty(), "{} mismatches", bad.len());
}
