//! The GENERATE menu's settings as the `RGEN` chunk (`rbs::Rgen`) keeps them: each 303's
//! scale and key note, the buttons chosen in GENERATE, ALTER and SHIFT, which of those rows
//! are green, whether GENERATE has run, each 303's five knobs' LFOs (RATE, AMOUNT, tempo
//! sync, wave), the MIX columns' SOLO, and the drum machines' FLIP faces (FLIP, each
//! sound's PAN and effects lamps, each sound's SOLO and MUTE). The undo steps stay in the
//! session only.
//!
//! The chunk's body is text, one `name=value` per line (the ORB-338X fork's `rbsx::encode`
//! format, restricted to this subset, with the same `baze{n}` key prefix). The chunk is
//! extensible: later stages add new line keys to the same chunk (FLIP, effects, MUTE,
//! settings) without a version change — [`decode`] skips lines it does not know. The
//! version (`Rgen::VERSION`) only changes if the wire format itself changes. A scale or
//! key note that no longer fits is left out.

use crate::generate::Op;
use crate::model::{LFO_PARAMS, LfoMode, LfoShape};
use crate::random::{MOVES, PARAMS};
use crate::scale::{KEYS, SCALES, ScaleKeys};

/// One knob's LFO: its RATE and AMOUNT knobs and its mode buttons (the ORB-338X
/// fork's `lfo.rs`: rate 64, amount 0 when nothing is set — the fresh panel's knobs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LfoState {
    pub rate: u8,
    pub amount: u8,
    pub mode: LfoMode,
}

impl Default for LfoState {
    fn default() -> Self {
        Self {
            rate: 64,
            amount: 0,
            mode: LfoMode::default(),
        }
    }
}

/// What the GENERATE menu keeps of both synths ([`crate::app::App::gen_state`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenState {
    pub scale_keys: ScaleKeys,
    /// Indexed by row (`Op`), synth, button.
    pub sel: [[[bool; 5]; 2]; 3],
    /// Indexed by row (`Op`), synth: the row's action is green.
    pub done: [[bool; 2]; 3],
    /// Whether GENERATE has run on each synth (ALTER and SHIFT wait for it).
    pub generated: [bool; 2],
    /// Each 303's five knobs' LFOs, indexed by synth then [`LFO_PARAMS`].
    pub lfo: [[LfoState; 5]; 2],
    /// The MIX columns' SOLO, one per mixer channel 1..=5.
    pub solo: [bool; 5],
    /// Whether each drum machine shows its FLIP face (0 the 808, 1 the 909).
    pub flip: [bool; 2],
    /// Each drum machine's sounds' SOLO, by machine then sound 0..=11 (0, the
    /// accent, has no lamp and stays false).
    pub drum_solo: [[bool; 12]; 2],
    /// Each drum machine's sounds' MUTE, by machine then sound.
    pub drum_mute: [[bool; 12]; 2],
    /// Each drum machine's sounds' PAN (0..=127), by machine then sound; 64 is centered.
    pub pan: [[u8; 12]; 2],
    /// Each drum machine's sounds' effects lamps as a bit per slot (0..=15), by
    /// machine then sound; 15 is every slot on.
    pub lamps: [[u8; 12]; 2],
}

impl Default for GenState {
    fn default() -> Self {
        Self {
            scale_keys: Default::default(),
            sel: Default::default(),
            done: Default::default(),
            generated: Default::default(),
            lfo: Default::default(),
            solo: Default::default(),
            flip: Default::default(),
            drum_solo: Default::default(),
            drum_mute: Default::default(),
            pan: [[64; 12]; 2],
            lamps: [[15; 12]; 2],
        }
    }
}

impl GenState {
    /// Whether nothing is set: a song like that needs no chunk.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

fn op_name(op: Op) -> &'static str {
    match op {
        Op::Random => "random",
        Op::Alter => "alter",
        Op::Move => "move",
    }
}

