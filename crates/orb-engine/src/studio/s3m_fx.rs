//! The 3-M4T1C row's own insert effects (the S·PCF and S·DLY plates at the effects
//! column): a state-variable filter with an envelope and a feedback delay, on the row's
//! bus before the shared chain. The row is the fork's own, so its FX are too — simple
//! stereo DSP of the studio's own, not the original's device blocks (those stay the
//! machines' shared inserts).

use super::bus::{OwnDelaySettings, OwnPcfSettings};

/// The engine's rate (the original's fixed 44.1 kHz, as everywhere in the frame).
const RATE: f64 = 44_100.0;

/// The row's own PCF: a two-pole state-variable filter per side, the cutoff riding a
/// decaying envelope (the freq/q/amt/dec knobs of the S·PCF plate). One instance, stereo
/// state, on the bus before the shared inserts.
#[derive(Default)]
pub struct OwnPcf {
    lp: [f64; 2],
    bp: [f64; 2],
    env: f64,
    on: bool,
}

impl OwnPcf {
    /// One block of the row's dry bus through the filter. Off leaves the block untouched,
    /// the state reset so an on-switch starts clean.
    pub fn process(&mut self, dry: &mut [[f64; 64]; 2], s: &OwnPcfSettings) {
        if self.on != s.enabled {
            self.on = s.enabled;
            self.lp = [0.0; 2];
            self.bp = [0.0; 2];
            self.env = 0.0;
        }
        if !s.enabled {
            return;
        }
        // the knobs: freq 80 Hz..12 kHz (a square law, as the plates' faders feel), q the
        // damping 0.5..8, amt the envelope's depth in octaves 0..4, dec the decay
        let base = 80.0 + (12_000.0 - 80.0) * s.freq * s.freq;
        let damping = 0.5 + s.q * 7.5;
        let depth = s.amt * 4.0;
        let decay = 0.98 + s.dec * 0.0199;
        let octaves = 2.0f64.powf(depth);
        let [l, r] = dry.each_mut();
        let [lp0, lp1] = &mut self.lp;
        let [bp0, bp1] = &mut self.bp;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            self.env *= decay;
            let fc = (base * (1.0 + (octaves - 1.0) * self.env)).min(RATE * 0.45);
            let f = (core::f64::consts::PI * 2.0 * fc / RATE).clamp(0.0, 1.0);
            let high = *l - *lp0 - damping * *bp0;
            *bp0 += f * high;
            *lp0 += f * *bp0;
            *l = if s.mode == 0 { *lp0 } else { *bp0 };
            let high = *r - *lp1 - damping * *bp1;
            *bp1 += f * high;
            *lp1 += f * *bp1;
            *r = if s.mode == 0 { *lp1 } else { *bp1 };
        }
    }
}

/// The row's own delay: a feedback delay per the S·DLY plate, the length in sixteenth
/// steps of the transport's tempo, panned stereo. The buffer is one allocation at the
/// studio's construction (no-alloc process path).
pub struct OwnDelay {
    buf: Vec<[f64; 2]>,
    write: usize,
    gain: [f64; 2],
    fb: f64,
    /// The feedback path's one-pole lowpass state per side (the damp knob).
    dstate: [f64; 2],
    on: bool,
}

impl Default for OwnDelay {
    fn default() -> Self {
        // two seconds, the longest 16 steps reach (a 60 BPM bar's half at 16 steps is
        // 2 s): the studio's allocation, reused whatever the tempo
        Self {
            buf: vec![[0.0; 2]; (2.0 * RATE) as usize],
            write: 0,
            gain: [0.0; 2],
            fb: 0.0,
            dstate: [0.0; 2],
            on: false,
        }
    }
}

impl OwnDelay {
    /// One block of the row's dry bus through the delay. `frames_per_step` is the
    /// transport's sixteenth in frames (the caller derives it from the tempo).
    pub fn process(
        &mut self,
        dry: &mut [[f64; 64]; 2],
        s: &OwnDelaySettings,
        frames_per_step: f64,
    ) {
        if self.on != s.enabled {
            self.on = s.enabled;
            self.gain = [0.0; 2];
            self.fb = 0.0;
            self.dstate = [0.0; 2];
            if !s.enabled {
                // an off switch clears the tail at once: the plate's lamp went dark
                self.buf.fill([0.0; 2]);
            }
        }
        if !s.enabled {
            return;
        }
        // triplets are 4/3 of a sixteenth: the shared delay's `length` divides by
        // `3*T/100` for triplets against `4*T/100` for sixteenths (`delay.rs`), so the
        // triplet length is the sixteenth length times 4/3
        let step = if s.triplet {
            frames_per_step * 4.0 / 3.0
        } else {
            frames_per_step
        };
        let len = ((step * f64::from(s.steps.max(1))).round() as usize)
            .clamp(64, self.buf.len() - 1);
        let pan = s.pan.clamp(-1.0, 1.0);
        let wet = s.level.clamp(0.0, 1.0);
        // the damp knob: a one-pole lowpass in the feedback path, its coefficient the
        // damping's complement (damp 0 = the loop's full bandwidth)
        let damp_k = (1.0 - s.damp.clamp(0.0, 1.0) * 0.92) / 44.1;
        let targets = [(1.0 - pan).min(1.0) * 0.8, (1.0 + pan).min(1.0) * 0.8];
        let [l, r] = dry.each_mut();
        let [g0, g1] = &mut self.gain;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            super::smooth(&mut self.fb, s.feedback.clamp(0.0, 0.95), 0.002);
            super::smooth(g0, targets[0], 0.002);
            super::smooth(g1, targets[1], 0.002);
            let read = (self.write + self.buf.len() - len) % self.buf.len();
            let (tap_l, tap_r) = (self.buf[read][0], self.buf[read][1]);
            self.dstate[0] += damp_k * (tap_l - self.dstate[0]);
            self.dstate[1] += damp_k * (tap_r - self.dstate[1]);
            self.buf[self.write][0] = *l + self.dstate[0] * self.fb;
            self.buf[self.write][1] = *r + self.dstate[1] * self.fb;
            *l += tap_l * *g0 * wet;
            *r += tap_r * *g1 * wet;
            self.write = (self.write + 1) % self.buf.len();
        }
    }
}

#[cfg(test)]
mod tests;
