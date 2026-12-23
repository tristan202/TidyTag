//! Decoding to float PCM: WAV/AIFF read directly, everything else through Windows Media
//! Foundation — exactly as 1.2 does it.
// from: audiodecode.pas, mfdecode.pas

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const CANCELLED: &str = "afbrudt";
const UNKNOWN_FORMAT: &str = "ukendt lydformat";
const NO_AUDIO: &str = "ingen lyddata";
const MF_MISSING: &str = "Windows Media Foundation findes ikke på denne computer";
/// rsKanIkkeAabnes and rsAfkodningsfejl; sent as "<text>|<arg>"
#[cfg(not(target_os = "android"))]
const CANNOT_OPEN: &str = "filen kan ikke afkodes af Windows (codec mangler?) – fejl %s";
#[cfg(target_os = "android")]
const CANNOT_OPEN: &str = "filen kan ikke afkodes af telefonen (fejl %s)";
const DECODE_ERROR: &str = "afkodningsfejl %s";

/// Where decoded audio goes: the format (again when it changes), then interleaved floats.
pub trait PcmSink {
    fn format(&mut self, rate: u32, channels: u32) -> Result<(), String>;
    fn data(&mut self, interleaved: &[f32]);
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    /// WAV/AIFF, but compressed or otherwise not read here: another decoder may try
    NotPcm,
    Text(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Int,
    UInt8,
    Float,
}

// from: Extended80 — 80-bit IEEE extended (AIFF sample rate)
fn extended80(b: &[u8]) -> f64 {
    let expo = (((b[0] & 0x7F) as i32) << 8) | b[1] as i32;
    let mant = b[2..10].iter().fold(0u64, |m, &x| (m << 8) | x as u64);
    if expo == 0 && mant == 0 {
        return 0.0;
    }
    let mut r = mant as f64 * 2f64.powi(expo - 16383 - 63);
    if b[0] & 0x80 != 0 {
        r = -r;
    }
    r
}

/// WAV and AIFF/AIFC with plain PCM or float samples.
// from: DecodePcmFile
pub fn decode_pcm_file(path: &Path, sink: &mut dyn PcmSink, cancel: &AtomicBool) -> Result<(), DecodeError> {
    const CHUNK_FRAMES: usize = 32768;
    let text = |s: &str| DecodeError::Text(s.to_string());
    let io = |e: std::io::Error| DecodeError::Text(e.to_string());
    let mut f = std::fs::File::open(path).map_err(io)?;
    let size = f.metadata().map_err(io)?.len() as i64;
    let mut h = [0u8; 12];
    if f.read_exact(&mut h).is_err() {
        return Err(text(UNKNOWN_FORMAT));
    }
    let is_aiff = &h[0..4] == b"FORM";
    if is_aiff {
        if &h[8..12] != b"AIFF" && &h[8..12] != b"AIFC" {
            return Err(text(UNKNOWN_FORMAT));
        }
    } else if !(&h[0..4] == b"RIFF" && &h[8..12] == b"WAVE") {
        return Err(DecodeError::NotPcm);
    }
    let le16 = |b: &[u8], p: usize| u16::from_le_bytes([b[p], b[p + 1]]) as u32;
    let le32 = |b: &[u8], p: usize| u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]);
    let be16 = |b: &[u8], p: usize| u16::from_be_bytes([b[p], b[p + 1]]) as u32;
    let be32 = |b: &[u8], p: usize| u32::from_be_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]);
    let (mut have_fmt, mut data_pos, mut data_len) = (false, -1i64, 0i64);
    let (mut channels, mut bits, mut rate) = (0u32, 0u32, 0u32);
    let mut kind = Kind::Int;
    let mut big_endian = is_aiff;
    let mut pos = 12i64;
    while pos + 8 <= size {
        let mut c = [0u8; 8];
        f.seek(SeekFrom::Start(pos as u64)).map_err(io)?;
        f.read_exact(&mut c).map_err(io)?;
        pos += 8;
        let chunk_len = if is_aiff { be32(&c, 4) } else { le32(&c, 4) } as i64;
        let id = &c[0..4];
        if id == b"fmt " || id == b"COMM" {
            let mut fmt = vec![0u8; chunk_len.clamp(0, 64) as usize];
            f.read_exact(&mut fmt).map_err(io)?;
            pos += chunk_len;
            if !is_aiff {
                if fmt.len() < 16 {
                    return Err(text(UNKNOWN_FORMAT));
                }
                let mut tag = le16(&fmt, 0);
                channels = le16(&fmt, 2);
                rate = le32(&fmt, 4);
                bits = le16(&fmt, 14);
                if tag == 0xFFFE && fmt.len() >= 26 {
                    tag = le16(&fmt, 24);
                }
                kind = match tag {
                    3 => Kind::Float,
                    1 if bits == 8 => Kind::UInt8,
                    1 => Kind::Int,
                    _ => return Err(DecodeError::NotPcm),
                };
            } else {
                if fmt.len() < 18 {
                    return Err(text(UNKNOWN_FORMAT));
                }
                channels = be16(&fmt, 0);
                bits = be16(&fmt, 6);
                rate = extended80(&fmt[8..18]).round() as u32;
                if fmt.len() >= 22 {
                    match &fmt[18..22] {
                        b"sowt" => big_endian = false,
                        b"fl32" | b"FL32" => {
                            kind = Kind::Float;
                            bits = 32;
                        }
                        b"fl64" | b"FL64" => {
                            kind = Kind::Float;
                            bits = 64;
                        }
                        b"NONE" => {}
                        _ => return Err(DecodeError::NotPcm),
                    }
                }
            }
            have_fmt = true;
        } else if id == b"data" || id == b"SSND" {
            data_pos = pos;
            data_len = chunk_len;
            if id == b"SSND" {
                let mut s = [0u8; 8];
                f.read_exact(&mut s).map_err(io)?;
                data_pos = pos + 8 + be32(&s, 0) as i64;
                data_len = chunk_len - 8 - be32(&s, 0) as i64;
            }
            if data_len < 0 || data_pos + data_len > size {
                data_len = size - data_pos;
            }
            if have_fmt {
                break;
            }
            pos = data_pos + data_len;
        } else {
            pos += chunk_len;
        }
        if chunk_len % 2 != 0 {
            pos += 1;
        }
    }
    if !have_fmt || channels == 0 || rate == 0 {
        return Err(text(UNKNOWN_FORMAT));
    }
    if data_pos < 0 || data_len <= 0 {
        return Err(text(NO_AUDIO));
    }
    if ![8, 16, 24, 32, 64].contains(&bits) || (kind == Kind::Float && ![32, 64].contains(&bits)) || (kind != Kind::Float && bits == 64) {
        return Err(DecodeError::NotPcm);
    }
    let bytes_per = (bits / 8) as usize;
    let ch = channels as usize;
    sink.format(rate, channels).map_err(DecodeError::Text)?;
    f.seek(SeekFrom::Start(data_pos as u64)).map_err(io)?;
    let mut left = data_len / (bytes_per * ch) as i64;
    let mut raw = vec![0u8; CHUNK_FRAMES * bytes_per * ch];
    let mut buf = vec![0f32; CHUNK_FRAMES * ch];
    while left > 0 {
        if cancel.load(Ordering::Relaxed) {
            return Err(text(CANCELLED));
        }
        let frames = (left as usize).min(CHUNK_FRAMES);
        let want = frames * bytes_per * ch;
        let mut got = 0;
        while got < want {
            match f.read(&mut raw[got..want]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) => return Err(io(e)),
            }
        }
        let n = got / (bytes_per * ch);
        if n == 0 {
            break;
        }
        for i in 0..n * ch {
            let p = i * bytes_per;
            let r = &raw[p..p + bytes_per];
            buf[i] = match bits {
                8 => {
                    if kind == Kind::UInt8 { ((r[0] as f64 - 128.0) / 128.0) as f32 } else { (r[0] as i8 as f64 / 128.0) as f32 }
                }
                16 => (if big_endian { i16::from_be_bytes([r[0], r[1]]) } else { i16::from_le_bytes([r[0], r[1]]) } as f64 / 32768.0) as f32,
                24 => {
                    let v = if big_endian { i32::from_be_bytes([r[0], r[1], r[2], 0]) } else { i32::from_le_bytes([0, r[0], r[1], r[2]]) };
                    (v as f64 / 2147483648.0) as f32
                }
                32 => {
                    let v = if big_endian { be32(r, 0) } else { le32(r, 0) };
                    if kind == Kind::Float { f32::from_bits(v) } else { (v as i32 as f64 / 2147483648.0) as f32 }
                }
                _ => {
                    let q = if big_endian { u64::from_be_bytes(r.try_into().unwrap()) } else { u64::from_le_bytes(r.try_into().unwrap()) };
                    f64::from_bits(q) as f32
                }
            };
        }
        sink.data(&buf[..n * ch]);
        left -= n as i64;
    }
    Ok(())
}