/// The chunk body's text lines for `state`.
pub fn encode(state: &GenState) -> Vec<u8> {
    let mut lines = Vec::new();
    for synth in 0..2 {
        let c = state.scale_keys.get(synth);
        let n = synth + 1;
        lines.push(format!(
            "baze{n}.scale={}",
            c.scale.map_or("", |s| SCALES[s].0)
        ));
        lines.push(format!("baze{n}.key={}", c.key.map_or("", |k| KEYS[k])));
        for op in Op::ALL {
            let names = if op == Op::Move { MOVES } else { PARAMS };
            let on: Vec<&str> = (0..5)
                .filter(|&i| state.sel[op as usize][synth][i])
                .map(|i| names[i])
                .collect();
            lines.push(format!("baze{n}.{}={}", op_name(op), on.join(",")));
            let done = state.done[op as usize][synth] as u8;
            lines.push(format!("baze{n}.{}.done={done}", op_name(op)));
        }
        lines.push(format!(
            "baze{n}.generated={}",
            state.generated[synth] as u8
        ));
        for (param, name) in LFO_PARAMS.iter().enumerate() {
            let l = state.lfo[synth][param];
            lines.push(format!("baze{n}.{name}.lfo={}", l.rate));
            lines.push(format!("baze{n}.{name}.amount={}", l.amount));
            lines.push(format!("baze{n}.{name}.sync={}", l.mode.sync as u8));
            let shape = match l.mode.shape {
                LfoShape::Sine => "sine",
                LfoShape::SampleHold => "sh",
            };
            lines.push(format!("baze{n}.{name}.shape={shape}"));
        }
    }
    for c in 0..5 {
        lines.push(format!("mixer{}.solo={}", c + 1, state.solo[c] as u8));
    }
    // the drum machines' FLIP faces, in the ORB-338X fork's line format: FLIP,
    // 11 pans (0..127) and 11 sounds' effects lamps (bit s the lamp of slot s),
    // each sound's SOLO and MUTE (0 or 1), BD first
    for (k, dev) in ["tr808", "tr909"].into_iter().enumerate() {
        lines.push(format!("{dev}.flip={}", state.flip[k] as u8));
        let pans: Vec<String> = state.pan[k][1..12].iter().map(|p| p.to_string()).collect();
        lines.push(format!("{dev}.pan={}", pans.join(",")));
        let lamps: Vec<String> = state.lamps[k][1..12]
            .iter()
            .map(|l| l.to_string())
            .collect();
        lines.push(format!("{dev}.lamps={}", lamps.join(",")));
        let bits = |b: &[bool; 12]| {
            b[1..12]
                .iter()
                .map(|&b| if b { "1" } else { "0" })
                .collect::<Vec<_>>()
                .join(",")
        };
        lines.push(format!("{dev}.solo={}", bits(&state.drum_solo[k])));
        lines.push(format!("{dev}.mute={}", bits(&state.drum_mute[k])));
    }
    let mut body = lines.join("\n").into_bytes();
    body.push(b'\n');
    body
}

