//! The GENERATE menu's settings as the `RGEN` chunk (`rbs::Rgen`) keeps them: each 303's
//! scale and key note, the buttons chosen in GENERATE, ALTER and SHIFT, which of those rows
//! are green, and whether GENERATE has run — plus the new-song drum gain
//! (`drum_gain=1`, written only when on). The undo steps stay in the session only.
//!
//! The chunk's body is text, one `name=value` per line (the ORB-338X fork's `rbsx::encode`
//! format, restricted to this subset, with the same `baze{n}` key prefix). The chunk is
//! extensible: later stages add new line keys to the same chunk (FLIP, effects, SOLO/MUTE,
//! settings) without a version change — [`decode`] skips lines it does not know. The
//! version (`Rgen::VERSION`) only changes if the wire format itself changes. A scale or
//! key note that no longer fits is left out.

use crate::generate::Op;
use crate::random::{MOVES, PARAMS};
use crate::scale::{KEYS, SCALES, ScaleKeys};

/// What the GENERATE menu keeps of both synths ([`crate::app::App::gen_state`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GenState {
    pub scale_keys: ScaleKeys,
    /// Indexed by row (`Op`), synth, button.
    pub sel: [[[bool; 5]; 2]; 3],
    /// Indexed by row (`Op`), synth: the row's action is green.
    pub done: [[bool; 2]; 3],
    /// Whether GENERATE has run on each synth (ALTER and SHIFT wait for it).
    pub generated: [bool; 2],
    /// The new-song drum gain: the 808 and 909 play at +5 dB and +3.2 dB. On
    /// for a song created after the gain was added, off for every old song
    /// (a song without the line). Lives in this chunk so a new song without a
    /// GENERATE choice still keeps it (`rgen_of` writes the chunk for it).
    pub drum_gain: bool,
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
    }
    // only when on: an old song's chunk keeps its bytes, and a song without
    // the line loads with the gain off
    if state.drum_gain {
        lines.push("drum_gain=1".to_string());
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
    }
    state.drum_gain = get("drum_gain") == Some("1");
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
    fn the_drum_gain_round_trips_and_keeps_an_empty_state_nonempty() {
        // a new song's state has nothing but the gain on: it still writes the
        // chunk (so the gain survives the save), and a state without the line
        // loads with the gain off
        let s = GenState {
            drum_gain: true,
            ..GenState::default()
        };
        assert!(!s.is_empty());
        let text = String::from_utf8(encode(&s)).unwrap();
        assert!(text.contains("drum_gain=1"), "{text}");
        assert_eq!(decode(&encode(&s)), s);
        assert!(!decode(b"").drum_gain);
        assert!(!decode(&encode(&GenState::default())).drum_gain);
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
}
