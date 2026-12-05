//! The `.rbsx` song: an RBS 4.2 song (`.rbs`) with one more chunk, `OGEN`, that keeps the
//! ORB-338X fork's GENERATE menu settings and more (its `rbsx.rs`, read-only reference
//! in `~/workspace/src/ORB-338X`): each 303's scale and key note, the buttons chosen in
//! GENERATE, ALTER and SHIFT, which rows are green, the LFOs, the sub-oscillators, the
//! master's limiter, the effects slots, the mixer SOLO/MUTE, the drum machines' FLIP
//! faces, kits, step_own and the automation lanes.
//!
//! The Reborn owns the GENERATE subset, the LFOs and the mixer SOLO so far (the
//! `RGEN` chunk, `rgen.rs`); the rest rides in [`Ogen::extra`] as the file's own
//! lines, verbatim, so a song the ORB-338X wrote opens here, saves as `.rbsx` and
//! reopens there with those settings intact. The chunk sits directly under `RB40`, after the song's
//! own chunks, where `rbs` keeps any chunk it does not know; it is taken out of the song when it is
//! read, whatever the file's name, and written only into an `.rbsx`: an `.rbs` the app saves
//! stays without it (its GENERATE settings ride in `RGEN` instead).
//!
//! The chunk's body is text, one `name=value` per line under a first line naming the
//! format and its version, so a later version can add settings and still read this
//! one's. Names it does not know are skipped. An older file (version 1) keeps its
//! header and its lines as read: the v1→v2 migration (`move_comp_to_channels` in the
//! ORB) moves state the Reborn does not own yet, so the ORB does it when it reads the
//! file back.

use std::path::Path;

use crate::rgen::GenState;

/// The chunk's tag.
pub const TAG: [u8; 4] = *b"OGEN";
/// The file extension of a song with the ORB-338X settings.
pub const EXTENSION: &str = "rbsx";
/// The version written for a song that had no `OGEN` chunk.
pub const VERSION: u32 = 2;

/// The first line of a chunk's body for `version`.
fn header(version: u32) -> String {
    format!("ORB-338X GENERATE {version}")
}

/// Whether `path` names an `.rbsx` song (any case).
pub fn is_rbsx(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

/// The `.rbsx` settings the Reborn does not own yet: the chunk's version and its lines
/// other than the GENERATE subset's, in file order, verbatim (sub, limit, the
/// effects slots, MUTE, FLIP, lanes...). A chunk with only these lines and no
/// GENERATE choice still round-trips.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ogen {
    pub version: u32,
    pub extra: Vec<String>,
}

/// Whether `key` is one of the GENERATE subset's lines (`rgen::encode`'s): the
/// menu's choices and the LFOs and mixer SOLO it owns too.
fn is_gen_key(key: &str) -> bool {
    for n in [1, 2] {
        for tail in [
            "scale",
            "key",
            "random",
            "alter",
            "move",
            "random.done",
            "alter.done",
            "move.done",
            "generated",
        ] {
            if key == format!("baze{n}.{tail}") {
                return true;
            }
        }
        for name in crate::model::LFO_PARAMS {
            for tail in ["lfo", "amount", "sync", "shape"] {
                if key == format!("baze{n}.{name}.{tail}") {
                    return true;
                }
            }
        }
    }
    for c in 1..=5 {
        if key == format!("mixer{c}.solo") {
            return true;
        }
    }
    // the drum machines' FLIP faces: FLIP, each sound's PAN and effects lamps,
    // each sound's SOLO and MUTE — owned here, the kit line stays the ORB fork's
    for dev in ["tr808", "tr909"] {
        for tail in ["flip", "pan", "lamps", "solo", "mute"] {
            if key == format!("{dev}.{tail}") {
                return true;
            }
        }
    }
    false
}

