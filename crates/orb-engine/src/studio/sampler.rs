//! Eleven sample lanes on the TR-909's pattern machine: the 3-M4T1C plays one sample per
//! instrument column, with the 909's patterns, accent and flam.
//!
//! The pattern bank and the per-instrument parameters live in the [`super::Settings`] box that
//! travels to the audio thread ([`super::Settings::sampler_patterns`] and
//! [`super::Settings::sampler_params`], in the 909's 33-byte layout); this struct is only the
//! runtime — the waves, the voice pools and the step/flam state. A lane without a sample is
//! silence: it never falls back to synthesis.

use super::audio_file::{Wave, sinc};
use crate::tr909::{
    self, AC, ACCENT, BD, CC, CH, CP, ENABLED, FLAM, HT, LT, MT, OH, PATTERN_LEN, PATTERNS, RC, RS,
    SD,
};
#[cfg(test)]
mod tests;

/// The instrument columns: 11, BD SD LT MT HT RS CP CH OH CC RC, plus the AC column.
pub const LANES: usize = 11;
/// The voice pool of each column (as the old sampler's).
const VOICES: usize = 4;
/// The flam interval's divisor, the 909's (`tr909` keeps the original's constant private).
const FLAM_DIV: i64 = 700_000;

/// The pattern bank: 32 patterns of 194 bytes (shuffle, length, 16 steps x 12 columns).
pub type Patterns = [u8; PATTERNS * PATTERN_LEN];

/// The bank the ctor state starts from: every pattern 16 empty steps.
pub fn default_patterns() -> Box<Patterns> {
    let mut patterns = Box::new([0u8; PATTERNS * PATTERN_LEN]);
    for p in patterns.chunks_mut(PATTERN_LEN) {
        p[1] = 16;
    }
    patterns
}

/// The parameter defaults, the 909's.
pub fn default_params() -> tr909::Params {
    tr909::DEFAULT_PARAMS
}

/// The trim defaults: every lane plays its whole sample (start 0, end the wave's
/// end — `u32::MAX` clamps to the frame count on trigger).
pub fn default_trim() -> [(u32, u32); LANES] {
    [(0, u32::MAX); LANES]
}