/// WAV/AIFF directly; anything else (or compressed WAV/AIFF) through Media Foundation.
// from: DecodeAudio
pub fn decode_audio(path: &Path, sink: &mut dyn PcmSink, cancel: &AtomicBool) -> Result<(), String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ["wav", "aif", "aiff", "aifc"].contains(&ext.as_str()) {
        match decode_pcm_file(path, sink, cancel) {
            Ok(()) => return Ok(()),
            Err(DecodeError::Text(t)) => return Err(t),
            Err(DecodeError::NotPcm) => {}
        }
    }
    #[cfg(target_os = "android")]
    return mediacodec::decode(path, sink, cancel);
    #[cfg(not(target_os = "android"))]
    decode_with_media_foundation(path, sink, cancel)
}

/// Android's own decoders (libmediandk).
#[cfg(target_os = "android")]
mod mediacodec;

/// True when Media Foundation could be loaded and started (once per process).
// from: MediaFoundationAvailable
#[cfg(windows)]
pub fn media_foundation_available() -> bool {
    use windows::Win32::Media::MediaFoundation::{MFStartup, MFSTARTUP_LITE, MF_VERSION};
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // MFStartup is process wide; it is never shut down (Windows cleans up at exit)
    *READY.get_or_init(|| unsafe { MFStartup(MF_VERSION, MFSTARTUP_LITE) }.is_ok())
}