/// The settings of a chunk's body: the GENERATE subset and the rest of its lines;
/// `None` when it is not this format (bad header, version below 1, not UTF-8).
pub fn decode(body: &[u8]) -> Option<(GenState, Ogen)> {
    let text = std::str::from_utf8(body).ok()?;
    let mut lines = text.lines();
    let header = lines.next()?.trim();
    let version: u32 = header.strip_prefix("ORB-338X GENERATE ")?.parse().ok()?;
    if version < 1 {
        return None;
    }
    // `rgen::decode` reads the GENERATE lines and skips the rest (the header line has
    // no `=` and is skipped too).
    let gen_state = crate::rgen::decode(body);
    let extra = text
        .lines()
        .skip(1)
        .filter(|l| {
            l.split_once('=')
                .is_some_and(|(k, _)| !is_gen_key(k.trim()))
        })
        .map(str::to_string)
        .collect();
    Some((gen_state, Ogen { version, extra }))
}

/// The chunk's body for `state` and the lines `ogen` kept (`None`: a song that had no
/// chunk). The header carries the version the file had, or [`VERSION`].
pub fn encode(state: &GenState, ogen: Option<&Ogen>) -> Vec<u8> {
    let version = ogen.map_or(VERSION, |o| o.version);
    let mut lines = vec![header(version)];
    let gen_lines = String::from_utf8(crate::rgen::encode(state)).expect("rgen lines are text");
    lines.extend(gen_lines.lines().map(str::to_string));
    if let Some(ogen) = ogen {
        lines.extend(ogen.extra.iter().cloned());
    }
    let mut body = lines.join("\n").into_bytes();
    body.push(b'\n');
    // IFF chunks are an even number of bytes
    if body.len() % 2 == 1 {
        body.push(b'\n');
    }
    body
}

/// Takes the `OGEN` chunk out of `song` and reads it: the settings it kept, if it had
/// one. A chunk that is not this format stays where it was, byte for byte.
pub fn split(song: &mut rbs::Song) -> Option<(GenState, Ogen)> {
    let at = song.unknown.iter().position(|u| u.tag == TAG)?;
    let decoded = decode(&song.unknown[at].body)?;
    song.unknown.remove(at);
    song.unknown.retain(|u| u.tag != TAG);
    Some(decoded)
}

