//! The sampler's stereo mix bus, before shared send effects and the master fader.

#[cfg(test)]
mod tests;

use super::s3m_fx::{OwnDelay, OwnPcf};
use crate::comp::Compressor;
use crate::dist::Distortion;
use crate::frame::{Block, BlockContext, InsertEffect};
use crate::pcf::Pcf;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SamplerBusSettings {
    pub enabled: bool,
    pub gain: f64,
    pub pan: f64,
    pub dist: bool,
    /// The shared PCF and compressor inserts, the mixer rows' routing buttons of the
    /// 3-M4T1C row. The machines route through them inside the channel loop; the bus
    /// mirrors them after it, before the shared delay.
    pub pcf: bool,
    pub comp: bool,
    pub delay: f64,
    pub reverb_send: f64,
    /// The row's own inserts (the S·PCF and S·DLY plates at the effects column), run on
    /// the bus before the shared routing.
    pub own_pcf: OwnPcfSettings,
    pub own_delay: OwnDelaySettings,
}

/// The row's own PCF (the S·PCF plate): a state-variable filter with an envelope, the
/// knobs of the plate as plain 0..1 values.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct OwnPcfSettings {
    pub enabled: bool,
    /// 0 low-pass, 1 band-pass (the plate shows the low-pass only, for now).
    pub mode: u8,
    /// The cutoff's base, 0..1 (80 Hz..12 kHz, a square law).
    pub freq: f64,
    /// The resonance (the damping's inverse), 0..1.
    pub q: f64,
    /// The envelope's depth in octaves, 0..1 (up to four).
    pub amt: f64,
    /// The envelope's decay, 0..1.
    pub dec: f64,
    /// The pattern step the plate's display shows (the clock comes with the transport
    /// later; the filter runs static until then).
    pub pattern: u8,
}

/// The row's own delay (the S·DLY plate): a feedback delay in sixteenth steps of the
/// transport's tempo, panned stereo. `serde(default)`: projects older than a field load.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct OwnDelaySettings {
    pub enabled: bool,
    /// The length in sixteenth steps, 1..16.
    pub steps: u8,
    /// Triplets (the plate's switch): the steps are triplet eighths, 4/3 of a sixteenth.
    pub triplet: bool,
    /// The echoes' pan, -1..1.
    pub pan: f64,
    /// The feedback, 0..1.
    pub feedback: f64,
    /// The echoes' level (the wet gain), 0..1.
    pub level: f64,
    /// The feedback path's damping (a one-pole lowpass in the loop), 0..1.
    pub damp: f64,
}

impl Default for SamplerBusSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            gain: 1.0,
            pan: 0.0,
            dist: false,
            pcf: false,
            comp: false,
            delay: 0.0,
            reverb_send: 0.0,
            own_pcf: OwnPcfSettings::default(),
            own_delay: OwnDelaySettings::default(),
        }
    }
}

impl SamplerBusSettings {
    pub fn sanitize(&mut self) {
        fn finite(value: f64, default: f64, lo: f64, hi: f64) -> f64 {
            if value.is_finite() {
                value.clamp(lo, hi)
            } else {
                default
            }
        }
        self.gain = finite(self.gain, 1.0, 0.0, 2.0);
        self.pan = finite(self.pan, 0.0, -1.0, 1.0);
        self.delay = finite(self.delay, 0.0, 0.0, 1.0);
        self.reverb_send = finite(self.reverb_send, 0.0, 0.0, 1.0);
        self.own_pcf.freq = finite(self.own_pcf.freq, 0.0, 0.0, 1.0);
        self.own_pcf.q = finite(self.own_pcf.q, 0.0, 0.0, 1.0);
        self.own_pcf.amt = finite(self.own_pcf.amt, 0.0, 0.0, 1.0);
        self.own_pcf.dec = finite(self.own_pcf.dec, 0.0, 0.0, 1.0);
        self.own_delay.steps = self.own_delay.steps.clamp(0, 16);
        self.own_delay.pan = finite(self.own_delay.pan, 0.0, -1.0, 1.0);
        self.own_delay.feedback = finite(self.own_delay.feedback, 0.0, 0.0, 1.0);
        self.own_delay.level = finite(self.own_delay.level, 0.8, 0.0, 1.0);
        self.own_delay.damp = finite(self.own_delay.damp, 0.3, 0.0, 1.0);
    }
}

/// The shared inserts the bus may route through, as the frame passes them.
pub struct Effects<'a> {
    pub dist: (&'a dyn InsertEffect, &'a BlockContext<'a>),
    pub pcf: (&'a dyn InsertEffect, &'a BlockContext<'a>),
    pub comp: (&'a dyn InsertEffect, &'a BlockContext<'a>),
}

pub(super) struct Bus {
    pub dry: [[f64; 64]; 2],
    pub reverb: [[f64; 64]; 2],
    gain: f64,
    pan: f64,
    delay: f64,
    reverb_send: f64,
    peak: [f64; 2],
    // Independent stereo state; only control values are shared with the legacy inserts.
    distortion: [Distortion; 2],
    pcf: [Pcf; 2],
    comp: [Compressor; 2],
    own_pcf: OwnPcf,
    own_delay: OwnDelay,
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            dry: [[0.0; 64]; 2],
            reverb: [[0.0; 64]; 2],
            gain: 1.0,
            pan: 0.0,
            delay: 0.0,
            reverb_send: 0.0,
            peak: [0.0; 2],
            distortion: std::array::from_fn(|_| Distortion::new()),
            pcf: std::array::from_fn(|_| Pcf::new()),
            comp: std::array::from_fn(|_| Compressor::new()),
            own_pcf: OwnPcf::default(),
            own_delay: OwnDelay::default(),
        }
    }
}

