//! The sampler's stereo mix bus, before shared send effects and the master fader.

#[cfg(test)]
mod tests;

use crate::comp::Compressor;
use crate::dist::Distortion;
use crate::frame::{Block, BlockContext, InsertEffect, SongDevice};
use crate::pcf::Pcf;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SamplerBusSettings {
    pub enabled: bool,
    pub gain: f64,
    pub pan: f64,
    pub dist: bool,
    /// The shared PCF and compressor inserts, the mixer rows' routing buttons of the
    /// ONDAMOLER row. The machines route through them inside the channel loop; the bus
    /// mirrors them after it, before the shared delay.
    pub pcf: bool,
    pub comp: bool,
    pub delay: f64,
    pub reverb_send: f64,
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
    ) {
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