/// `song` with `state` (and the lines `ogen` kept) in its `OGEN` chunk, after its own
/// chunks; a state with nothing set and no lines kept adds none.
pub fn attach(song: &mut rbs::Song, state: &GenState, ogen: Option<&Ogen>) {
    song.unknown.retain(|u| u.tag != TAG);
    let has_extra = ogen.is_some_and(|o| !o.extra.is_empty());
    if !state.is_empty() || has_extra {
        song.unknown.push(rbs::Unknown {
            // after everything (the writer clamps it to the end)
            index: usize::MAX,
            tag: TAG,
            body: encode(state, ogen),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::Op;
    use crate::model::{LfoMode, LfoShape};
    use crate::rgen::LfoState;

    fn state() -> GenState {
        let mut s = GenState::default();
        s.scale_keys.set_scale(0, 1); // IONIAN
        s.scale_keys.set_key(0, 0); // C
        s.scale_keys.set_scale(1, 5); // MIXOLYDIAN
        s.scale_keys.set_key(1, 4); // E
        s.sel[Op::Random as usize][0] = [true, false, true, false, true];
        s.done[Op::Random as usize][0] = true;
        s.generated = [true, false];
        // 303 2's cutoff LFO and mixer channel 2's SOLO are owned too (rgen.rs)
        s.lfo[1][0] = LfoState {
            rate: 90,
            amount: 40,
            mode: LfoMode {
                sync: true,
                shape: LfoShape::SampleHold,
            },
        };
        s.solo[1] = true;
        s
    }

    /// Lines the Reborn does not own yet, as the ORB writes them (sub, limiter,
    /// a mixer slot, a drum kit, a lane).
    fn extra() -> Vec<String> {
        [
            "baze1.sub=0",
            "baze1.sub.track=",
            "master.limit=1",
            "master.limit.track=",
            "mixer.slot1=3",
            "mixer.slot1.track=",
            "tr909.kit=PBE2",
            "auto.1.3=0:0:h,384:90:0",
            "auto.1.3.under=0:0",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    #[test]
    fn the_settings_and_the_kept_lines_round_trip() {
        let ogen = Ogen {
            version: 2,
            extra: extra(),
        };
        let body = encode(&state(), Some(&ogen));
        assert_eq!(body.len() % 2, 0, "an even chunk");
        let text = String::from_utf8(body).unwrap();
        assert!(text.starts_with("ORB-338X GENERATE 2\n"));
        assert!(text.contains("baze1.scale=IONIAN\n"));
        assert!(text.contains("baze1.random=DOWN,ACCENT,NOTE\n"));
        assert!(text.contains("baze2.cutoff.lfo=90\n"));
        assert!(text.contains("tr909.kit=PBE2\n"));
        assert_eq!(
            decode(&encode(&state(), Some(&ogen))),
            Some((state(), ogen))
        );
    }

    #[test]
    fn an_older_files_version_and_lines_are_kept() {
        let ogen = Ogen {
            version: 1,
            extra: extra(),
        };
        let body = encode(&state(), Some(&ogen));
        assert!(
            String::from_utf8(body.clone())
                .unwrap()
                .starts_with("ORB-338X GENERATE 1\n")
        );
        assert_eq!(decode(&body), Some((state(), ogen)));
    }

    #[test]
    fn a_chunk_with_only_kept_lines_round_trips() {
        let ogen = Ogen {
            version: 2,
            extra: extra(),
        };
        let body = encode(&GenState::default(), Some(&ogen));
        assert_eq!(
            decode(&body),
            Some((GenState::default(), ogen)),
            "no GENERATE choice, but the chunk is still there"
        );
    }

    #[test]
    fn not_this_format_is_none() {
        assert_eq!(decode(b"ORB-338X GENERATE 0\n"), None);
        assert_eq!(decode(b"ORB-338X GENERATE X\n"), None);
        assert_eq!(decode(b"not a header\nbaze1.scale=IONIAN\n"), None);
        assert_eq!(decode(&[0xff, 0xfe]), None);
        assert_eq!(decode(b""), None);
    }

    #[test]
    fn split_and_attach_round_trip_through_a_song() {
        let ogen = Ogen {
            version: 2,
            extra: extra(),
        };
        let mut song = rbs::Song::empty();
        attach(&mut song, &state(), Some(&ogen));
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, TAG);
        // the chunk rides the write and the parse, after the song's own chunks
        let mut back = rbs::Song::parse(&song.write().unwrap()).unwrap();
        let (gen_state, kept) = split(&mut back).unwrap();
        assert_eq!((gen_state, kept), (state(), ogen));
        assert!(back.unknown.iter().all(|u| u.tag != TAG));
    }

    #[test]
    fn attach_writes_nothing_for_an_empty_state() {
        let mut song = rbs::Song::empty();
        attach(&mut song, &GenState::default(), None);
        assert!(song.unknown.is_empty());
        attach(&mut song, &GenState::default(), Some(&Ogen::default()));
        assert!(song.unknown.is_empty(), "no lines kept either");
    }

    #[test]
    fn split_leaves_a_chunk_that_is_not_this_format_alone() {
        let mut song = rbs::Song::empty();
        song.unknown.push(rbs::Unknown {
            index: usize::MAX,
            tag: TAG,
            body: b"ORB-338X GENERATE 0\n".to_vec(),
        });
        assert_eq!(split(&mut song), None);
        assert_eq!(song.unknown.len(), 1, "kept byte for byte");
    }

    #[test]
    fn is_rbsx_matches_the_extension_only() {
        assert!(is_rbsx(Path::new("song.rbsx")));
        assert!(is_rbsx(Path::new("SONG.RBSX")));
        assert!(!is_rbsx(Path::new("song.rbs")));
        assert!(!is_rbsx(Path::new("song.rbsx.bak")));
        assert!(!is_rbsx(Path::new("song")));
    }
}