#[cfg(not(windows))]
pub fn media_foundation_available() -> bool {
    false
}

#[cfg(not(windows))]
pub fn decode_with_media_foundation(_path: &Path, _sink: &mut dyn PcmSink, _cancel: &AtomicBool) -> Result<(), String> {
    Err(MF_MISSING.into())
}

/// The first audio stream as float PCM through the Media Foundation Source Reader.
// from: DecodeWithMediaFoundation
#[cfg(windows)]
pub fn decode_with_media_foundation(path: &Path, sink: &mut dyn PcmSink, cancel: &AtomicBool) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    const ALL_STREAMS: u32 = 0xFFFF_FFFE;
    const FIRST_AUDIO: u32 = 0xFFFF_FFFD;
    const F_ERROR: u32 = 0x1;
    const F_END: u32 = 0x2;
    const F_TYPE_CHANGED: u32 = 0x20;
    let hex = |e: windows::core::Error| format!("{:08X}", e.code().0 as u32);

    if !media_foundation_available() {
        return Err(MF_MISSING.into());
    }
    // COM per thread; S_FALSE (already initialised) also needs the matching uninitialise
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let result = (|| -> Result<(), String> {
        let reader = unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), None) }
            .map_err(|e| format!("{CANNOT_OPEN}|{}", hex(e)))?;
        unsafe {
            let _ = reader.SetStreamSelection(ALL_STREAMS, false);
            reader.SetStreamSelection(FIRST_AUDIO, true).map_err(|e| format!("{CANNOT_OPEN}|{}", hex(e)))?;
            let wanted = MFCreateMediaType().map_err(|e| format!("{DECODE_ERROR}|{}", hex(e)))?;
            let _ = wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio);
            let _ = wanted.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float);
            reader.SetCurrentMediaType(FIRST_AUDIO, None, &wanted).map_err(|e| format!("{CANNOT_OPEN}|{}", hex(e)))?;
        }
        let read_format = |sink: &mut dyn PcmSink| -> Result<u32, String> {
            let cur = unsafe { reader.GetCurrentMediaType(FIRST_AUDIO) }.map_err(|e| format!("{DECODE_ERROR}|{}", hex(e)))?;
            let (ch, rate) = unsafe { (cur.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS), cur.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)) };
            let (Ok(ch), Ok(rate)) = (ch, rate) else { return Err(format!("{DECODE_ERROR}|format")) };
            let bits = unsafe { cur.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE) }.unwrap_or(32);
            if bits != 32 {
                return Err(format!("{DECODE_ERROR}|bits {bits}"));
            }
            sink.format(rate, ch)?;
            Ok(ch)
        };
        let mut channels = read_format(sink)?;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(CANCELLED.into());
            }
            let mut flags = 0u32;
            let mut sample: Option<IMFSample> = None;
            let r = unsafe { reader.ReadSample(FIRST_AUDIO, 0, None, Some(&mut flags), None, Some(&mut sample)) };
            if let Err(e) = r {
                return Err(format!("{DECODE_ERROR}|{}", hex(e)));
            }
            if flags & F_ERROR != 0 {
                return Err(format!("{DECODE_ERROR}|00000000"));
            }
            if flags & F_TYPE_CHANGED != 0 {
                channels = read_format(sink)?;
            }
            if let Some(s) = sample {
                if let Ok(buffer) = unsafe { s.ConvertToContiguousBuffer() } {
                    let mut data: *mut u8 = std::ptr::null_mut();
                    let mut len = 0u32;
                    if unsafe { buffer.Lock(&mut data, None, Some(&mut len)) }.is_ok() {
                        let frames = len as usize / (4 * channels as usize);
                        if frames > 0 {
                            let slice = unsafe { std::slice::from_raw_parts(data as *const f32, frames * channels as usize) };
                            sink.data(slice);
                        }
                        let _ = unsafe { buffer.Unlock() };
                    }
                }
            }
            if flags & F_END != 0 {
                return Ok(());
            }
        }
    })();
    // the COM objects are released inside the closure, before COM itself goes
    if com_ok {
        unsafe { CoUninitialize() };
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loudness::{gated_loudness, LoudnessMeter};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;

    /// A sink that measures loudness, as rgtest's TSink.
    struct Meter(LoudnessMeter);
    impl PcmSink for Meter {
        fn format(&mut self, rate: u32, channels: u32) -> Result<(), String> {
            self.0.set_format(rate, channels)
        }
        fn data(&mut self, d: &[f32]) {
            self.0.add_frames(d)
        }
    }

    /// 1 kHz sine on every channel; bits 16/24 integer or 32 = float (WAV) / int (AIFF).
    // from: rgtest.lpr WriteTestFile
    fn write_test_file(path: &Path, rate: u32, channels: u32, bits: u32, float: bool, aiff: bool, segs: &[(f64, f64)]) {
        let frames: u64 = segs.iter().map(|s| (s.0 * rate as f64).round() as u64).sum();
        let data_len = frames * channels as u64 * (bits / 8) as u64;
        let mut w: Vec<u8> = Vec::new();
        let le = |w: &mut Vec<u8>, v: u64, n: usize| (0..n).for_each(|i| w.push((v >> (8 * i)) as u8));
        let be = |w: &mut Vec<u8>, v: u64, n: usize| (0..n).rev().for_each(|i| w.push((v >> (8 * i)) as u8));
        if !aiff {
            w.extend(b"RIFF");
            le(&mut w, 36 + data_len, 4);
            w.extend(b"WAVEfmt ");
            le(&mut w, 16, 4);
            le(&mut w, if float { 3 } else { 1 }, 2);
            le(&mut w, channels as u64, 2);
            le(&mut w, rate as u64, 4);
            le(&mut w, (rate * channels * (bits / 8)) as u64, 4);
            le(&mut w, (channels * (bits / 8)) as u64, 2);
            le(&mut w, bits as u64, 2);
            w.extend(b"data");
            le(&mut w, data_len, 4);
        } else {
            w.extend(b"FORM");
            be(&mut w, 4 + 26 + 16 + data_len, 4);
            w.extend(b"AIFFCOMM");
            be(&mut w, 18, 4);
            be(&mut w, channels as u64, 2);
            be(&mut w, frames, 4);
            be(&mut w, bits as u64, 2);
            // 80-bit extended sample rate
            let (mut n, mut k) = (rate, 0u64);
            while n >= 2 {
                n >>= 1;
                k += 1;
            }
            be(&mut w, 16383 + k, 2);
            let m = (rate as u64) << (63 - k);
            be(&mut w, m >> 32, 4);
            be(&mut w, m & 0xffff_ffff, 4);
            w.extend(b"SSND");
            be(&mut w, 8 + data_len, 4);
            be(&mut w, 0, 4);
            be(&mut w, 0, 4);
        }
        let mut ph = 0.0f64;
        for &(sec, db) in segs {
            let amp = if db < -900.0 { 0.0 } else { 10f64.powf(db / 20.0) };
            for _ in 0..(sec * rate as f64).round() as u64 {
                let x = amp * ph.sin();
                ph += 2.0 * std::f64::consts::PI * 1000.0 / rate as f64;
                if ph > 2.0 * std::f64::consts::PI {
                    ph -= 2.0 * std::f64::consts::PI;
                }
                for _ in 0..channels {
                    if float {
                        w.extend((x as f32).to_le_bytes());
                    } else {
                        let max = 1i64 << (bits - 1);
                        let v = ((x * max as f64).round() as i64).min(max - 1);
                        if aiff { be(&mut w, v as u64, (bits / 8) as usize) } else { le(&mut w, v as u64, (bits / 8) as usize) }
                    }
                }
            }
        }
        std::fs::write(path, w).unwrap();
    }

    fn dir() -> PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-decode-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn loudness(path: &Path, mf: bool) -> Result<f64, String> {
        let mut m = Meter(LoudnessMeter::new());
        let no = AtomicBool::new(false);
        if mf {
            decode_with_media_foundation(path, &mut m, &no)?;
        } else {
            decode_pcm_file(path, &mut m, &no).map_err(|e| format!("{e:?}"))?;
        }
        Ok(gated_loudness(&m.0.blocks()))
    }

    // from: rgtest.lpr Known
    #[test]
    fn known_signals_native_and_mf() {
        let d = dir();
        type Case = (&'static str, u32, u32, u32, bool, bool, &'static [(f64, f64)], f64);
        let cases: [Case; 8] = [
            ("t1_48k_16.wav", 48000, 2, 16, false, false, &[(20.0, -23.0)], -23.0),
            ("t2_48k_16.wav", 48000, 2, 16, false, false, &[(20.0, -33.0)], -33.0),
            ("t3_gate.wav", 48000, 2, 16, false, false, &[(10.0, -36.0), (60.0, -23.0), (10.0, -36.0)], -23.0),
            ("t4_gate.wav", 48000, 2, 16, false, false, &[(10.0, -72.0), (10.0, -36.0), (60.0, -23.0), (10.0, -36.0), (10.0, -72.0)], -23.0),
            ("t1_44k_24.wav", 44100, 2, 24, false, false, &[(20.0, -23.0)], -23.0),
            ("t1_96k_float.wav", 96000, 2, 32, true, false, &[(20.0, -23.0)], -23.0),
            ("t1_44k_16.aif", 44100, 2, 16, false, true, &[(20.0, -23.0)], -23.0),
            ("t1_mono.wav", 44100, 1, 16, false, false, &[(20.0, -23.0)], -23.0),
        ];
        for (name, rate, ch, bits, float, aiff, segs, want) in cases {
            let f = d.join(name);
            write_test_file(&f, rate, ch, bits, float, aiff, segs);
            let l = loudness(&f, false).unwrap();
            assert!((l - want).abs() <= 0.1, "{name}: {l}");
            if !aiff && media_foundation_available() {
                let lm = loudness(&f, true).unwrap();
                assert!((lm - l).abs() <= 0.01, "{name} via MF: {lm} vs {l}");
            }
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn cancel_stops_decoding() {
        let f = dir().join("cancel.wav");
        write_test_file(&f, 44100, 2, 16, false, false, &[(2.0, -23.0)]);
        let mut m = Meter(LoudnessMeter::new());
        assert_eq!(decode_audio(&f, &mut m, &AtomicBool::new(true)).unwrap_err(), "afbrudt");
    }

    #[test]
    fn unknown_file_is_an_error() {
        let f = dir().join("noise.wav");
        std::fs::write(&f, (0..100u32).map(|i| (i * 37 % 251) as u8).collect::<Vec<_>>()).unwrap();
        let mut m = Meter(LoudnessMeter::new());
        assert!(decode_audio(&f, &mut m, &AtomicBool::new(false)).is_err());
    }
}