/// serde for the pattern bank and the parameter block: serde derives arrays only up to
/// 32 elements, so both ride the wire as a JSON array of bytes, length-checked on load.
pub mod serde_bank {
    use super::Patterns;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(bank: &Patterns, s: S) -> Result<S::Ok, S::Error> {
        bank.as_slice().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Box<Patterns>, D::Error> {
        let v = Vec::<u8>::deserialize(d)?;
        v.try_into().map(Box::new).map_err(|v: Vec<u8>| {
            serde::de::Error::custom(format!("bad pattern bank: {} bytes", v.len()))
        })
    }
}

/// serde for the 33-byte parameter block (see [`serde_bank`]).
pub mod serde_params {
    use crate::tr909::Params;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(params: &Params, s: S) -> Result<S::Ok, S::Error> {
        params.as_slice().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Params, D::Error> {
        let v = Vec::<u8>::deserialize(d)?;
        v.try_into().map_err(|v: Vec<u8>| {
            serde::de::Error::custom(format!("bad param block: {} bytes", v.len()))
        })
    }
}

/// The LEVEL byte of instrument column `col` (1..=11), in the DLL's order: CH and OH share
/// the hi-hat level (byte 20), as in [`tr909::Tr909::trigger`].
pub fn level_byte(col: usize) -> usize {
    match col {
        BD => tr909::BD_LEVEL,
        SD => tr909::SD_LEVEL,
        LT => tr909::LT_LEVEL,
        MT => tr909::MT_LEVEL,
        HT => tr909::HT_LEVEL,
        RS => tr909::RS_LEVEL,
        CP => tr909::CP_LEVEL,
        CH | OH => tr909::HH_LEVEL,
        CC => tr909::CC_LEVEL,
        RC => tr909::RC_LEVEL,
        _ => unreachable!("an instrument column is 1..=11"),
    }
}

/// The TUNE byte of instrument column `col`, if the 909 gives it one (RS, CP, CH and OH have
/// no tune: their samples play at unit pitch).
pub fn tune_byte(col: usize) -> Option<usize> {
    match col {
        BD => Some(tr909::BD_TUNE),
        SD => Some(tr909::SD_TUNE),
        LT => Some(tr909::LT_LEVEL + 1),
        MT => Some(tr909::MT_LEVEL + 1),
        HT => Some(tr909::HT_LEVEL + 1),
        CC => Some(tr909::CC_TUNE),
        RC => Some(tr909::RC_TUNE),
        _ => None,
    }
}

/// The DECAY byte of instrument column `col`, if the 909 gives it one (SD, RS, CP, CC and RC
/// decay at 127 in the original: their samples play whole).
pub fn decay_byte(col: usize) -> Option<usize> {
    match col {
        BD => Some(tr909::BD_DECAY),
        LT => Some(tr909::LT_LEVEL + 2),
        MT => Some(tr909::MT_LEVEL + 2),
        HT => Some(tr909::HT_LEVEL + 2),
        CH => Some(tr909::CH_DECAY),
        OH => Some(tr909::OH_DECAY),
        _ => None,
    }
}

/// LEVEL to gain: the default 100 is unity, quadratic like the 909's level law.
fn level_gain(level: u8) -> f64 {
    let l = f64::from(level) / 100.0;
    l * l
}

/// TUNE to playback rate: 64 is unity, 0 an octave down, 127 nearly an octave up.
fn tune_rate(tune: u8) -> f64 {
    2.0f64.powf((f64::from(tune) - 64.0) / 64.0)
}

/// DECAY to the envelope's time constant in seconds: 127 is the 909's full decay, no decay
/// at all; 0 is 20 ms.
fn decay_factor(decay: u8) -> f64 {
    if decay >= 127 {
        return 1.0;
    }
    let tau = 0.02 + (f64::from(decay) / 127.0).powi(2) * 2.0;
    (-1.0 / (tau * 44100.0)).exp()
}

impl Sampler {
    /// The transport's absolute sixteenth the sampler last hit, `None` when stopped
    /// (the running light's position; the UI's lamps and the bar chase read it).
    pub fn playing_step(&self) -> Option<i64> {
        self.last_step.map(i64::from)
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Lane {
    pub muted: bool,
    pub solo: bool,
    pub pan: f64,
    /// The row's SPACE send (the bus's reverb), 0..1.
    pub send: f64,
}

impl Default for Lane {
    fn default() -> Self {
        Self {
            muted: false,
            solo: false,
            pan: 0.0,
            send: 0.0,
        }
    }
}

impl Lane {
    pub fn sanitize(&mut self) {
        fn finite(x: f64, fallback: f64, lo: f64, hi: f64) -> f64 {
            if x.is_finite() {
                x.clamp(lo, hi)
            } else {
                fallback
            }
        }
        self.pan = finite(self.pan, 0.0, -1.0, 1.0);
        self.send = finite(self.send, 0.0, 0.0, 1.0);
    }
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    position: f64,
    age: usize,
    /// The accent multiplier at the trigger (0.8, 2.0 or 1.5, times the accent).
    gain: f32,
    /// The decay envelope's current multiplier.
    env: f64,
    last: [f64; 2],
    /// The frame the voice stops at (the trim's end, clamped to the wave on trigger);
    /// `f64::MAX` plays to the wave's end.
    end: f64,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            position: 0.0,
            age: 0,
            gain: 0.0,
            env: 0.0,
            last: [0.0; 2],
            end: f64::MAX,
        }
    }
}

pub struct Sampler {
    pub waves: [Option<Box<Wave>>; LANES],
    voices: [[Voice; VOICES]; LANES],
    tails: [[f64; 2]; LANES],
    table: Vec<[f64; 16]>,
    last_step: Option<i32>,
    last_tick: f64,
    playing: bool,
    /// The pending pad auditions: the step the wire carried is ignored, a pad always plays
    /// the whole sample.
    audition: [bool; LANES],
    gains: [[f64; 2]; LANES],
    sends: [f64; LANES],
    /// The Studio's global sidechain duck for this block, 1.0 when it is off.
    duck: [f32; 64],
    duck_mix: f64,
    /// The step's flam, armed by a new step and fired by a later call past its tick.
    flam_pending: bool,
    flam_tick: f64,
    /// The triggers this block fired, (lane, gain), for the tests' equality check against
    /// the 909.
    #[cfg(test)]
    log: Vec<(usize, f32)>,
}

impl Default for Sampler {
    fn default() -> Self {
        let mut table = Vec::with_capacity(49 * 256);
        for pitch in -24..=24 {
            let cutoff = (1.0 / 2.0f64.powf(f64::from(pitch) / 12.0)).min(1.0) * 0.94;
            for phase in 0..256 {
                let mut weights = std::array::from_fn(|tap| {
                    let d = tap as f64 - 7.0 - f64::from(phase) / 256.0;
                    sinc(d * cutoff) * (0.5 + 0.5 * (d * std::f64::consts::PI / 9.0).cos())
                });
                let norm: f64 = weights.iter().sum();
                for w in &mut weights {
                    *w /= norm;
                }
                table.push(weights);
            }
        }
        Self {
            waves: std::array::from_fn(|_| None),
            voices: [[Voice::default(); VOICES]; LANES],
            tails: [[0.0; 2]; LANES],
            table,
            last_step: None,
            last_tick: 0.0,
            playing: false,
            audition: [false; LANES],
            gains: [[0.0; 2]; LANES],
            sends: [0.0; LANES],
            duck: [1.0; 64],
            duck_mix: 0.0,
            flam_pending: false,
            flam_tick: 0.0,
            #[cfg(test)]
            log: Vec::new(),
        }
    }
}

impl Sampler {
    /// The Studio's global sidechain duck for the next blocks (the per-lane sidechain is
    /// gone: the duck applies to the whole row).
    pub fn set_modulation(&mut self, duck: [f32; 64]) {
        self.duck = duck;
    }

