//! ReplayGain 2.0 values from loudness measurements.
// from: replaygain.pas

use crate::loudness::{gated_loudness, RG2_REFERENCE};
use crate::model::{rg_gain_text, rg_peak_text};

// from: TRGMeasure
#[derive(Debug, Clone, Default)]
pub struct Measure {
    pub path: String,
    pub blocks: Vec<f64>,
    pub peak: f64,
    /// LUFS; -Infinity for silence
    pub loudness: f64,
    /// '' = measured
    pub error: String,
}

const NO_SOUND: &str = "ingen lyd";

/// Measures one file.
// from: MeasureFile
pub fn measure_file(path: &std::path::Path, cancel: &std::sync::atomic::AtomicBool) -> Measure {
    struct Sink(crate::loudness::LoudnessMeter);
    impl crate::decode::PcmSink for Sink {
        fn format(&mut self, rate: u32, channels: u32) -> Result<(), String> {
            self.0.set_format(rate, channels)
        }
        fn data(&mut self, d: &[f32]) {
            self.0.add_frames(d)
        }
    }
    let mut m = Measure { path: path.to_string_lossy().into_owned(), loudness: f64::NEG_INFINITY, ..Default::default() };
    let mut sink = Sink(crate::loudness::LoudnessMeter::new());
    if let Err(e) = crate::decode::decode_audio(path, &mut sink, cancel) {
        m.error = e;
        return m;
    }
    if sink.0.frames() == 0 {
        m.error = NO_SOUND.into();
        return m;
    }
    m.blocks = sink.0.blocks();
    m.peak = sink.0.peak();
    m.loudness = gated_loudness(&m.blocks);
    m
}

/// The track gain text; '' for silence.
// from: TrackGainText
pub fn track_gain_text(m: &Measure) -> String {
    if !m.loudness.is_finite() {
        return String::new();
    }
    rg_gain_text(RG2_REFERENCE - m.loudness)
}

/// Album gain ('' for silence) and peak over all blocks of the given measures.
// from: AlbumValues
pub fn album_values(ms: &[&Measure]) -> (String, String) {
    let all: Vec<f64> = ms.iter().flat_map(|m| m.blocks.iter().copied()).collect();
    let peak = ms.iter().fold(0.0f64, |p, m| p.max(m.peak));
    let l = gated_loudness(&all);
    let gain = if l.is_infinite() { String::new() } else { rg_gain_text(RG2_REFERENCE - l) };
    (gain, rg_peak_text(peak))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loudness::tests::{measure, sine};
    use crate::model::parse_rg_gain;

    fn m(db: f64) -> Measure {
        let (l, meter) = measure(48000, 2, &sine(48000, 2, &[(20.0, db)], &[0, 1]));
        Measure { path: String::new(), blocks: meter.blocks(), peak: meter.peak(), loudness: l, error: String::new() }
    }

    #[test]
    fn silence_gives_no_gain() {
        let (l, meter) = measure(44100, 2, &sine(44100, 2, &[(5.0, -999.0)], &[0, 1]));
        let s = Measure { path: String::new(), blocks: meter.blocks(), peak: meter.peak(), loudness: l, error: String::new() };
        assert_eq!(track_gain_text(&s), "");
    }

    // from: rgtest.lpr — -23 and -33 files of equal length: the album is the energy mean,
    // -23 + 10*log10((1 + 0.1) / 2) = -25.60 LUFS -> 7.60 dB
    #[test]
    fn album_is_the_energy_mean() {
        let (a, b) = (m(-23.0), m(-33.0));
        assert!((parse_rg_gain(&track_gain_text(&a)).unwrap() - 5.0).abs() <= 0.1); // rgtest: within 0.1 of -23 LUFS
        assert_eq!(rg_gain_text(-18.0 - (-23.0)), "5.00 dB");
        let (gain, peak) = album_values(&[&a, &b]);
        assert!((parse_rg_gain(&gain).unwrap() - 7.60).abs() <= 0.02, "{gain}");
        assert_eq!(peak, crate::model::rg_peak_text(a.peak.max(b.peak)));
    }
}
