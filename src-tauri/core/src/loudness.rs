//! EBU R128 / ITU-R BS.1770 loudness: K-weighting, 400 ms blocks, the two gates.
// from: loudness.pas
//
// Every step is in 1.2's order and precision, so the results match 1.2's to the last digit.

pub const RG2_REFERENCE: f64 = -18.0; // LUFS
pub const SILENCE_LOUDNESS: f64 = -70.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct Biquad {
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub a1: f64,
    pub a2: f64,
}

/// The K-weighting filter for a sample rate: (high shelf, RLB high pass).
// from: KWeighting
pub fn k_weighting(rate: u32) -> (Biquad, Biquad) {
    let pi = std::f64::consts::PI;
    let rate = rate as f64;
    // stage 1: high shelf (head effects), coefficients derived for any sample rate
    let (f0, g, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (pi * f0 / rate).tan();
    let vh = 10f64.powf(g / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let pre = Biquad {
        b0: (vh + vb * k / q + k * k) / a0,
        b1: 2.0 * (k * k - vh) / a0,
        b2: (vh - vb * k / q + k * k) / a0,
        a1: 2.0 * (k * k - 1.0) / a0,
        a2: (1.0 - k / q + k * k) / a0,
    };
    // stage 2: RLB high pass
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (pi * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let rlb = Biquad { b0: 1.0, b1: -2.0, b2: 1.0, a1: 2.0 * (k * k - 1.0) / a0, a2: (1.0 - k / q + k * k) / a0 };
    (pre, rlb)
}

// from: TLoudnessMeter
#[derive(Default)]
pub struct LoudnessMeter {
    rate: u32,
    channels: u32,
    pre: Biquad,
    rlb: Biquad,
    /// filter state per channel: two delay elements per stage (transposed direct form II)
    z: Vec<[f64; 4]>,
    weight: Vec<f64>,
    /// 100 ms sub-blocks
    sub_len: u64,
    sub_pos: u64,
    sub_sum: f64,
    /// the last four sub-block sums (ring)
    subs: [f64; 4],
    sub_count: u64,
    blocks: Vec<f64>,
    peak: f64,
    /// for files shorter than one block
    total_sum: f64,
    total_frames: u64,
}

impl LoudnessMeter {
    pub fn new() -> LoudnessMeter {
        LoudnessMeter::default()
    }

    /// Called before the first samples and again if the stream format changes.
    // from: TLoudnessMeter.SetFormat
    pub fn set_format(&mut self, rate: u32, channels: u32) -> Result<(), String> {
        if rate == self.rate && channels == self.channels {
            return Ok(());
        }
        if rate == 0 || channels == 0 {
            return Err("invalid audio format".into());
        }
        self.rate = rate;
        self.channels = channels;
        (self.pre, self.rlb) = k_weighting(rate);
        self.z = vec![[0.0; 4]; channels as usize];
        // channel weights: surround channels count 1.41, LFE not at all (WAVE/MF 5.1 order)
        let mut w = vec![1.0; channels as usize];
        // mono is played on both speakers: counted as dual mono (EBU Tech 3343, as rsgain/foobar2000)
        if channels == 1 {
            w[0] = 2.0;
        } else if channels == 5 {
            w[3] = 1.41;
            w[4] = 1.41;
        } else if channels >= 6 {
            w[3] = 0.0;
            w[4] = 1.41;
            w[5] = 1.41;
        }
        self.weight = w;
        self.sub_len = (crate::text::pascal_round(rate as f64 / 10.0) as u64).max(1); // Pascal Round: ties to even
        self.sub_pos = 0;
        self.sub_sum = 0.0;
        self.sub_count = 0;
        Ok(())
    }

    /// Interleaved float samples, 1.0 = full scale.
    // from: TLoudnessMeter.AddFrames
    pub fn add_frames(&mut self, data: &[f32]) {
        let ch = self.channels as usize;
        if ch == 0 {
            return; // 1.2 raises 'no audio format'; the decoders always set a format first
        }
        for frame in data.chunks_exact(ch) {
            let mut s = 0.0f64;
            for (c, &x) in frame.iter().enumerate() {
                let mut x = x as f64;
                let a = x.abs();
                if a > self.peak {
                    self.peak = a;
                }
                if self.weight[c] == 0.0 {
                    continue;
                }
                let z = &mut self.z[c];
                let (p, r) = (self.pre, self.rlb);
                // stage 1
                let mut y = p.b0 * x + z[0];
                z[0] = p.b1 * x - p.a1 * y + z[1];
                z[1] = p.b2 * x - p.a2 * y;
                x = y;
                // stage 2
                y = r.b0 * x + z[2];
                z[2] = r.b1 * x - r.a1 * y + z[3];
                z[3] = r.b2 * x - r.a2 * y;
                s += self.weight[c] * y * y;
            }
            self.sub_sum += s;
            self.total_sum += s;
            self.total_frames += 1;
            self.sub_pos += 1;
            if self.sub_pos == self.sub_len {
                self.subs[(self.sub_count % 4) as usize] = self.sub_sum;
                self.sub_count += 1;
                self.sub_sum = 0.0;
                self.sub_pos = 0;
                if self.sub_count >= 4 {
                    self.blocks.push((self.subs[0] + self.subs[1] + self.subs[2] + self.subs[3]) / (4.0 * self.sub_len as f64));
                }
            }
        }
    }

    /// Mean square of each 400 ms block (gating input); for a very short file the whole file.
    // from: TLoudnessMeter.Blocks
    pub fn blocks(&self) -> Vec<f64> {
        if self.blocks.is_empty() && self.total_frames > 0 {
            return vec![self.total_sum / self.total_frames as f64];
        }
        self.blocks.clone()
    }

    pub fn peak(&self) -> f64 {
        self.peak
    }

    pub fn frames(&self) -> u64 {
        self.total_frames
    }
}

// from: BlockLoudness
fn block_loudness(e: f64) -> f64 {
    if e <= 0.0 {
        return f64::NEG_INFINITY;
    }
    -0.691 + 10.0 * e.log10()
}

/// Gated loudness in LUFS of the given blocks; -Infinity when everything is below -70 LUFS.
// from: GatedLoudness
pub fn gated_loudness(blocks: &[f64]) -> f64 {
    // absolute gate: -70 LUFS
    let abs_gate = 10f64.powf((SILENCE_LOUDNESS + 0.691) / 10.0);
    let (mut sum, mut n) = (0.0f64, 0usize);
    for &b in blocks {
        if b >= abs_gate {
            sum += b;
            n += 1;
        }
    }
    if n == 0 {
        return f64::NEG_INFINITY;
    }
    // relative gate: 10 LU below the loudness of the blocks that passed
    let rel_gate = sum / n as f64 * 0.1;
    let (mut sum, mut n) = (0.0f64, 0usize);
    for &b in blocks {
        if b >= abs_gate && b >= rel_gate {
            sum += b;
            n += 1;
        }
    }
    if n == 0 {
        return f64::NEG_INFINITY;
    }
    block_loudness(sum / n as f64)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// 1 kHz sine segments (seconds, dBFS per channel; < -900 = silence) on the given channels.
    pub(crate) fn sine(rate: u32, channels: usize, segs: &[(f64, f64)], on: &[usize]) -> Vec<f32> {
        let mut out = Vec::new();
        let mut ph = 0.0f64;
        for &(sec, db) in segs {
            let amp = if db < -900.0 { 0.0 } else { 10f64.powf(db / 20.0) };
            for _ in 0..(sec * rate as f64).round() as usize {
                let x = amp * ph.sin();
                ph += 2.0 * std::f64::consts::PI * 1000.0 / rate as f64;
                if ph > 2.0 * std::f64::consts::PI {
                    ph -= 2.0 * std::f64::consts::PI;
                }
                for c in 0..channels {
                    out.push(if on.contains(&c) { x as f32 } else { 0.0 });
                }
            }
        }
        out
    }

    pub(crate) fn measure(rate: u32, channels: usize, data: &[f32]) -> (f64, LoudnessMeter) {
        let mut m = LoudnessMeter::new();
        m.set_format(rate, channels as u32).unwrap();
        m.add_frames(data);
        (gated_loudness(&m.blocks()), m)
    }

    fn all(ch: usize) -> Vec<usize> {
        (0..ch).collect()
    }

    // from: rgtest.lpr Known (t1..t4)
    #[test]
    fn ebu_3341_known_signals() {
        let cases: [(&[(f64, f64)], f64); 4] = [
            (&[(20.0, -23.0)], -23.0),
            (&[(20.0, -33.0)], -33.0),
            (&[(10.0, -36.0), (60.0, -23.0), (10.0, -36.0)], -23.0),
            (&[(10.0, -72.0), (10.0, -36.0), (60.0, -23.0), (10.0, -36.0), (10.0, -72.0)], -23.0),
        ];
        for (segs, want) in cases {
            let (l, _) = measure(48000, 2, &sine(48000, 2, segs, &all(2)));
            assert!((l - want).abs() <= 0.1, "{l} vs {want}");
        }
    }

    #[test]
    fn mono_counts_as_dual_mono() {
        let (l, _) = measure(44100, 1, &sine(44100, 1, &[(20.0, -23.0)], &[0]));
        assert!((l + 23.0).abs() <= 0.1, "{l}");
    }

    #[test]
    fn surround_weights() {
        let (lfe, _) = measure(48000, 6, &sine(48000, 6, &[(10.0, -23.0)], &[3]));
        assert_eq!(lfe, f64::NEG_INFINITY);
        let (side, _) = measure(48000, 5, &sine(48000, 5, &[(10.0, -23.0)], &[3]));
        let (front, _) = measure(48000, 5, &sine(48000, 5, &[(10.0, -23.0)], &[0]));
        assert!((side - front - 10.0 * 1.41f64.log10()).abs() <= 0.01, "{side} {front}");
    }

    #[test]
    fn odd_rates() {
        for rate in [22050, 96000] {
            let (l, _) = measure(rate, 2, &sine(rate, 2, &[(20.0, -23.0)], &all(2)));
            assert!((l + 23.0).abs() <= 0.1, "{rate}: {l}");
        }
    }

    #[test]
    fn very_short_file_is_one_block() {
        let (l, m) = measure(44100, 2, &sine(44100, 2, &[(0.1, -23.0)], &all(2)));
        assert_eq!(m.blocks().len(), 1);
        assert!(l.is_finite());
    }
}
