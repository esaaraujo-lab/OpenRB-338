//! One instrument's dedicated FX rack (Module 5, Passo 5): the four effects of the
//! Master strip (PCF, delay, distortion, compressor) as one instrument's own inserts,
//! in series before the shared Master inserts. The signal path is instrument → dedicated
//! (when the instrument has one) → Master → export; without a dedicated rack the
//! instrument goes straight to the Master, and no new insert is in the path, so old
//! songs render byte-identically.
//!
//! The DSP is not new: the PCF and delay are the sampler's own inserts
//! ([`OwnPcf`]/[`OwnDelay`], `s3m_fx.rs`), and the distortion and compressor are
//! mirrors per side ([`Distortion`]/[`Compressor`]), exactly as the sampler's bus
//! already mirrors the shared inserts (`bus.rs`). What is new is the settings (the
//! plates' knobs in 0..1) and one instance per owner. The order inside the rack is
//! PCF → Delay → Dist → Comp (the sampler's own_pcf → own_delay, extended with
//! Dist → Comp after; the sampler's order is never changed).
//!
//! The channel bus the dedicated runs on is mono ([`Block`]), while the PCF and
//! delay are stereo-only: the dedicated runs dual-mono (both sides fed the bus) and
//! folds back to mono `(L + R) / 2`. For the PCF, distortion and compressor the two
//! sides stay identical (the same input, the same state evolution), so the fold is
//! exact; for the delay's pan the fold is the standard mono mix of the two panned
//! sides.

use crate::comp::Compressor;
use crate::dist::Distortion;
use crate::frame::{Block, BlockContext, InsertEffect, SongDevice};
use crate::studio::s3m_fx::{OwnDelay, OwnPcf};

use super::bus::{OwnDelaySettings, OwnPcfSettings};

/// The dedicated rack's distortion (the DIST plate): the `Distortion`'s parameters
/// as plain 0..1 values, the plate's knobs.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OwnDistSettings {
    pub enabled: bool,
    /// The amount, 0..1.
    pub amount: f64,
    /// The shape, 0..1.
    pub shape: f64,
}

/// The dedicated rack's compressor (the COMP plate): the `Compressor`'s parameters
/// as plain 0..1 values, the plate's knobs.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OwnCompSettings {
    pub enabled: bool,
    /// The ratio, 0..1.
    pub ratio: f64,
    /// The threshold, 0..1.
    pub threshold: f64,
}

/// One instrument's dedicated FX rack: the four effects' settings, in the rack's
/// order (PCF → Delay → Dist → Comp). `serde(default)`: older projects load with
/// no dedicated rack, and a missing field keeps its default.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DedicatedFxSettings {
    pub pcf: OwnPcfSettings,
    pub delay: OwnDelaySettings,
    pub dist: OwnDistSettings,
    pub comp: OwnCompSettings,
}

impl Default for DedicatedFxSettings {
    fn default() -> Self {
        Self {
            pcf: OwnPcfSettings::default(),
            // the delay's level and damp knobs are gone from the plate (as the
            // sampler's): the engine keeps the values the knobs used to default to
            // (0.7 wet, 0.3 damp), so the sound does not change
            delay: OwnDelaySettings {
                level: 0.7,
                damp: 0.3,
                ..OwnDelaySettings::default()
            },
            dist: OwnDistSettings::default(),
            comp: OwnCompSettings::default(),
        }
    }
}

impl From<&rbs::DedicatedFx> for DedicatedFxSettings {
    /// The chunk's panel values (0..1000, the mode switch as the plate shows it)
    /// as the engine's 0..1 settings: the faders over 999, the knobs over 1000,
    /// the pan centered at 500, the mode inverted (the plate's 1 is low-pass,
    /// the engine's 0 is). The delay's level and damp have no knobs on the plate,
    /// so they keep the default's 0.7 wet and 0.3 damp.
    fn from(fx: &rbs::DedicatedFx) -> Self {
        let fader = |v: u16| f64::from(v) / 999.0;
        let knob = |v: u16| f64::from(v) / 1000.0;
        Self {
            pcf: OwnPcfSettings {
                enabled: fx.pcf_enabled,
                mode: u8::from(fx.pcf_mode == 0),
                freq: fader(fx.pcf_freq),
                q: fader(fx.pcf_q),
                amt: fader(fx.pcf_amt),
                dec: fader(fx.pcf_dec),
                pattern: fx.pcf_pattern,
            },
            delay: OwnDelaySettings {
                enabled: fx.delay_enabled,
                steps: fx.delay_steps,
                triplet: fx.delay_triplet,
                pan: f64::from(fx.delay_pan) / 500.0 - 1.0,
                feedback: knob(fx.delay_feedback),
                // the plate has no level/damp knobs: the values the knobs used to
                // default to (0.7 wet, 0.3 damp), as `DedicatedFxSettings::default`
                level: 0.7,
                damp: 0.3,
            },
            dist: OwnDistSettings {
                enabled: fx.dist_enabled,
                amount: knob(fx.dist_amount),
                shape: knob(fx.dist_shape),
            },
            comp: OwnCompSettings {
                enabled: fx.comp_enabled,
                ratio: knob(fx.comp_ratio),
                threshold: knob(fx.comp_threshold),
            },
        }
    }
}