    pub fn stop(&mut self) {
        for i in 0..LANES {
            self.cut(i);
        }
        self.last_step = None;
        self.audition = [false; LANES];
        self.playing = false;
        self.flam_pending = false;
    }

    fn cut(&mut self, lane: usize) {
        for voice in &mut self.voices[lane] {
            if voice.active {
                for c in 0..2 {
                    self.tails[lane][c] += voice.last[c];
                }
                voice.active = false;
            }
        }
    }

    pub fn replace(&mut self, lane: usize, wave: Option<Box<Wave>>) -> Option<Box<Wave>> {
        self.cut(lane);
        std::mem::replace(&mut self.waves[lane], wave)
    }

    /// A pad hit on lane `lane`: it plays the lane's trimmed region at once.
    pub fn audition(&mut self, lane: usize, _step: u8) {
        if lane < LANES {
            self.audition[lane] = true;
        }
    }

    /// The row of pattern `pattern` at `step`: the accent, then the columns in descending
    /// order, each at the accent times 0.8 (value 1 or 3) or 2.0 (value 2 or 4); a flam
    /// retriggers the values above 2 at 1.5. The 909's step function, mirrored
    /// (`tr909.rs` slot 1, 0x1002AAC0).
    fn play_row(
        &mut self,
        pattern: &[u8],
        step: i32,
        params: &tr909::Params,
        lanes: &[Lane; LANES],
        trim: &[(u32, u32); LANES],
        flam: bool,
    ) {
        let at = 2 + 12 * step as usize;
        let row: [u8; 12] = std::array::from_fn(|i| pattern.get(at + i).copied().unwrap_or(0));
        // 0x1002ACAF: f32(AC * accent level * 0.03125f + 1.0)
        let accent = (f64::from(row[AC]) * f64::from(params[ACCENT]) * 0.03125 + 1.0) as f32;
        for col in (1..=11).rev() {
            let v = row[col];
            let k = if flam {
                // 0x1002B320: values above 2 retrigger at x1.5
                if v <= 2 {
                    continue;
                }
                1.5
            } else {
                match v {
                    1 | 3 => 0.8,
                    2 | 4 => 2.0,
                    _ => continue,
                }
            };
            self.trigger(col - 1, accent * k as f32, lanes, trim[col - 1]);
        }
    }

