//! The Master Rack's bitcrusher (best-of-three P0-7): a port of the F38-BCSH
//! (deenbee/OpenRB-338, `master_rack.rs`), sample rate and bit depth reduction
//! in three modes. It lives on the master bus, after the master gain, and is
//! off by default, so a song without it renders byte-identically.
//!
//! Engine numerics: compute in `f64`, store `f32` where the bus stores it, no
//! FMA. The unit holds no allocation and no lock, so it runs in the audio
//! callback.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// The engine's sample rate, in Hz.
pub const SAMPLE_RATE: f64 = 44_100.0;

/// The F38-BCSH bitcrusher's three ways of crushing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CrushMode {
    /// The whole signal: sample and hold at the RATE, a hard staircase of
    /// 2^BITS steps.
    #[default]
    Bitcrush,
    /// Only what is above [`HIGH_CRUSH_HZ`]: the bass stays clean and solid.
    HighCrush,
    /// A rounded staircase (`x - sin(2 pi x / step) * step / 2 pi`): softer,
    /// fewer harsh harmonics than the hard steps.
    SineCrush,
}

impl CrushMode {
    /// Every mode, in the selector's order.
    pub const ALL: [CrushMode; 3] = [Self::Bitcrush, Self::HighCrush, Self::SineCrush];

    /// The mode's name for the selector.
    pub fn name(self) -> &'static str {
        match self {
            CrushMode::Bitcrush => "Bitcrush",
            CrushMode::HighCrush => "High Crush",
            CrushMode::SineCrush => "Sine Crush",
        }
    }
}

/// The crossover of [`CrushMode::HighCrush`], in Hz.
pub const HIGH_CRUSH_HZ: f64 = 250.0;
/// The lowest and the highest sample rate of the bitcrusher's RATE, in Hz.
pub const CRUSH_MIN_HZ: f64 = 1_000.0;
pub const CRUSH_MAX_HZ: f64 = SAMPLE_RATE;

/// Settings for the F38-BCSH bitcrusher: sample rate and bit depth reduction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BitcrushSettings {
    /// Off by default, also in a rack that is on: a preset without the unit
    /// sounds as before.
    pub enabled: bool,
    pub mode: CrushMode,
    /// The sample rate it holds the signal at (0.0 to 1.0: 44.1 kHz down to
    /// 1 kHz, on an exponential curve).
    pub rate: f32,
    /// The bit depth (1.0 to 16.0; fractional depths step smoothly between the
    /// whole ones).
    pub bits: f32,
    /// Dry/wet mix (0.0 to 1.0).
    pub mix: f32,
    /// Output level of the unit, in dB (-24.0 to +6.0).
    pub level_db: f32,
}

impl Default for BitcrushSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: CrushMode::Bitcrush,
            rate: 0.35,
            bits: 8.0,
            mix: 0.5,
            level_db: 0.0,
        }
    }
}

impl BitcrushSettings {
    /// The sample rate the RATE knob holds the signal at, in Hz.
    pub fn rate_hz(&self) -> f64 {
        let t = (self.rate as f64).clamp(0.0, 1.0);
        CRUSH_MAX_HZ * (CRUSH_MIN_HZ / CRUSH_MAX_HZ).powf(t)
    }

    /// The output level as a linear gain.
    pub fn level_gain(&self) -> f64 {
        10.0f64.powf((self.level_db as f64).clamp(-24.0, 6.0) / 20.0)
    }

    /// Clamp every field into its range; a non-finite value takes its default.
    pub fn sanitize(&mut self) {
        fn finite(v: f32, lo: f32, hi: f32, default: f32) -> f32 {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                default
            }
        }
        let d = Self::default();
        self.rate = finite(self.rate, 0.0, 1.0, d.rate);
        self.bits = finite(self.bits, 1.0, 16.0, d.bits);
        self.mix = finite(self.mix, 0.0, 1.0, d.mix);
        self.level_db = finite(self.level_db, -24.0, 6.0, d.level_db);
    }
}

/// Quantizes `x` to `levels` steps over -1..1, hard (a staircase) or rounded
/// (sine crush).
pub fn crush_sample(x: f64, levels: f64, sine: bool) -> f64 {
    let step = 2.0 / levels.max(2.0);
    if sine {
        x - (2.0 * PI * x / step).sin() * step / (2.0 * PI)
    } else {
        (x / step).round() * step
    }
}