impl DedicatedFxSettings {
    /// Clamps every field to its range (a non-finite value takes the default), as
    /// [`super::bus::SamplerBusSettings::sanitize`] does for the sampler's own FX.
    pub fn sanitize(&mut self) {
        fn finite(value: f64, default: f64, lo: f64, hi: f64) -> f64 {
            if value.is_finite() {
                value.clamp(lo, hi)
            } else {
                default
            }
        }
        self.pcf.freq = finite(self.pcf.freq, 0.0, 0.0, 1.0);
        self.pcf.q = finite(self.pcf.q, 0.0, 0.0, 1.0);
        self.pcf.amt = finite(self.pcf.amt, 0.0, 0.0, 1.0);
        self.pcf.dec = finite(self.pcf.dec, 0.0, 0.0, 1.0);
        self.delay.steps = self.delay.steps.clamp(0, 16);
        self.delay.pan = finite(self.delay.pan, 0.0, -1.0, 1.0);
        self.delay.feedback = finite(self.delay.feedback, 0.0, 0.0, 1.0);
        self.delay.level = finite(self.delay.level, 0.7, 0.0, 1.0);
        self.delay.damp = finite(self.delay.damp, 0.3, 0.0, 1.0);
        self.dist.amount = finite(self.dist.amount, 0.0, 0.0, 1.0);
        self.dist.shape = finite(self.dist.shape, 0.0, 0.0, 1.0);
        self.comp.ratio = finite(self.comp.ratio, 0.0, 0.0, 1.0);
        self.comp.threshold = finite(self.comp.threshold, 0.0, 0.0, 1.0);
    }
}

/// Which instrument a dedicated rack belongs to: a fixed machine (0 = the first
/// 303, 1 = the second, 2 = the 808, 3 = the 909 — the sampler is the bus's own
/// inserts, not a rack here) or a module, by its session id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DedicatedOwner {
    Fixed(u8),
    Module(u32),
}

impl Default for DedicatedOwner {
    fn default() -> Self {
        Self::Fixed(0)
    }
}

/// One instrument's dedicated rack, as the settings box carries it: its owner and
/// its four effects' settings.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DedicatedFxSpec {
    pub owner: DedicatedOwner,
    pub settings: DedicatedFxSettings,
}

/// The dedicated rack's DSP state, one instance per owner: the PCF and delay's own
/// state plus a distortion and a compressor mirror per side. Created with the
/// instrument's rack and destroyed with it, never rebuilt by a settings change
/// that does not touch the rack (the state holds the filter and delay tails).
pub struct DedicatedFxState {
    pcf: OwnPcf,
    delay: OwnDelay,
    dist: [Distortion; 2],
    comp: [Compressor; 2],
}

impl Default for DedicatedFxState {
    fn default() -> Self {
        Self {
            pcf: OwnPcf::default(),
            delay: OwnDelay::default(),
            dist: std::array::from_fn(|_| Distortion::new()),
            comp: std::array::from_fn(|_| Compressor::new()),
        }
    }
}

/// A 0..1 setting as the protocol's 0..127 byte (the plate's knob value).
pub(crate) fn param(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 127.0).round() as u8
}

/// The fixed machines' dedicated racks of a four-channel settings array (the
/// plugin document's `dedicated`, the panel's four racks): one spec per channel
/// whose settings differ from the default. A channel at the default has every
/// effect off, so no rack there sounds exactly like one, and none is carried.
pub fn fixed_specs(settings: &[DedicatedFxSettings; 4]) -> Vec<DedicatedFxSpec> {
    settings
        .iter()
        .enumerate()
        .filter(|(_, s)| **s != DedicatedFxSettings::default())
        .map(|(c, s)| DedicatedFxSpec {
            owner: DedicatedOwner::Fixed(c as u8),
            settings: *s,
        })
        .collect()
}

