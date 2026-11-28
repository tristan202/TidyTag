//! Tempo (BPM) and key from the decoded audio.
// from: musicanalysis.pas
//
// Every step is ported in 1.2's order and precision (f32 where 1.2 has Single, Pascal's
// banker's Round), so the results match 1.2's.

use crate::decode::{decode_audio, PcmSink};
use crate::text::pascal_round;
use std::f64::consts::PI;
use std::path::Path;
use std::sync::atomic::AtomicBool;

const NO_SOUND: &str = "ingen lyd";
const TOO_SHORT: &str = "for kort til tempo";

const TARGET_RATE: f64 = 11025.0;
/// FFT size for the onset envelope
const ONSET_SIZE: usize = 1024;
const ONSET_HOP: i64 = 128;
/// FFT size for pitch (1.35 Hz per bin at 11025 Hz)
const CHROMA_SIZE: usize = 8192;
const CHROMA_HOP: i64 = 2048;
/// pitch classes in 10-cent steps
const CENT_STEPS: usize = 120;
/// a little below C2
const MIN_PITCH_HZ: f64 = 63.0;
/// about C7
const MAX_PITCH_HZ: f64 = 2100.0;

pub const DEFAULT_MIN_BPM: f64 = 85.0;

/// Key profiles from C, measured with this analysis on 1125 dance/pop tracks whose key tags
/// came from DJ software (1.2's values, after the square root compression below).
const MAJOR_PROFILE: [f64; 12] = [0.1097, 0.0725, 0.0869, 0.0718, 0.0934, 0.0799, 0.0717, 0.1043, 0.0711, 0.0810, 0.0764, 0.0814];
const MINOR_PROFILE: [f64; 12] = [0.1099, 0.0739, 0.0861, 0.0872, 0.0769, 0.0804, 0.0710, 0.1054, 0.0749, 0.0720, 0.0870, 0.0753];
const BASS_MAJOR_PROFILE: [f64; 12] = [0.1000, 0.0795, 0.0816, 0.0785, 0.0854, 0.0805, 0.0787, 0.0934, 0.0779, 0.0808, 0.0798, 0.0838];
const BASS_MINOR_PROFILE: [f64; 12] = [0.1008, 0.0808, 0.0813, 0.0832, 0.0801, 0.0805, 0.0786, 0.0923, 0.0803, 0.0777, 0.0824, 0.0820];
const BASS_WEIGHT: f64 = 0.25;

// from: TAnalysisOptions
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisOptions {
    pub do_bpm: bool,
    pub do_key: bool,
    /// tempo range min_bpm .. 2 * min_bpm
    pub min_bpm: f64,
}

// from: TAnalysisResult
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisResult {
    pub path: String,
    /// 0 = no tempo found
    pub bpm: f64,
    /// the tempo holds through the track
    pub bpm_steady: bool,
    /// 0..11 major, 12..23 minor (pitch class + 12); -1 = unknown
    pub key: i32,
    /// distance to the second best key, 0..1
    pub key_clarity: f64,
    /// '' = analysed
    pub error: String,
    /// pitch class energy from C (all / below 260 Hz)
    pub chroma: [f64; 12],
    pub bass_chroma: [f64; 12],
}

#[derive(Clone, Copy, Default)]
struct Complex {
    re: f64,
    im: f64,
}

/// In-place radix-2 FFT; the length must be a power of two.
// from: FFT
fn fft(a: &mut [Complex]) {
    let n = a.len();
    let mut j = 0usize;
    for i in 0..n.saturating_sub(1) {
        if i < j {
            a.swap(i, j);
        }
        let mut k = n >> 1;
        while k <= j {
            j -= k;
            k >>= 1;
        }
        j += k;
    }
    let mut m = 2;
    while m <= n {
        let half = m >> 1;
        let ang = -2.0 * PI / m as f64;
        let (cs, sn) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut wre, mut wim) = (1.0f64, 0.0f64);
            for k in 0..half {
                let (p, q) = (i + k, i + k + half);
                let ur = a[q].re * wre - a[q].im * wim;
                let ui = a[q].re * wim + a[q].im * wre;
                a[q].re = a[p].re - ur;
                a[q].im = a[p].im - ui;
                a[p].re += ur;
                a[p].im += ui;
                let tre = wre * cs - wim * sn;
                wim = wre * sn + wim * cs;
                wre = tre;
            }
            i += m;
        }
        m <<= 1;
    }
}