/// The bitcrusher's DSP state: the held samples, the hold phase, the high
/// crush's crossover low-pass. One instance per master bus (stereo).
#[derive(Debug, Clone, Default)]
pub struct Bitcrusher {
    hold: [f64; 2],
    phase: f64,
    low: [f64; 2],
    /// Peak (linear) of the crushed signal in the last block, for the LED
    /// display.
    peak: f32,
}

impl Bitcrusher {
    /// A fresh unit: silence held, no peak.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget the held audio: a unit switched on starts clean, with no stale
    /// audio in its hold.
    pub fn reset(&mut self) {
        self.hold = [0.0; 2];
        self.phase = 0.0;
        self.low = [0.0; 2];
        self.peak = 0.0;
    }

    /// The peak of the crushed signal in the last block processed (0.0 when
    /// the unit is off or has not run).
    pub fn peak(&self) -> f32 {
        self.peak
    }

    /// Process one block in place. A disabled unit leaves the block alone:
    /// bypass is silence in the effect, not a different sound.
    pub fn process(&mut self, settings: &BitcrushSettings, l: &mut [f32], r: &mut [f32]) {
        if !settings.enabled {
            return;
        }
        let step = settings.rate_hz() / SAMPLE_RATE;
        let levels = 2.0f64.powf((settings.bits as f64).clamp(1.0, 16.0));
        let mode = settings.mode;
        let mix = (settings.mix as f64).clamp(0.0, 1.0);
        let level = settings.level_gain();
        let lp_k = 1.0 - (-2.0 * PI * HIGH_CRUSH_HZ / SAMPLE_RATE).exp();
        let sine = mode == CrushMode::SineCrush;
        let mut peak = 0.0f32;
        for (li, ri) in l.iter_mut().zip(r.iter_mut()) {
            let dry = [(*li) as f64, (*ri) as f64];
            // High Crush crushes only what is above the crossover (a one-pole
            // split, which sums back to the input exactly).
            let mut src = dry;
            if mode == CrushMode::HighCrush {
                for ch in 0..2 {
                    self.low[ch] += lp_k * (dry[ch] - self.low[ch]);
                    src[ch] = dry[ch] - self.low[ch];
                }
            }
            self.phase += step;
            if self.phase >= 1.0 {
                self.phase -= self.phase.floor();
                for (hold, x) in self.hold.iter_mut().zip(src) {
                    *hold = crush_sample(x, levels, sine);
                }
            }
            let mut wet = self.hold;
            if mode == CrushMode::HighCrush {
                for (w, low) in wet.iter_mut().zip(self.low) {
                    *w += low;
                }
            }
            peak = peak.max(wet[0].abs().max(wet[1].abs()) as f32);
            *li = ((dry[0] + mix * (wet[0] - dry[0])) * level) as f32;
            *ri = ((dry[1] + mix * (wet[1] - dry[1])) * level) as f32;
        }
        self.peak = peak;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_block(freq: f64) -> [f32; 64] {
        let mut out = [0.0f32; 64];
        for (i, x) in out.iter_mut().enumerate() {
            *x = (2.0 * PI * freq * i as f64 / SAMPLE_RATE).sin() as f32;
        }
        out
    }

    #[test]
    fn rate_spans_44k1_to_1k_exponentially() {
        let top = BitcrushSettings {
            rate: 0.0,
            ..Default::default()
        };
        assert!((top.rate_hz() - 44_100.0).abs() < 1e-6);
        let bottom = BitcrushSettings {
            rate: 1.0,
            ..Default::default()
        };
        assert!((bottom.rate_hz() - 1_000.0).abs() < 1e-6);
        // the middle of the knob is the geometric middle of the range
        let mid = BitcrushSettings {
            rate: 0.5,
            ..Default::default()
        };
        let geo = (44_100.0f64 * 1_000.0).sqrt();
        assert!((mid.rate_hz() - geo).abs() < 1e-6);
    }

    #[test]
    fn disabled_leaves_the_block_alone() {
        let mut crush = Bitcrusher::new();
        let mut l = sine_block(440.0);
        let mut r = sine_block(440.0);
        let before = (l, r);
        crush.process(&BitcrushSettings::default(), &mut l, &mut r);
        assert_eq!((l, r), before);
        assert_eq!(crush.peak(), 0.0);
    }

    #[test]
    fn full_rate_full_bits_is_near_identity() {
        let mut crush = Bitcrusher::new();
        let mut l = sine_block(440.0);
        let mut r = sine_block(440.0);
        let s = BitcrushSettings {
            enabled: true,
            rate: 0.0,
            bits: 16.0,
            mix: 1.0,
            ..Default::default()
        };
        crush.process(&s, &mut l, &mut r);
        for (a, b) in l.iter().zip(sine_block(440.0).iter()) {
            assert!((a - b).abs() < 1e-4, "{a} vs {b}");
        }
    }

    #[test]
    fn the_three_modes_sound_different() {
        let mk = |mode: CrushMode| {
            let mut crush = Bitcrusher::new();
            let mut l = sine_block(440.0);
            let mut r = sine_block(440.0);
            let s = BitcrushSettings {
                enabled: true,
                mode,
                rate: 0.9,
                bits: 4.0,
                mix: 1.0,
                ..Default::default()
            };
            crush.process(&s, &mut l, &mut r);
            l
        };
        let bit = mk(CrushMode::Bitcrush);
        let high = mk(CrushMode::HighCrush);
        let sine = mk(CrushMode::SineCrush);
        assert_ne!(bit, high);
        assert_ne!(bit, sine);
        assert_ne!(high, sine);
    }

    #[test]
    fn high_crush_leaves_the_bass_clean() {
        // A constant (DC) is below the 250 Hz crossover: once the one-pole
        // split has settled, the low part is the whole signal and the crushed
        // high part is zero, so the output is the dry signal — the bass is
        // never quantized.
        let mut crush = Bitcrusher::new();
        let s = BitcrushSettings {
            enabled: true,
            mode: CrushMode::HighCrush,
            rate: 1.0,
            bits: 1.0,
            mix: 1.0,
            ..Default::default()
        };
        let mut l = [0.5f32; 64];
        let mut r = [0.5f32; 64];
        // A fresh DC block each time: processing in place would feed the
        // previous block's settling ramp back in as the input.
        for _ in 0..4 {
            l.fill(0.5);
            r.fill(0.5);
            crush.process(&s, &mut l, &mut r);
        }
        for x in l.iter().chain(r.iter()) {
            assert!((x - 0.5).abs() < 0.01, "{x}");
        }
    }

    #[test]
    fn level_minus_24db_is_about_0063() {
        let mut crush = Bitcrusher::new();
        let mut l = [1.0f32; 64];
        let mut r = [1.0f32; 64];
        let s = BitcrushSettings {
            enabled: true,
            rate: 0.0,
            bits: 16.0,
            mix: 0.0,
            level_db: -24.0,
            ..Default::default()
        };
        crush.process(&s, &mut l, &mut r);
        assert!((l[0] - 0.063_095_734).abs() < 1e-6);
    }

    #[test]
    fn mix_zero_is_dry_at_unity_level() {
        let mut crush = Bitcrusher::new();
        let mut l = sine_block(440.0);
        let mut r = sine_block(440.0);
        let s = BitcrushSettings {
            enabled: true,
            rate: 1.0,
            bits: 1.0,
            mix: 0.0,
            ..Default::default()
        };
        crush.process(&s, &mut l, &mut r);
        assert_eq!(l, sine_block(440.0));
    }

    #[test]
    fn reset_clears_the_hold() {
        let mut crush = Bitcrusher::new();
        let mut l = [0.8f32; 64];
        let mut r = [0.8f32; 64];
        let s = BitcrushSettings {
            enabled: true,
            rate: 1.0,
            bits: 2.0,
            mix: 1.0,
            ..Default::default()
        };
        crush.process(&s, &mut l, &mut r);
        assert!(crush.peak() > 0.0);
        crush.reset();
        assert_eq!(crush.peak(), 0.0);
        // after the reset the hold is silence again: a zero block stays zero
        let mut z = [0.0f32; 64];
        let mut z2 = [0.0f32; 64];
        crush.process(&s, &mut z, &mut z2);
        assert_eq!(z, [0.0f32; 64]);
    }
}