/// Validate a dedicated-rack list from a settings box or a chunk (the sampler's
/// dedicated is the bus's own inserts, not a rack here): dedupe by owner (the
/// first wins), drop Fixed(4+) and Module(0), cap at 12 (4 fixed + 8 modules).
pub fn validate_dedicated(specs: &[DedicatedFxSpec]) -> Vec<DedicatedFxSpec> {
    let mut out: Vec<DedicatedFxSpec> = Vec::new();
    for spec in specs {
        let ok = match spec.owner {
            DedicatedOwner::Fixed(n) => n < 4,
            DedicatedOwner::Module(id) => id != 0,
        };
        if !ok || out.iter().any(|s| s.owner == spec.owner) {
            continue;
        }
        out.push(spec.clone());
        if out.len() >= 12 {
            break;
        }
    }
    out
}

impl DedicatedFxState {
    /// One block of the channel bus through the rack, in series (PCF → Delay →
    /// Dist → Comp). Each effect gates on its own `enabled`: a disabled effect
    /// leaves the bus untouched and its state frozen, as the sampler's mirrors do.
    /// `frames_per_step` is the transport's sixteenth in frames (the delay's
    /// length); `ctx` is the block's, for the mirrors.
    pub fn process(
        &mut self,
        bus: &mut Block,
        settings: &DedicatedFxSettings,
        frames_per_step: f64,
        ctx: &BlockContext,
    ) {
        // dual-mono through the stereo PCF and delay, then the per-side mirrors
        let mut stereo: [[f64; 64]; 2] =
            std::array::from_fn(|_| std::array::from_fn(|j| f64::from(bus[j])));
        self.pcf.process(&mut stereo, &settings.pcf);
        self.delay
            .process(&mut stereo, &settings.delay, frames_per_step);
        if settings.dist.enabled {
            for (channel, dist) in stereo.iter_mut().zip(&mut self.dist) {
                dist.set_param(crate::dist::ENABLED as u8, 1);
                dist.set_param(crate::dist::AMOUNT as u8, param(settings.dist.amount));
                dist.set_param(crate::dist::SHAPE as u8, param(settings.dist.shape));
                let mut mono: Block = std::array::from_fn(|j| channel[j] as f32);
                dist.process(&mut mono, ctx);
                for (sample, out) in channel.iter_mut().zip(mono) {
                    *sample = f64::from(out);
                }
            }
        }
        if settings.comp.enabled {
            for (channel, comp) in stereo.iter_mut().zip(&mut self.comp) {
                comp.set_param(crate::comp::ENABLED as u8, 1);
                comp.set_param(crate::comp::AMOUNT as u8, param(settings.comp.ratio));
                comp.set_param(crate::comp::THRESHOLD as u8, param(settings.comp.threshold));
                let mut mono: Block = std::array::from_fn(|j| channel[j] as f32);
                comp.process(&mut mono, ctx);
                for (sample, out) in channel.iter_mut().zip(mono) {
                    *sample = f64::from(out);
                }
            }
        }
        // the fold back to mono: exact when the sides stayed identical (the PCF,
        // distortion and compressor), the standard mono mix of the delay's pan
        for (j, sample) in bus.iter_mut().enumerate() {
            *sample = ((stereo[0][j] + stereo[1][j]) / 2.0) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The delay's level and damp default to the plate's old knob values, not to
    /// zero (a zero wet level would silence the delay even when it is on).
    #[test]
    fn the_delay_defaults_are_wet() {
        let s = DedicatedFxSettings::default();
        assert_eq!((s.delay.level, s.delay.damp), (0.7, 0.3));
        assert!(!s.pcf.enabled && !s.delay.enabled && !s.dist.enabled && !s.comp.enabled);
    }

    #[test]
    fn sanitize_clamps_and_repairs() {
        let mut s = DedicatedFxSettings {
            pcf: OwnPcfSettings {
                freq: f64::NAN,
                q: 2.0,
                ..OwnPcfSettings::default()
            },
            delay: OwnDelaySettings {
                steps: 99,
                pan: -2.0,
                feedback: f64::INFINITY,
                ..OwnDelaySettings::default()
            },
            dist: OwnDistSettings {
                amount: -1.0,
                ..OwnDistSettings::default()
            },
            comp: OwnCompSettings {
                threshold: 5.0,
                ..OwnCompSettings::default()
            },
        };
        s.sanitize();
        assert_eq!(s.pcf.freq, 0.0);
        assert_eq!(s.pcf.q, 1.0);
        assert_eq!(s.delay.steps, 16);
        assert_eq!(s.delay.pan, -1.0);
        assert_eq!(s.delay.feedback, 0.0);
        assert_eq!(s.dist.amount, 0.0);
        assert_eq!(s.comp.threshold, 1.0);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let s = DedicatedFxSettings {
            pcf: OwnPcfSettings {
                enabled: true,
                mode: 1,
                freq: 0.5,
                ..OwnPcfSettings::default()
            },
            dist: OwnDistSettings {
                enabled: true,
                amount: 0.8,
                shape: 0.25,
            },
            ..DedicatedFxSettings::default()
        };
        let json = serde_json::to_string(&s).unwrap();
        let back: DedicatedFxSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
        // an older project without the new fields loads with the defaults
        let back: DedicatedFxSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(back, DedicatedFxSettings::default());
    }

    #[test]
    fn from_the_chunk_scales_the_panel_values() {
        let fx = rbs::DedicatedFx {
            pcf_enabled: true,
            pcf_pattern: 25,
            pcf_mode: 1,
            pcf_freq: 999,
            pcf_q: 0,
            pcf_amt: 500,
            pcf_dec: 250,
            delay_enabled: true,
            delay_steps: 3,
            delay_triplet: true,
            delay_pan: 500,
            delay_feedback: 420,
            dist_enabled: true,
            dist_amount: 1000,
            dist_shape: 0,
            comp_enabled: true,
            comp_ratio: 500,
            comp_threshold: 250,
        };
        let s = DedicatedFxSettings::from(&fx);
        // the plate's mode 1 is low-pass, the engine's 0 is; the faders scale
        // over 999, the knobs over 1000, the pan is centered at 500
        assert!(s.pcf.enabled && s.delay.enabled && s.dist.enabled && s.comp.enabled);
        assert_eq!(s.pcf.mode, 0);
        assert_eq!(s.pcf.pattern, 25);
        assert!((s.pcf.freq - 1.0).abs() < 1e-9);
        assert_eq!(s.pcf.q, 0.0);
        assert!((s.pcf.amt - 500.0 / 999.0).abs() < 1e-9);
        assert_eq!(s.delay.steps, 3);
        assert!(s.delay.triplet);
        assert_eq!(s.delay.pan, 0.0);
        assert_eq!(s.delay.feedback, 0.42);
        assert_eq!((s.dist.amount, s.dist.shape), (1.0, 0.0));
        assert_eq!((s.comp.ratio, s.comp.threshold), (0.5, 0.25));
        // the plate has no level/damp knobs: the default's wet 0.7 and damp 0.3
        assert_eq!((s.delay.level, s.delay.damp), (0.7, 0.3));
        // a fresh chunk reads as a fresh rack, every effect off
        let fresh = DedicatedFxSettings::from(&rbs::DedicatedFx::default());
        assert!(
            !fresh.pcf.enabled
                && !fresh.delay.enabled
                && !fresh.dist.enabled
                && !fresh.comp.enabled
        );
        assert!(fresh.delay.triplet);
    }

    #[test]
    fn validate_dedicated_dedupes_drops_and_caps() {
        let spec = |owner| DedicatedFxSpec {
            owner,
            settings: DedicatedFxSettings::default(),
        };
        let list = vec![
            spec(DedicatedOwner::Fixed(0)),
            spec(DedicatedOwner::Fixed(0)),
            spec(DedicatedOwner::Fixed(4)),
            spec(DedicatedOwner::Module(0)),
            spec(DedicatedOwner::Module(1)),
        ];
        let out = validate_dedicated(&list);
        assert_eq!(
            out.iter().map(|s| s.owner).collect::<Vec<_>>(),
            [DedicatedOwner::Fixed(0), DedicatedOwner::Module(1)]
        );
        // twelve owners at most (4 fixed + 8 modules): the thirteenth is dropped
        let many: Vec<DedicatedFxSpec> = (1..=13)
            .map(|id| spec(DedicatedOwner::Module(id)))
            .collect();
        assert_eq!(validate_dedicated(&many).len(), 12);
    }
}