impl Bus {
    pub fn clear(&mut self) {
        self.dry = [[0.0; 64]; 2];
        self.reverb = [[0.0; 64]; 2];
    }

    pub fn route(
        &mut self,
        settings: SamplerBusSettings,
        effects: Option<Effects<'_>>,
        legacy_delay: &mut Block,
        space: &mut [[f64; 64]; 2],
        frames_per_step: f64,
    ) {
        // The row's own inserts first (the S·PCF and S·DLY plates): they belong to the row
        // alone, so they run before the shared routing, whether the machines' inserts are
        // on or not.
        self.own_pcf.process(&mut self.dry, &settings.own_pcf);
        self.own_delay
            .process(&mut self.dry, &settings.own_delay, frames_per_step);
        if let Some(effects) = effects {
            // The inserts run in the mixer rows' order (dist, PCF, compressor). Each mirror
            // copies the shared insert's parameter block (its set_param ignores the meter
            // bytes), and both stereo sides advance even when silent, keeping the state
            // aligned. The shared inserts themselves never advance here, so the machines'
            // rendering and their meters are untouched.
            if settings.dist && effects.dist.0.live().first().is_some_and(|&on| on != 0) {
                for (channel, distortion) in self.dry.iter_mut().zip(&mut self.distortion) {
                    Self::mirror(effects.dist.0, distortion, channel, effects.dist.1);
                }
            }
            if settings.pcf && effects.pcf.0.live().first().is_some_and(|&on| on != 0) {
                for (channel, pcf) in self.dry.iter_mut().zip(&mut self.pcf) {
                    Self::mirror(effects.pcf.0, pcf, channel, effects.pcf.1);
                }
            }
            if settings.comp && effects.comp.0.live().first().is_some_and(|&on| on != 0) {
                for (channel, comp) in self.dry.iter_mut().zip(&mut self.comp) {
                    Self::mirror(effects.comp.0, comp, channel, effects.comp.1);
                }
            }
        }
        // Match the machines: insert first, then fader/pan and post-fader sends.
        for j in 0..64 {
            let target = if settings.enabled { settings.gain } else { 0.0 };
            super::smooth(&mut self.gain, target, 0.004);
            super::smooth(&mut self.pan, settings.pan, 0.004);
            let gains = [
                self.gain * (1.0 - self.pan).min(1.0),
                self.gain * (1.0 + self.pan).min(1.0),
            ];
            for (c, gain) in gains.into_iter().enumerate() {
                if gain != 1.0 {
                    self.dry[c][j] *= gain;
                    self.reverb[c][j] *= gain;
                }
            }
        }
        self.peak = self.peak.map(|v| v * 0.995);
        for (j, delay) in legacy_delay.iter_mut().enumerate() {
            super::smooth(&mut self.delay, settings.delay, 0.004);
            super::smooth(&mut self.reverb_send, settings.reverb_send, 0.004);
            let sent = (self.dry[0][j] + self.dry[1][j]) * 0.5 * self.delay;
            if sent != 0.0 {
                *delay = (f64::from(*delay) + sent) as f32;
            }
            for (c, space) in space.iter_mut().enumerate() {
                let dry = self.dry[c][j];
                self.peak[c] = self.peak[c].max(dry.abs());
                let reverb = self.reverb[c][j] + dry * self.reverb_send;
                if reverb != 0.0 {
                    space[j] += reverb;
                }
            }
        }
    }

    /// One mirrored insert on one side of the dry bus: copy the shared insert's parameter
    /// block, process a mono copy of the channel, and keep the result only when the channel
    /// had audio (the mirrors of a silent side stay silent without losing their state).
    /// A mirror advances once per block per side; the original's shared instance advances
    /// once per routed channel per block, so with two channels the mirrors run counter-driven
    /// updates (the Distortion's gain smoothing) at half the original's rate.
    fn mirror(
        effect: &dyn InsertEffect,
        mirror: &mut dyn InsertEffect,
        channel: &mut [f64; 64],
        ctx: &BlockContext<'_>,
    ) {
        for (controller, &value) in effect.live().iter().enumerate() {
            mirror.set_param(controller as u8, value);
        }
        let input = channel.iter().any(|&v| v != 0.0);
        let mut mono: Block = std::array::from_fn(|j| channel[j] as f32);
        mirror.process(&mut mono, ctx);
        for (output, sample) in channel.iter_mut().zip(mono) {
            *output = if input { f64::from(sample) } else { 0.0 };
        }
    }

    pub fn meter(&self) -> [u8; 2] {
        self.peak.map(|v| (v.clamp(0.0, 1.0) * 127.0).round() as u8)
    }
}