// from: HannWindow
fn hann_window(n: usize) -> Vec<f32> {
    (0..n).map(|i| (0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos()) as f32).collect()
}

// ---------- tempo ----------

/// Linear interpolation into a at a fractional index; 0 outside.
// from: At
fn at(a: &[f64], x: f64) -> f64 {
    let i = x.floor() as i64;
    if i < 0 || i + 1 > a.len() as i64 - 1 {
        return 0.0;
    }
    let i = i as usize;
    let f = x - i as f64;
    a[i] * (1.0 - f) + a[i + 1] * f
}

/// Autocorrelation of x (lags 0..max_lag) through the FFT.
// from: AutoCorr
fn auto_corr(x: &[f64], max_lag: usize) -> Vec<f64> {
    let mut n = 1;
    while n < 2 * x.len() {
        n <<= 1;
    }
    let mut c: Vec<Complex> = (0..n).map(|i| Complex { re: if i < x.len() { x[i] } else { 0.0 }, im: 0.0 }).collect();
    fft(&mut c);
    for v in c.iter_mut() {
        v.re = v.re * v.re + v.im * v.im;
        v.im = 0.0;
    }
    fft(&mut c); // the power spectrum is real and even, so a forward FFT gives the same as the inverse
    let len = max_lag.min(x.len().saturating_sub(1)) + 1;
    (0..len).map(|i| c[i].re / n as f64 / (x.len() - i) as f64).collect() // unbiased
}

/// Best tempo of the envelope part by the strength of the beat period and its multiples.
// from: CoarseBpm
fn coarse_bpm(o: &[f64], frame_rate: f64, min_bpm: f64) -> f64 {
    let ac = auto_corr(o, (4.0 * 60.0 * frame_rate / min_bpm).ceil() as usize + 2);
    let mut best = -f64::MAX;
    let mut result = 0.0;
    let mut b = min_bpm;
    while b < 2.0 * min_bpm {
        let l = 60.0 * frame_rate / b;
        let mut s = 0.0;
        for k in 1..=4 {
            s += at(&ac, k as f64 * l) / (k as f64).sqrt();
        }
        if s > best {
            best = s;
            result = b;
        }
        b += 0.1;
    }
    result
}

/// How sharply the envelope lines up when folded over the period of bpm.
// from: FoldSharpness
fn fold_sharpness(o: &[f64], frame_rate: f64, bpm: f64) -> f64 {
    const BINS: usize = 48;
    let p = 60.0 * frame_rate / bpm;
    let mut h = [0.0f64; BINS];
    let mut total = 0.0;
    for (i, &v) in o.iter().enumerate() {
        let x = i as f64 / p;
        let bin = ((x - x.trunc()) * BINS as f64).trunc() as usize % BINS;
        h[bin] += v;
        total += v;
    }
    if total <= 0.0 {
        return 0.0;
    }
    let mut r = 0.0;
    for i in 0..BINS {
        let s = h[(i + BINS - 1) % BINS] + h[i] + h[(i + 1) % BINS];
        if s > r {
            r = s;
        }
    }
    r / total
}

