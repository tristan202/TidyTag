//! MP3Gain: changes the volume of an MP3 by adding to `global_gain` in every frame (1 step =
//! 1.5 dB), without re-encoding. The steps are remembered in the ID3v2 tag as TXXX:MP3GAIN_UNDO in
//! mp3gain's own form ("+003,+003,N" = add 3 to get the original back), so it can be undone exactly.

use crate::fileio::{replace_file_with, temp_file_for};
use crate::model::{parse_rg_gain, rg_gain_text, rg_peak_text, TagField};
use crate::read::read_audio_info;
use crate::tags::id3::{decode_id3_text, parse_id3v2, skip_terminated};
use crate::tags::mp3::parse_mpeg_header;
use crate::write::WriteOptions;
use std::ops::Range;
use std::path::Path;

pub const STEP_DB: f64 = 1.5;
const UNDO: &str = "MP3GAIN_UNDO";
const NO_FRAMES: &str = "ingen MP3-lyd fundet i filen";
const NO_ROOM: &str = "lydstyrken kan ikke ændres så meget i denne fil";

/// Where the MPEG frames may be: after ID3v2, before ID3v1.
fn audio_range(b: &[u8]) -> Result<Range<usize>, String> {
    let (_, tag) = parse_id3v2(&mut std::io::Cursor::new(b)).map_err(|e| e.to_string())?;
    let end = if b.len() >= 128 && b[b.len() - 128..].starts_with(b"TAG") { b.len() - 128 } else { b.len() };
    Ok((tag as usize).min(end)..end)
}

fn bits(b: &[u8], pos: usize, n: usize) -> u32 {
    (pos..pos + n).fold(0, |v, p| (v << 1) | ((b[p / 8] >> (7 - p % 8)) & 1) as u32)
}

fn set_byte(b: &mut [u8], pos: usize, v: u8) {
    for i in 0..8 {
        let (p, bit) = (pos + i, (v >> (7 - i)) & 1);
        b[p / 8] = (b[p / 8] & !(1 << (7 - p % 8))) | (bit << (7 - p % 8));
    }
}

/// CRC-16 of a protected frame: the last two header bytes and the side info.
fn crc16(crc: u16, data: &[u8]) -> u16 {
    data.iter().fold(crc, |c, &x| {
        (0..8).fold(c ^ ((x as u16) << 8), |c, _| if c & 0x8000 != 0 { (c << 1) ^ 0x8005 } else { c << 1 })
    })
}

/// Calls `f` with each audio frame and the bit positions of its global_gain values (granules
/// without data are left out: their gain means nothing). Returns the number of frames.
fn each_frame(b: &mut [u8], range: Range<usize>, mut f: impl FnMut(&mut [u8], &[usize])) -> usize {
    let (mut p, end, mut frames, mut first) = (range.start, range.end, 0, true);
    let b = &mut b[..end];
    let mut synced = false;
    while p + 4 <= end {
        let h = parse_mpeg_header(b, p).filter(|h| h.layer == 3);
        let next_ok = |n: usize| n + 4 > end || parse_mpeg_header(b, n).is_some_and(|x| x.layer == 3);
        let Some(h) = h.filter(|h| {
            let next = p + h.frame_len as usize;
            // out of step, a frame only counts with another one right after it
            next <= end && (synced || next_ok(next))
        }) else {
            synced = false;
            p += 1;
            continue;
        };
        synced = true;
        let fr = &mut b[p..p + h.frame_len as usize];
        p += fr.len();
        let v1 = h.version == 1;
        let ch = if h.mono { 1 } else { 2 };
        let side_len = match (v1, h.mono) { (true, true) => 17, (true, false) => 32, (false, true) => 9, (false, false) => 17 };
        let protected = fr[1] & 1 == 0;
        let side = if protected { 6 } else { 4 };
        if fr.len() < side + side_len {
            continue;
        }
        // the information frame of LAME and others holds no sound
        let at = |o: usize, s: &[u8]| fr.get(o..o + 4) == Some(s);
        if std::mem::take(&mut first) && (at(4 + side_len, b"Xing") || at(4 + side_len, b"Info") || at(36, b"VBRI")) {
            continue;
        }
        let (start, granules, size) = match (v1, h.mono) {
            (true, true) => (9 + 5 + 4, 2, 59),
            (true, false) => (9 + 3 + 8, 2, 59),
            (false, true) => (8 + 1, 1, 63),
            (false, false) => (8 + 2, 1, 63),
        };
        let gains: Vec<usize> = (0..granules * ch)
            .map(|g| side * 8 + start + g * size)
            .filter(|&g| bits(fr, g, 12) > 0) // part2_3_length
            .map(|g| g + 12 + 9) // big_values
            .collect();
        f(fr, &gains);
        if protected {
            let c = crc16(crc16(0xFFFF, &fr[2..4]), &fr[side..side + side_len]);
            fr[4..6].copy_from_slice(&c.to_be_bytes());
        }
        frames += 1;
    }
    frames
}

