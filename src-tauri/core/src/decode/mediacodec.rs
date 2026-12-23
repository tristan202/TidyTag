//! Decoding through Android's MediaExtractor and MediaCodec (the NDK's C interface).

use super::{PcmSink, CANCELLED, CANNOT_OPEN, DECODE_ERROR, NO_AUDIO};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

#[repr(C)]
struct BufferInfo {
    offset: i32,
    size: i32,
    presentation_time_us: i64,
    flags: u32,
}

const END_OF_STREAM: u32 = 4;
const FORMAT_CHANGED: isize = -2;
const PCM_FLOAT: i32 = 4;
const PCM_16: i32 = 2;
const WAIT_US: i64 = 10_000;
/// tries of WAIT_US without any progress before a decoder counts as stuck (10 s)
const MAX_IDLE: u32 = 1000;

#[link(name = "mediandk")]
extern "C" {
    fn AMediaExtractor_new() -> *mut c_void;
    fn AMediaExtractor_delete(e: *mut c_void) -> c_int;
    fn AMediaExtractor_setDataSourceFd(e: *mut c_void, fd: c_int, offset: i64, length: i64) -> c_int;
    fn AMediaExtractor_getTrackCount(e: *mut c_void) -> usize;
    fn AMediaExtractor_getTrackFormat(e: *mut c_void, i: usize) -> *mut c_void;
    fn AMediaExtractor_selectTrack(e: *mut c_void, i: usize) -> c_int;
    fn AMediaExtractor_readSampleData(e: *mut c_void, buf: *mut u8, cap: usize) -> isize;
    fn AMediaExtractor_getSampleTime(e: *mut c_void) -> i64;
    fn AMediaExtractor_advance(e: *mut c_void) -> bool;
    fn AMediaCodec_createDecoderByType(mime: *const c_char) -> *mut c_void;
    fn AMediaCodec_delete(c: *mut c_void) -> c_int;
    fn AMediaCodec_configure(c: *mut c_void, f: *const c_void, surface: *mut c_void, crypto: *mut c_void, flags: u32) -> c_int;
    fn AMediaCodec_start(c: *mut c_void) -> c_int;
    fn AMediaCodec_stop(c: *mut c_void) -> c_int;
    fn AMediaCodec_dequeueInputBuffer(c: *mut c_void, timeout_us: i64) -> isize;
    fn AMediaCodec_getInputBuffer(c: *mut c_void, i: usize, size: *mut usize) -> *mut u8;
    fn AMediaCodec_queueInputBuffer(c: *mut c_void, i: usize, offset: i64, size: usize, time: u64, flags: u32) -> c_int;
    fn AMediaCodec_dequeueOutputBuffer(c: *mut c_void, info: *mut BufferInfo, timeout_us: i64) -> isize;
    fn AMediaCodec_getOutputBuffer(c: *mut c_void, i: usize, size: *mut usize) -> *mut u8;
    fn AMediaCodec_getOutputFormat(c: *mut c_void) -> *mut c_void;
    fn AMediaCodec_releaseOutputBuffer(c: *mut c_void, i: usize, render: bool) -> c_int;
    fn AMediaFormat_delete(f: *mut c_void) -> c_int;
    fn AMediaFormat_getString(f: *mut c_void, name: *const c_char, out: *mut *const c_char) -> bool;
    fn AMediaFormat_getInt32(f: *mut c_void, name: *const c_char, out: *mut i32) -> bool;
    fn AMediaFormat_setInt32(f: *mut c_void, name: *const c_char, value: i32);
}

/// Frees a handle however the decoding ends.
struct Handle(*mut c_void, unsafe extern "C" fn(*mut c_void) -> c_int);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { (self.1)(self.0) };
    }
}

fn int(f: &Handle, key: &CStr) -> Option<i32> {
    let mut v = 0;
    unsafe { AMediaFormat_getInt32(f.0, key.as_ptr(), &mut v) }.then_some(v)
}