/// Envelope with the slow level taken out and negative values cut.
// from: PrepareEnvelope
fn prepare_envelope(env: &[f32], frame_rate: f64) -> Vec<f64> {
    let mut prefix = vec![0.0f64; env.len() + 1];
    for i in 0..env.len() {
        prefix[i + 1] = prefix[i] + env[i] as f64;
    }
    let w = (pascal_round(frame_rate * 0.5) as usize).max(1);
    (0..env.len())
        .map(|i| {
            let hi = env.len().min(i + w + 1);
            let lo = i.saturating_sub(w);
            let sum = prefix[hi] - prefix[lo];
            (env[i] as f64 - sum / (hi - lo) as f64).max(0.0)
        })
        .collect()
}

/// The tempo and whether it is steady; (0, false) under 8 seconds.
// from: EstimateBpm
pub fn estimate_bpm(env: &[f32], frame_rate: f64, min_bpm: f64) -> (f64, bool) {
    if (env.len() as f64) < frame_rate * 8.0 {
        return (0.0, false); // under 8 seconds
    }
    let o = prepare_envelope(env, frame_rate);
    let mut b0 = coarse_bpm(&o, frame_rate, min_bpm);
    if b0 == 0.0 {
        return (0.0, false);
    }
    // refine: the exact period makes the beats of the whole track fall on the same phase;
    // first in 0.02 steps around the estimate, then in 0.005 steps
    let mut best = -1.0;
    let mut result = b0;
    let mut b = b0 - 2.0;
    while b <= b0 + 2.0 {
        let s = fold_sharpness(&o, frame_rate, b);
        if s > best {
            best = s;
            result = b;
        }
        b += 0.02;
    }
    b0 = result;
    b = b0 - 0.02;
    while b <= b0 + 0.02 {
        let s = fold_sharpness(&o, frame_rate, b);
        if s > best {
            best = s;
            result = b;
        }
        b += 0.005;
    }
    // steady: the parts with drums (enough onset energy) agree with the whole
    let seg_len = pascal_round(20.0 * frame_rate) as usize;
    let nseg = if seg_len == 0 { 0 } else { o.len() / seg_len };
    if nseg < 3 {
        return (result, true);
    }
    let mut seg_bpm = vec![0.0; nseg];
    let mut seg_energy = vec![0.0; nseg];
    for i in 0..nseg {
        let part = &o[i * seg_len..(i + 1) * seg_len];
        seg_energy[i] = part.iter().fold(0.0, |e, &s| e + s);
        seg_bpm[i] = coarse_bpm(part, frame_rate, min_bpm);
    }
    let mut sorted = seg_energy.clone();
    for i in 1..sorted.len() {
        // insertion sort, few items
        let s = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1] > s {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = s;
    }
    let median = sorted[nseg / 2];
    let (mut agree, mut counted) = (0usize, 0usize);
    for i in 0..nseg {
        if seg_energy[i] >= 0.5 * median {
            counted += 1;
            if (seg_bpm[i] - result).abs() <= 0.02 * result {
                agree += 1;
            }
        }
    }
    (result, counted > 0 && agree as f64 >= 0.75 * counted as f64)
}

// ---------- key ----------

// from: Correlation
fn correlation(a: &[f64; 12], b: &[f64; 12], shift: usize) -> f64 {
    let (mut ma, mut mb) = (0.0, 0.0);
    for i in 0..12 {
        ma += a[i];
        mb += b[i];
    }
    ma /= 12.0;
    mb /= 12.0;
    let (mut sa, mut sb, mut sab) = (0.0, 0.0, 0.0);
    for i in 0..12 {
        let da = a[(i + shift) % 12] - ma;
        let db = b[i] - mb;
        sab += da * db;
        sa += da * da;
        sb += db * db;
    }
    if sa == 0.0 || sb == 0.0 {
        return 0.0;
    }
    sab / (sa * sb).sqrt()
}

/// Sum 1, square root (so a few loud notes do not decide), sum 1 again.
// from: Compressed
fn compressed(v: &[f64; 12]) -> [f64; 12] {
    let s: f64 = v.iter().fold(0.0, |s, x| s + x);
    let mut r = [0.0; 12];
    for i in 0..12 {
        r[i] = if s > 0.0 { (v[i] / s).sqrt() } else { 1.0 };
    }
    let s: f64 = r.iter().fold(0.0, |s, x| s + x);
    for x in r.iter_mut() {
        *x /= s;
    }
    r
}