/// Adds `steps` to every global_gain, or changes nothing when one of them would leave 0..255
/// (a clamped value could not be undone).
fn change(b: &mut [u8], steps: i32) -> Result<(), String> {
    let range = audio_range(b)?;
    let (mut lo, mut hi) = (255, 0);
    let mut probe = b.to_vec();
    let frames = each_frame(&mut probe, range.clone(), |fr, gains| {
        for &g in gains {
            let v = bits(fr, g, 8) as i32;
            lo = lo.min(v);
            hi = hi.max(v);
        }
    });
    if frames == 0 {
        return Err(NO_FRAMES.into());
    }
    if lo <= hi && (lo + steps < 0 || hi + steps > 255) {
        return Err(NO_ROOM.into());
    }
    each_frame(b, range, |fr, gains| {
        for &g in gains {
            let v = bits(fr, g, 8) as i32 + steps;
            set_byte(fr, g, v as u8);
        }
    });
    Ok(())
}

fn undo_text(b: &[u8]) -> Option<String> {
    let (tag, _) = parse_id3v2(&mut std::io::Cursor::new(b)).ok()?;
    tag?.frames.iter().filter(|f| f.id == "TXXX").find_map(|f| {
        let d = f.data.as_deref().filter(|d| d.len() > 2)?;
        let p = skip_terminated(d, 1, d[0]);
        (decode_id3_text(d, 1, p - 1, d[0]).eq_ignore_ascii_case(UNDO)).then(|| decode_id3_text(d, p, d.len() as i64 - p, d[0]))
    })
}

/// The steps to add to get the original volume back; None when the file is not changed. A file
/// where another program changed the two channels differently is not ours to undo.
fn undo_steps(b: &[u8]) -> Result<Option<i32>, String> {
    let Some(t) = undo_text(b) else { return Ok(None) };
    let v: Vec<Option<i32>> = t.split(',').take(2).map(|x| x.trim().trim_start_matches('+').parse().ok()).collect();
    match v[..] {
        [Some(l), Some(r)] if l == r => Ok((l != 0).then_some(l)),
        _ => Err(NO_ROOM.into()),
    }
}

/// How many steps the file has been changed by (0 = original).
pub fn applied_steps(path: &Path) -> i32 {
    // only the tag is needed, and it is at the start
    let head = || -> Option<Vec<u8>> {
        let mut f = crate::fsl::open_read(path).ok()?;
        let h = crate::text::read_at(&mut f, 0, 10).ok()?;
        if h.len() < 10 || !h.starts_with(b"ID3") {
            return None;
        }
        crate::text::read_at(&mut f, 0, crate::text::syncsafe32(&h, 6) as u64 + 20).ok()
    };
    head().and_then(|b| undo_steps(&b).ok().flatten()).map_or(0, |s| -s)
}

/// Changes the volume by `steps` and remembers it in the tag; ReplayGain values in the file follow.
/// Works on a copy that replaces the file at the end.
pub fn apply(path: &Path, steps: i32, opt: &WriteOptions) -> Result<(), String> {
    if steps == 0 {
        return Ok(());
    }
    let mut info = read_audio_info(path, true);
    if !info.error.is_empty() {
        return Err(info.error);
    }
    let mut b = crate::fsl::read_all(path)?;
    let undo = undo_steps(&b)?.unwrap_or(0) - steps;
    change(&mut b, steps)?;
    for f in [TagField::RgTrackGain, TagField::RgAlbumGain] {
        if let Some(g) = parse_rg_gain(info.field(f)) {
            info.put(f, &rg_gain_text(g - steps as f64 * STEP_DB));
        }
    }
    for f in [TagField::RgTrackPeak, TagField::RgAlbumPeak] {
        if let Ok(p) = info.field(f).parse::<f64>() {
            info.put(f, &rg_peak_text(p * 2f64.powf(steps as f64 / 4.0)));
        }
    }
    info.txxx = vec![(UNDO.into(), if undo == 0 { String::new() } else { format!("{undo:+04},{undo:+04},N") })];
    let temp = temp_file_for(path);
    let written = (|| {
        let mut f = crate::fsl::create(&temp)?;
        std::io::Write::write_all(&mut f, &b).map_err(|e| e.to_string())?;
        f.finish()?;
        drop(f);
        crate::tags::id3_write::write(&temp, &info, opt)
    })();
    if let Err(e) = written {
        let _ = crate::fsl::delete(&temp);
        return Err(e);
    }
    replace_file_with(&temp, path)
}