    /// The step at tick `now` (`tr909.rs` slot 1, without the song mode, the pattern latch
    /// and the enable latch: the pattern comes from the settings box, which the UI swaps
    /// whole). `shuffled` is the tick after the song's shuffle (`seq::shuffled`): a
    /// pattern with its shuffle flag set steps on it, like the 909's (`tr909.rs` slot 1,
    /// 0x100253D0). `tempo` is the song's BPM*1000, as the step loop passes it to the 909.
    fn step(&mut self, now: f64, shuffled: f64, settings: &super::Settings, tempo: i32) {
        let params = &settings.sampler_params;
        if params[ENABLED] == 0 {
            return;
        }
        let at = usize::from(settings.sampler_pattern) * PATTERN_LEN;
        let pattern = &settings.sampler_patterns[at..at + PATTERN_LEN];
        let len = pattern[1];
        if len == 0 {
            return;
        }
        // The pattern's shuffle flag picks the tick: the shuffled one when set, the raw
        // one when clear — the 909's step function, not the Studio's raw position.
        let t = if pattern[0] != 0 { shuffled } else { now };
        let period = 48.0 * f64::from(len);
        let v = t.rem_euclid(period);
        let step = (v / 48.0).floor() as i32;
        if self.last_step == Some(step) {
            // 0x1002AB87: the same step: only an armed flam whose tick has passed goes on
            if self.flam_pending && t > self.flam_tick {
                self.flam_pending = false;
                self.play_row(
                    pattern,
                    step,
                    params,
                    &settings.lanes,
                    &settings.sampler_trim,
                    true,
                );
            }
            return;
        }
        self.last_step = Some(step);
        // 0x1002ABB0: imul (32 bits), idiv 700000
        let d = i64::from(params[FLAM]) * i64::from(tempo) / FLAM_DIV;
        self.flam_tick = t + d as f64 + 1.0;
        self.flam_pending = true;
        self.play_row(
            pattern,
            step,
            params,
            &settings.lanes,
            &settings.sampler_trim,
            false,
        );
    }

    /// Triggers lane `lane` at the accent multiplier `gain`; a lane without a sample is
    /// silence. A full pool ignores the excess trigger: a one-shot already playing is
    /// never stolen by a later sequencer trigger. The voice starts at the lane's trim
    /// start and stops at its trim end (the end clamped to the wave's frame count, so
    /// a default trim plays the whole sample).
    fn trigger(&mut self, lane: usize, gain: f32, lanes: &[Lane; LANES], trim: (u32, u32)) {
        if self.waves[lane].is_none() {
            return;
        }
        let setting = &lanes[lane];
        let solo = lanes.iter().any(|l| l.solo);
        if setting.muted || (solo && !setting.solo) {
            return;
        }
        let Some(index) = self.voices[lane].iter().position(|v| !v.active) else {
            return;
        };
        let frames = self.waves[lane].as_ref().map_or(0, |w| w.frames.len());
        self.voices[lane][index] = Voice {
            active: true,
            position: f64::from(trim.0),
            gain,
            env: 1.0,
            end: (f64::from(trim.1)).min(frames as f64),
            ..Voice::default()
        };
        #[cfg(test)]
        self.log.push((lane, gain));
    }