/// The settings of a chunk body's text; a default state when it is not UTF-8.
pub fn decode(body: &[u8]) -> GenState {
    let Ok(text) = std::str::from_utf8(body) else {
        return GenState::default();
    };
    let values: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect();
    let get = |name: &str| values.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
    let mut state = GenState::default();
    // 303 1 first: 303 2 is checked against it
    for synth in 0..2 {
        let n = synth + 1;
        let scale = get(&format!("baze{n}.scale"))
            .and_then(|v| SCALES.iter().position(|(name, _)| *name == v));
        let key = get(&format!("baze{n}.key")).and_then(|v| KEYS.iter().position(|k| *k == v));
        if let Some(s) = scale {
            state.scale_keys.set_scale(synth, s);
            if let Some(k) = key {
                state.scale_keys.set_key(synth, k);
            }
        }
        for op in Op::ALL {
            let names = if op == Op::Move { MOVES } else { PARAMS };
            if let Some(v) = get(&format!("baze{n}.{}", op_name(op))) {
                for item in v.split(',').map(str::trim) {
                    if let Some(i) = names.iter().position(|x| *x == item) {
                        state.sel[op as usize][synth][i] = true;
                        // SHIFT has one button on at most: the first one named
                        if op == Op::Move {
                            break;
                        }
                    }
                }
            }
            state.done[op as usize][synth] =
                get(&format!("baze{n}.{}.done", op_name(op))) == Some("1");
        }
        // a file without it: GENERATE ran if its row was done
        state.generated[synth] = get(&format!("baze{n}.generated")) == Some("1")
            || state.done[Op::Random as usize][synth];
        for (param, name) in LFO_PARAMS.iter().enumerate() {
            let l = &mut state.lfo[synth][param];
            let key = |field: &str| format!("baze{n}.{name}.{field}");
            let num = |field: &str, d: u8| {
                get(&key(field))
                    .and_then(|v| v.parse::<u8>().ok())
                    .map_or(d, |v| v.min(127))
            };
            l.rate = num("lfo", 64);
            l.amount = num("amount", 0);
            l.mode.sync = get(&key("sync")) == Some("1");
            l.mode.shape = match get(&key("shape")) {
                Some("sh") => LfoShape::SampleHold,
                _ => LfoShape::Sine,
            };
        }
    }
    for c in 0..5 {
        state.solo[c] = get(&format!("mixer{}.solo", c + 1)) == Some("1");
    }
    for (k, dev) in ["tr808", "tr909"].into_iter().enumerate() {
        state.flip[k] = get(&format!("{dev}.flip")) == Some("1");
        let nums = |field: &str| {
            get(&format!("{dev}.{field}")).map_or(Vec::new(), |v| {
                v.split(',')
                    .map(str::trim)
                    .map(|n| n.parse::<u8>().ok().unwrap_or(0))
                    .collect()
            })
        };
        for (i, v) in nums("pan").into_iter().enumerate().take(11) {
            state.pan[k][i + 1] = v.min(127);
        }
        for (i, v) in nums("lamps").into_iter().enumerate().take(11) {
            state.lamps[k][i + 1] = v.min(15);
        }
        let bits = |field: &str| {
            get(&format!("{dev}.{field}")).map_or(Vec::new(), |v| {
                v.split(',').map(str::trim).map(|n| n == "1").collect()
            })
        };
        for (i, v) in bits("solo").into_iter().enumerate().take(11) {
            state.drum_solo[k][i + 1] = v;
        }
        for (i, v) in bits("mute").into_iter().enumerate().take(11) {
            state.drum_mute[k][i + 1] = v;
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> GenState {
        let mut s = GenState::default();
        s.scale_keys.set_scale(0, 1); // IONIAN
        s.scale_keys.set_key(0, 0); // C
        s.scale_keys.set_scale(1, 5); // MIXOLYDIAN
        s.scale_keys.set_key(1, 4); // E
        s.sel[Op::Random as usize][0] = [true, false, true, false, true];
        s.sel[Op::Alter as usize][0] = [false, true, false, true, false];
        s.sel[Op::Move as usize][1] = [false, false, true, false, false];
        s.done[Op::Random as usize][0] = true;
        s.done[Op::Move as usize][1] = true;
        s.generated = [true, false];
        s
    }

    #[test]
    fn the_text_round_trips() {
        let s = state();
        let back = decode(&encode(&s));
        assert_eq!(back, s);
    }

    #[test]
    fn an_empty_state_encodes_and_decodes_as_default() {
        let s = GenState::default();
        assert!(s.is_empty());
        assert_eq!(decode(&encode(&s)), s);
    }

    #[test]
    fn unknown_lines_and_bad_names_are_skipped() {
        let mut text = String::from_utf8(encode(&state())).unwrap();
        text.push_str("baze1.scale=NO SUCH SCALE\n");
        text.push_str("baze2.future=1\n");
        text.push_str("not a line at all\n");
        let back = decode(text.as_bytes());
        // the bad scale line is skipped (the earlier good one wins: first match)
        assert_eq!(back.scale_keys.get(0).scale, Some(1));
        assert_eq!(back, state());
    }

    #[test]
    fn a_303_2_choice_that_no_longer_fits_is_left_out() {
        // 303 1 is C major; 303 2 claims F# minor blues, which has notes outside it
        let text = "baze1.scale=IONIAN\nbaze1.key=C\n\
                    baze2.scale=MIN BLUES\nbaze2.key=F#\n";
        let back = decode(text.as_bytes());
        assert_eq!(back.scale_keys.get(0).scale, Some(1));
        assert_eq!(back.scale_keys.get(1), Default::default());
    }

    #[test]
    fn non_utf8_decodes_as_default() {
        assert_eq!(decode(&[0xff, 0xfe]), GenState::default());
    }

    #[test]
    fn the_lfos_and_the_solo_round_trip() {
        let mut state = GenState::default();
        state.lfo[0][0] = LfoState {
            rate: 90,
            amount: 40,
            mode: LfoMode {
                sync: true,
                shape: LfoShape::SampleHold,
            },
        };
        state.lfo[1][4].amount = 127;
        state.solo = [false, true, false, false, false];
        state.flip = [false, true];
        state.drum_solo[1][2] = true;
        state.drum_mute[0][1] = true;
        state.pan[0][1] = 10;
        state.pan[1][11] = 127;
        state.lamps[1][3] = 5;
        let back = decode(&encode(&state));
        assert_eq!(back, state);
        let text = String::from_utf8(encode(&state)).unwrap();
        assert!(text.contains("baze1.cutoff.lfo=90\n"));
        assert!(text.contains("baze1.cutoff.amount=40\n"));
        assert!(text.contains("baze1.cutoff.sync=1\n"));
        assert!(text.contains("baze1.cutoff.shape=sh\n"));
        assert!(text.contains("mixer2.solo=1\n"));
        assert!(text.contains("tr909.flip=1\n"));
        assert!(text.contains("tr808.pan=10,64,64,64,64,64,64,64,64,64,64\n"));
        assert!(text.contains("tr909.pan=64,64,64,64,64,64,64,64,64,64,127\n"));
        assert!(text.contains("tr909.lamps=15,15,5,15,15,15,15,15,15,15,15\n"));
        assert!(text.contains("tr909.solo=0,1,0,0,0,0,0,0,0,0,0\n"));
        assert!(text.contains("tr808.mute=1,0,0,0,0,0,0,0,0,0,0\n"));
    }

    #[test]
    fn a_body_without_lfo_or_solo_lines_decodes_as_the_fresh_panel() {
        // an older chunk (or an ORB file without them): rate 64, amount 0, no
        // sync, sine, no solo — the fresh panel's knobs, so no chunk is written
        // for a song that never touched them; the FLIP faces likewise: FLIP off,
        // pans centered, every lamp on, no drum solo or mute
        let back = decode(b"baze1.scale=IONIAN\nbaze1.key=C\n");
        assert_eq!(back.lfo, GenState::default().lfo);
        assert_eq!(back.solo, [false; 5]);
        assert_eq!(back.flip, [false; 2]);
        assert_eq!(back.pan, [[64; 12]; 2]);
        assert_eq!(back.lamps, [[15; 12]; 2]);
        assert_eq!(back.drum_solo, [[false; 12]; 2]);
        assert_eq!(back.drum_mute, [[false; 12]; 2]);
        assert!(GenState::default().is_empty());
    }
}