/// Back to the original volume. False when the file was not changed.
pub fn undo(path: &Path, opt: &WriteOptions) -> Result<bool, String> {
    match undo_steps(&crate::fsl::read_all(path)?)? {
        Some(s) => apply(path, s, opt).map(|_| true),
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stereo frame (128 kbit/s, 44.1 kHz) with these gains; `crc` = protected.
    fn frame(gains: [u8; 4], crc: bool) -> Vec<u8> {
        let mut f = vec![0u8; 417];
        f[..4].copy_from_slice(&[0xFF, if crc { 0xFA } else { 0xFB }, 0x90, 0x00]);
        let side = if crc { 6 } else { 4 };
        for (i, g) in gains.into_iter().enumerate() {
            let p = side * 8 + 20 + i * 59;
            f[p / 8] |= 1 << (7 - p % 8); // part2_3_length > 0
            set_byte(&mut f, p + 21, g);
        }
        f
    }

    fn file(name: &str, frames: &[Vec<u8>]) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-mp3gain-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.mp3");
        std::fs::write(&p, frames.concat()).unwrap();
        p
    }

    fn gains(b: &[u8]) -> Vec<u32> {
        let mut out = Vec::new();
        let mut b = b.to_vec();
        let r = audio_range(&b).unwrap();
        each_frame(&mut b, r, |fr, g| out.extend(g.iter().map(|&p| bits(fr, p, 8))));
        out
    }

    fn audio(b: &[u8]) -> Vec<u8> {
        b[audio_range(b).unwrap()].to_vec()
    }

    #[test]
    fn apply_and_undo_give_the_same_audio_back() {
        let mut info_frame = frame([0; 4], false);
        info_frame[36..40].copy_from_slice(b"Info");
        let p = file("undo", &[info_frame.clone(), frame([100, 101, 102, 103], false), frame([150, 151, 152, 153], false)]);
        let before = std::fs::read(&p).unwrap();
        apply(&p, -3, &WriteOptions::default()).unwrap();
        let b = std::fs::read(&p).unwrap();
        assert_eq!(gains(&b), [97, 98, 99, 100, 147, 148, 149, 150]);
        assert_eq!(audio(&b)[..417], info_frame[..]);
        assert_eq!(applied_steps(&p), -3);
        assert_eq!(undo_text(&b).unwrap(), "+003,+003,N");
        apply(&p, 1, &WriteOptions::default()).unwrap();
        assert_eq!(applied_steps(&p), -2);
        // an ordinary save keeps the undo value
        let mut i = read_audio_info(&p, true);
        i.put(TagField::Title, "Ny");
        crate::write::write_audio_tags(&mut i, &WriteOptions::default()).unwrap();
        assert!(undo(&p, &WriteOptions::default()).unwrap());
        assert_eq!(audio(&std::fs::read(&p).unwrap()), before);
        assert_eq!(applied_steps(&p), 0);
        assert!(!undo(&p, &WriteOptions::default()).unwrap());
        assert_eq!(read_audio_info(&p, false).field(TagField::Title), "Ny");
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_change_that_cannot_be_undone_is_refused() {
        let p = file("range", &[frame([2, 100, 100, 100], false), frame([100; 4], false)]);
        let before = std::fs::read(&p).unwrap();
        assert_eq!(apply(&p, -3, &WriteOptions::default()).unwrap_err(), NO_ROOM);
        assert_eq!(std::fs::read(&p).unwrap(), before);
        assert!(!temp_file_for(&p).exists());
        std::fs::write(&p, b"no audio here").unwrap();
        assert_eq!(apply(&p, 1, &WriteOptions::default()).unwrap_err(), NO_FRAMES);
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }

    #[test]
    fn protected_frames_get_a_new_crc_and_replaygain_follows() {
        assert_eq!(crc16(0, b"123456789"), 0xFEE8); // CRC-16/UMTS check value
        let p = file("crc", &[frame([100; 4], true), frame([100; 4], true)]);
        let mut i = read_audio_info(&p, true);
        i.put(TagField::RgTrackGain, "-4.00 dB");
        i.put(TagField::RgTrackPeak, "1.000000");
        crate::write::write_audio_tags(&mut i, &WriteOptions::default()).unwrap();
        apply(&p, -4, &WriteOptions::default()).unwrap();
        let a = audio(&std::fs::read(&p).unwrap());
        assert_eq!(a[4..6], crc16(crc16(0xFFFF, &a[2..4]), &a[6..38]).to_be_bytes());
        assert_eq!(gains(&a), [96; 8]);
        let i = read_audio_info(&p, false);
        assert_eq!((i.field(TagField::RgTrackGain), i.field(TagField::RgTrackPeak)), ("2.00 dB", "0.500000"));
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