    /// tick is the start of the current audio block; `shuffled` is the same position
    /// after the song's shuffle; ticks_per_frame follows the engine tempo.
    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &mut self,
        settings: &super::Settings,
        tick: f64,
        shuffled: f64,
        ticks_per_frame: f64,
        playing: bool,
        output: &mut [[f64; 64]; 2],
        send: &mut [[f64; 64]; 2],
    ) {
        if !playing && self.playing {
            self.stop();
        }
        if playing && (tick < self.last_tick || tick - self.last_tick > 12.0) {
            self.last_step = None;
        }
        let params = &settings.sampler_params;
        let rates: [f64; LANES] = std::array::from_fn(|i| match tune_byte(i + 1) {
            Some(b) => tune_rate(params[b]),
            None => 1.0,
        });
        let decays: [f64; LANES] = std::array::from_fn(|i| match decay_byte(i + 1) {
            Some(b) => decay_factor(params[b]),
            None => 1.0,
        });
        let tempo = ticks_per_frame * 44100.0 * 60.0 / 192.0;
        let tempo_i32 = (tempo * 1000.0) as i32;
        for j in 0..64 {
            let now = tick + j as f64 * ticks_per_frame;
            let shuf = shuffled + j as f64 * ticks_per_frame;
            if playing {
                self.step(now, shuf, settings, tempo_i32);
            }
            for (i, lane) in settings.lanes.iter().enumerate() {
                if self.audition[i] {
                    self.audition[i] = false;
                    self.trigger(i, 1.0, &settings.lanes, settings.sampler_trim[i]);
                }
                let mut sample = self.tails[i];
                for x in &mut self.tails[i] {
                    *x *= 0.9;
                    if x.abs() < 1e-14 {
                        *x = 0.0;
                    }
                }
                if let Some(wave) = &self.waves[i] {
                    let frames = wave.frames.len();
                    let rate = rates[i];
                    let pitch = match tune_byte(i + 1) {
                        Some(b) => ((f64::from(params[b]) - 64.0) / 64.0 * 12.0).round() as i32,
                        None => 0,
                    };
                    let table_index = (pitch + 24).clamp(0, 48) as usize;
                    for voice in &mut self.voices[i] {
                        if frames < 2 || !voice.active {
                            voice.active = false;
                            continue;
                        }
                        if voice.position >= frames as f64 || voice.position >= voice.end {
                            voice.active = false;
                            continue;
                        }
                        let position = voice.position;
                        let center = position.floor() as isize;
                        let phase = ((position - position.floor()) * 256.0) as usize;
                        let value = if rate == 1.0 && position == center as f64 {
                            wave.frames[center as usize].map(f64::from)
                        } else {
                            let weights = &self.table[table_index * 256 + phase.min(255)];
                            let mut value = [0.0; 2];
                            for (tap, &weight) in weights.iter().enumerate() {
                                let index = (center + tap as isize - 7)
                                    .clamp(0, frames as isize - 1)
                                    as usize;
                                for (c, v) in value.iter_mut().enumerate() {
                                    *v += f64::from(wave.frames[index][c]) * weight;
                                }
                            }
                            value
                        };
                        let attack = (voice.age as f64 / 44.1).min(1.0);
                        voice.env *= decays[i];
                        if voice.env < 1e-4 {
                            voice.active = false;
                            continue;
                        }
                        let envelope = attack * voice.env * f64::from(voice.gain);
                        voice.last = value.map(|x| x * envelope);
                        for (x, last) in sample.iter_mut().zip(voice.last) {
                            *x += last;
                        }
                        voice.age += 1;
                        voice.position += rate;
                    }
                }
                let audible = !lane.muted && (!settings.lanes.iter().any(|l| l.solo) || lane.solo);
                let pan = [(1.0 - lane.pan).min(1.0), (1.0 + lane.pan).min(1.0)];
                super::smooth(&mut self.sends[i], lane.send, 0.004);
                // The global sidechain duck, smoothed in so a toggle does not click.
                super::smooth(&mut self.duck_mix, 1.0, 0.01);
                let duck = 1.0 - self.duck_mix * (1.0 - f64::from(self.duck[j]));
                let level = level_gain(params[level_byte(i + 1)]);
                for c in 0..2 {
                    let target = if audible { level * pan[c] } else { 0.0 };
                    super::smooth(&mut self.gains[i][c], target, 0.004);
                    if target == 0.0 && self.gains[i][c].abs() < 1e-10 {
                        self.gains[i][c] = 0.0;
                    }
                    let value = sample[c] * self.gains[i][c] * duck;
                    output[c][j] += value;
                    send[c][j] += value * self.sends[i];
                }
            }
        }
        self.last_tick = tick;
        self.playing = playing;
    }
}