/// The key (0..11 major, 12..23 minor, -1 unknown) and its clarity.
// from: EstimateKey
pub fn estimate_key(chroma: &[f64; 12], bass_chroma: &[f64; 12]) -> (i32, f64) {
    let c = compressed(chroma);
    let b = compressed(bass_chroma);
    let (mut result, mut best, mut second) = (-1i32, -2.0f64, -2.0f64);
    for k in 0..24usize {
        let r = if k < 12 {
            correlation(&c, &MAJOR_PROFILE, k) + BASS_WEIGHT * correlation(&b, &BASS_MAJOR_PROFILE, k)
        } else {
            correlation(&c, &MINOR_PROFILE, k - 12) + BASS_WEIGHT * correlation(&b, &BASS_MINOR_PROFILE, k - 12)
        };
        if r > best {
            second = best;
            best = r;
            result = k as i32;
        } else if r > second {
            second = r;
        }
    }
    if best <= 0.0 {
        return (-1, 0.0);
    }
    (result, (best - second).max(0.0))
}

// ---------- collecting ----------

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

// from: LowPass
fn low_pass(cutoff: f64, rate: f64, q: f64) -> Biquad {
    let w = 2.0 * PI * cutoff / rate;
    let cos_w = w.cos();
    let alpha = w.sin() / (2.0 * q);
    let a0 = 1.0 + alpha;
    let b0 = (1.0 - cos_w) / 2.0 / a0;
    Biquad { b0, b1: (1.0 - cos_w) / a0, b2: b0, a1: -2.0 * cos_w / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
}

// from: Run
fn run(f: &mut Biquad, x: f64) -> f64 {
    let r = f.b0 * x + f.z1;
    f.z1 = f.b1 * x - f.a1 * r + f.z2;
    f.z2 = f.b2 * x - f.a2 * r;
    r
}

// from: TAnalyzer
struct Analyzer {
    opt: AnalysisOptions,
    channels: usize,
    decim: i64,
    phase: i64,
    /// after decimation
    rate: f64,
    low: [Biquad; 2],
    /// decimated mono samples not yet consumed
    buf: Vec<f32>,
    /// sample number of buf[0]
    buf_start: i64,
    next_onset: i64,
    next_chroma: i64,
    onset_win: Vec<f32>,
    chroma_win: Vec<f32>,
    prev_log: Vec<f32>,
    total: i64,
    env: Vec<f32>,
    pitch: [f64; CENT_STEPS],
    bass_pitch: [f64; CENT_STEPS],
}

impl Analyzer {
    fn new(opt: AnalysisOptions) -> Self {
        Analyzer {
            opt,
            channels: 0,
            decim: 1,
            phase: 0,
            rate: 0.0,
            low: [Biquad::default(); 2],
            buf: Vec::new(),
            buf_start: 0,
            next_onset: 0,
            next_chroma: 0,
            onset_win: hann_window(ONSET_SIZE),
            chroma_win: hann_window(CHROMA_SIZE),
            prev_log: vec![0.0; ONSET_SIZE / 2],
            total: 0,
            env: Vec::new(),
            pitch: [0.0; CENT_STEPS],
            bass_pitch: [0.0; CENT_STEPS],
        }
    }

    fn frame_rate(&self) -> f64 {
        self.rate / ONSET_HOP as f64
    }

    // from: TAnalyzer.Chroma — tuning: circular mean of the distance to the nearest semitone
    fn chroma(&self) -> ([f64; 12], f64) {
        let (mut sre, mut sim) = (0.0, 0.0);
        for i in 0..CENT_STEPS {
            let ang = 2.0 * PI * (i % 10) as f64 / 10.0;
            sre += self.pitch[i] * ang.cos();
            sim += self.pitch[i] * ang.sin();
        }
        let tuning = sim.atan2(sre) / (2.0 * PI) * 10.0; // in steps of 10 cents, -5..5
        let mut r = [0.0; 12];
        for i in 0..CENT_STEPS {
            let pos = (i as f64 - tuning) / 10.0; // semitones from C after taking out the tuning
            let pc = ((pascal_round(pos) + 12) % 12) as usize;
            r[pc] += self.pitch[i];
        }
        (r, tuning)
    }

    // from: TAnalyzer.BassChroma
    fn bass_chroma(&self, tuning: f64) -> [f64; 12] {
        let mut r = [0.0; 12];
        for i in 0..CENT_STEPS {
            let pc = ((pascal_round((i as f64 - tuning) / 10.0) + 12) % 12) as usize;
            r[pc] += self.bass_pitch[i];
        }
        r
    }
}

impl PcmSink for Analyzer {
    // from: TAnalyzer.Format
    fn format(&mut self, rate: u32, channels: u32) -> Result<(), String> {
        self.channels = (channels as usize).max(1);
        self.decim = pascal_round(rate as f64 / TARGET_RATE).max(1);
        self.rate = rate as f64 / self.decim as f64;
        // 4th order Butterworth well below the new Nyquist frequency
        let cut = (0.4 * self.rate).min(0.45 * rate as f64);
        self.low = [low_pass(cut, rate as f64, 0.5412), low_pass(cut, rate as f64, 1.3066)];
        self.phase = 0;
        Ok(())
    }

    // from: TAnalyzer.Data
    fn data(&mut self, samples: &[f32]) {
        let ch = self.channels;
        if ch == 0 {
            return;
        }
        for frame in samples.chunks_exact(ch) {
            let x = frame.iter().fold(0.0f64, |s, &v| s + v as f64);
            let x = {
                let y = run(&mut self.low[0], x / ch as f64);
                run(&mut self.low[1], y)
            };
            self.phase += 1;
            if self.phase < self.decim {
                continue;
            }
            self.phase = 0;
            self.buf.push(x as f32);
            self.total += 1;
        }
        let buf_end = self.buf_start + self.buf.len() as i64;
        let mut c = vec![Complex::default(); 0];

        // onset envelope: positive change of the log spectrum
        if self.opt.do_bpm {
            while self.next_onset + ONSET_SIZE as i64 <= buf_end {
                c.clear();
                let pos = (self.next_onset - self.buf_start) as usize;
                c.extend((0..ONSET_SIZE).map(|k| Complex { re: (self.buf[pos + k] * self.onset_win[k]) as f64, im: 0.0 }));
                fft(&mut c);
                let mut flux = 0.0f64;
                for bin in 1..ONSET_SIZE / 2 {
                    let l = (1.0 + 100.0 * (c[bin].re * c[bin].re + c[bin].im * c[bin].im).sqrt()).ln();
                    let prev = self.prev_log[bin] as f64;
                    if l > prev {
                        flux += l - prev;
                    }
                    self.prev_log[bin] = l as f32;
                }
                self.env.push(flux as f32);
                self.next_onset += ONSET_HOP;
            }
        }

        // pitch: spectral peaks as pitch classes, each frame weighted equally
        if self.opt.do_key {
            while self.next_chroma + CHROMA_SIZE as i64 <= buf_end {
                c.clear();
                let pos = (self.next_chroma - self.buf_start) as usize;
                c.extend((0..CHROMA_SIZE).map(|k| Complex { re: (self.buf[pos + k] * self.chroma_win[k]) as f64, im: 0.0 }));
                fft(&mut c);
                let lo = ((MIN_PITCH_HZ * CHROMA_SIZE as f64 / self.rate).floor() as i64).max(2) as usize;
                let hi = ((CHROMA_SIZE / 2 - 2) as i64).min((MAX_PITCH_HZ * CHROMA_SIZE as f64 / self.rate).ceil() as i64) as usize;
                let mut mag = vec![0.0f64; hi + 2];
                for bin in lo - 1..=hi + 1 {
                    mag[bin] = (c[bin].re * c[bin].re + c[bin].im * c[bin].im).sqrt();
                }
                let mut m = 0.0;
                for &v in &mag[lo..=hi] {
                    m += v;
                }
                if m > 1e-6 {
                    for bin in lo..=hi {
                        if mag[bin] > mag[bin - 1] && mag[bin] >= mag[bin + 1] && mag[bin] > 2.0 * m / (hi - lo + 1) as f64 {
                            // parabolic interpolation of the peak position
                            let (a, b, g) = (mag[bin - 1], mag[bin], mag[bin + 1]);
                            let mut p = 0.0;
                            if a - 2.0 * b + g != 0.0 {
                                p = 0.5 * (a - g) / (a - 2.0 * b + g);
                            }
                            let freq = (bin as f64 + p) * self.rate / CHROMA_SIZE as f64;
                            if freq <= 0.0 {
                                continue;
                            }
                            let note = 12.0 * (freq / 440.0).log2() + 69.0 + 1200.0; // positive; C = multiple of 12
                            let x = note / 12.0;
                            let k = (pascal_round((x - x.trunc()) * CENT_STEPS as f64) as usize) % CENT_STEPS;
                            self.pitch[k] += (b / m).sqrt();
                            if freq < 260.0 {
                                self.bass_pitch[k] += (b / m).sqrt();
                            }
                        }
                    }
                }
                self.next_chroma += CHROMA_HOP;
            }
        }

        // drop what both analyses are done with
        let mut pos = self.buf.len() as i64;
        if self.opt.do_bpm {
            pos = pos.min(self.next_onset - self.buf_start);
        }
        if self.opt.do_key {
            pos = pos.min(self.next_chroma - self.buf_start);
        }
        if pos > 32768 {
            self.buf.drain(..pos as usize);
            self.buf_start += pos;
        }
    }
}

// from: AnalyzeFile
pub fn analyze_file(path: &Path, opt: &AnalysisOptions, cancel: &AtomicBool) -> AnalysisResult {
    let mut r = AnalysisResult { path: path.to_string_lossy().into_owned(), key: -1, ..Default::default() };
    let mut a = Analyzer::new(*opt);
    if let Err(e) = decode_audio(path, &mut a, cancel) {
        r.error = e;
        return r;
    }
    if a.total == 0 {
        r.error = NO_SOUND.into();
        return r;
    }
    if opt.do_bpm {
        (r.bpm, r.bpm_steady) = estimate_bpm(&a.env, a.frame_rate(), opt.min_bpm);
        if r.bpm == 0.0 {
            r.error = TOO_SHORT.into();
        }
    }
    if opt.do_key {
        let (ch, tuning) = a.chroma();
        let bass = a.bass_chroma(tuning);
        (r.key, r.key_clarity) = estimate_key(&ch, &bass);
        r.chroma = ch;
        r.bass_chroma = bass;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;

    /// 16-bit mono WAV.
    // from: bpmtest.lpr SaveWav
    fn save_wav(path: &Path, x: &[f32], rate: u32) {
        let mut w = Vec::new();
        w.extend(b"RIFF");
        w.extend((36 + x.len() as u32 * 2).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(rate.to_le_bytes());
        w.extend((rate * 2).to_le_bytes());
        w.extend(2u16.to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"data");
        w.extend((x.len() as u32 * 2).to_le_bytes());
        for &v in x {
            w.extend((crate::text::pascal_round(v.clamp(-1.0, 1.0) as f64 * 32000.0) as i16).to_le_bytes());
        }
        std::fs::write(path, w).unwrap();
    }

    fn note_hz(midi: f64) -> f64 {
        440.0 * 2f64.powf((midi - 69.0) / 12.0)
    }

    /// A dance-like loop: kick on every beat, hi-hat between, a chord per bar; detune in cents.
    // from: bpmtest.lpr MakeTrack (the hi-hat noise is our own LCG: its exact values do not matter)
    fn make_track(path: &Path, bpm: f64, seconds: f64, chords: &[&str], detune: f64) {
        const RATE: u32 = 44100;
        let mut seed: u32 = 1;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f64 / 4294967296.0
        };
        let n = crate::text::pascal_round(seconds * RATE as f64) as usize;
        let beat_len = 60.0 / bpm;
        let mut x = vec![0f32; n];
        let pi = std::f64::consts::PI;
        for (i, out) in x.iter_mut().enumerate() {
            let t = i as f64 / RATE as f64;
            let beat = (t / beat_len).floor() as usize;
            let in_beat = t - beat as f64 * beat_len;
            let mut v = 0.0;
            if in_beat < 0.15 {
                v += 0.6 * (2.0 * pi * (50.0 + 100.0 * (-in_beat * 40.0).exp()) * in_beat).sin() * (-in_beat * 20.0).exp();
            }
            let ph = in_beat - beat_len / 2.0;
            if (0.0..0.04).contains(&ph) {
                v += 0.15 * (random() * 2.0 - 1.0) * (-ph * 80.0).exp();
            }
            if !chords.is_empty() {
                for note in chords[(beat / 4) % chords.len()].split(' ') {
                    let f = note_hz(note.parse::<f64>().unwrap() + detune / 100.0);
                    v += 0.06 * (2.0 * pi * f * t).sin() + 0.02 * (4.0 * pi * f * t).sin();
                }
            }
            *out = v as f32;
        }
        save_wav(path, &x, RATE);
    }

    // from: bpmtest.lpr TestSynthetic
    #[test]
    fn synthetic_tempo_and_key() {
        // Am, Dm, E, Am: harmonic minor (G#) so A minor is clear
        const A_MINOR: [&str; 4] = ["45 57 60 64", "50 57 62 65", "52 56 59 64", "45 57 60 64"];
        // D, G, A, D
        const D_MAJOR: [&str; 4] = ["38 54 57 62", "43 55 59 62", "45 57 61 64", "38 54 57 62"];
        let dir = std::env::temp_dir().join(format!("tidytag-bpm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let opt = AnalysisOptions { do_bpm: true, do_key: true, min_bpm: DEFAULT_MIN_BPM };
        // (name, bpm made, chords, expected key (-1: not checked), detune, seconds, expected bpm)
        let cases: [(&str, f64, &[&str], i32, f64, f64, f64); 5] = [
            ("am-128", 128.0, &A_MINOR, 21, 0.0, 60.0, 128.0),
            ("d-174", 87.0, &D_MAJOR, 2, 0.0, 60.0, 87.0), // 174 is outside 85-170: 87 expected
            ("am-122.5", 122.5, &A_MINOR, 21, 0.0, 60.0, 122.5),
            ("d-96-detuned", 96.0, &D_MAJOR, 2, 35.0, 60.0, 96.0), // 35 cents sharp
            // 20 seconds of pure sine chords are too little to tell Am from A; the tempo must hold
            ("am-140-short", 140.0, &A_MINOR, -1, 0.0, 20.0, 140.0),
        ];
        for (name, bpm, chords, key, detune, secs, want) in cases {
            let f = dir.join(format!("{name}.wav"));
            make_track(&f, bpm, secs, chords, detune);
            let r = analyze_file(&f, &opt, &AtomicBool::new(false));
            assert_eq!(r.error, "", "{name}");
            assert!((r.bpm - want).abs() < 0.1, "{name}: {} BPM", r.bpm);
            if key >= 0 {
                assert_eq!(r.key, key, "{name}: key");
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn short_file_has_no_tempo() {
        let env = vec![1.0f32; 100];
        assert_eq!(estimate_bpm(&env, 86.0, 85.0), (0.0, false));
    }
}