pub fn decode(path: &Path, sink: &mut dyn PcmSink, cancel: &AtomicBool) -> Result<(), String> {
    let open_err = |code: c_int| format!("{CANNOT_OPEN}|{code}");
    let decode_err = |code: isize| format!("{DECODE_ERROR}|{code}");
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let len = file.metadata().map_err(|e| e.to_string())?.len() as i64;
    unsafe {
        let ex = Handle(AMediaExtractor_new(), AMediaExtractor_delete);
        let r = AMediaExtractor_setDataSourceFd(ex.0, file.as_raw_fd(), 0, len);
        if r != 0 {
            return Err(open_err(r));
        }
        // the first audio track (a video stream may hold the cover)
        let track = (0..AMediaExtractor_getTrackCount(ex.0)).find_map(|i| {
            let f = Handle(AMediaExtractor_getTrackFormat(ex.0, i), AMediaFormat_delete);
            let mut s = std::ptr::null();
            let mime = AMediaFormat_getString(f.0, c"mime".as_ptr(), &mut s).then(|| CStr::from_ptr(s).to_owned())?;
            mime.to_bytes().starts_with(b"audio/").then_some((i, f, mime))
        });
        let Some((i, format, mime)) = track else { return Err(NO_AUDIO.into()) };
        AMediaExtractor_selectTrack(ex.0, i);
        let codec = AMediaCodec_createDecoderByType(mime.as_ptr());
        if codec.is_null() {
            return Err(open_err(0));
        }
        let codec = Handle(codec, AMediaCodec_delete);
        // a wish; many give 16 bit. Raw tracks (FLAC, which the extractor decodes itself) already say what they hold
        if mime.to_bytes() != b"audio/raw" {
            AMediaFormat_setInt32(format.0, c"pcm-encoding".as_ptr(), PCM_FLOAT);
        }
        let r = AMediaCodec_configure(codec.0, format.0, null_mut(), null_mut(), 0);
        if r != 0 {
            return Err(open_err(r));
        }
        let r = AMediaCodec_start(codec.0);
        if r != 0 {
            return Err(open_err(r));
        }
        let r = run(&ex, &codec, sink, cancel, decode_err);
        AMediaCodec_stop(codec.0);
        r
    }
}

unsafe fn run(ex: &Handle, codec: &Handle, sink: &mut dyn PcmSink, cancel: &AtomicBool, err: impl Fn(isize) -> String) -> Result<(), String> {
    let (mut fed, mut idle) = (false, 0);
    let mut out_format: Option<(usize, i32)> = None; // channels, encoding
    let mut pcm: Vec<f32> = Vec::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED.into());
        }
        idle += 1;
        if idle > MAX_IDLE {
            return Err(err(-1));
        }
        if !fed {
            let i = AMediaCodec_dequeueInputBuffer(codec.0, 0);
            if i >= 0 {
                let mut cap = 0;
                let buf = AMediaCodec_getInputBuffer(codec.0, i as usize, &mut cap);
                if buf.is_null() {
                    return Err(err(-2));
                }
                let n = AMediaExtractor_readSampleData(ex.0, buf, cap);
                fed = n < 0;
                let time = AMediaExtractor_getSampleTime(ex.0).max(0) as u64;
                let r = AMediaCodec_queueInputBuffer(codec.0, i as usize, 0, n.max(0) as usize, time, if fed { END_OF_STREAM } else { 0 });
                if r != 0 {
                    return Err(err(r as isize));
                }
                AMediaExtractor_advance(ex.0);
                idle = 0;
            }
        }
        let mut info = BufferInfo { offset: 0, size: 0, presentation_time_us: 0, flags: 0 };
        let i = AMediaCodec_dequeueOutputBuffer(codec.0, &mut info, WAIT_US);
        if i == FORMAT_CHANGED || (i >= 0 && out_format.is_none()) {
            let f = Handle(AMediaCodec_getOutputFormat(codec.0), AMediaFormat_delete);
            let (Some(rate), Some(ch)) = (int(&f, c"sample-rate"), int(&f, c"channel-count")) else { return Err(err(-3)) };
            let enc = int(&f, c"pcm-encoding").unwrap_or(PCM_16);
            if rate <= 0 || ch <= 0 || (enc != PCM_16 && enc != PCM_FLOAT) {
                return Err(err(-4));
            }
            sink.format(rate as u32, ch as u32)?;
            out_format = Some((ch as usize, enc));
        }
        if i < 0 {
            if i < -3 {
                return Err(err(i));
            }
            continue;
        }
        idle = 0;
        let (ch, enc) = out_format.unwrap_or((2, PCM_16));
        let mut cap = 0;
        let buf = AMediaCodec_getOutputBuffer(codec.0, i as usize, &mut cap);
        if !buf.is_null() && info.size > 0 {
            // getOutputBuffer's pointer is the start of the buffer; the data is at info.offset
            let b = std::slice::from_raw_parts(buf.add(info.offset as usize), info.size as usize);
            pcm.clear();
            if enc == PCM_FLOAT {
                pcm.extend(b.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])));
            } else {
                pcm.extend(b.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0));
            }
            sink.data(&pcm[..pcm.len() / ch * ch]);
        }
        AMediaCodec_releaseOutputBuffer(codec.0, i as usize, false);
        if info.flags & END_OF_STREAM != 0 {
            return Ok(());
        }
    }
}
