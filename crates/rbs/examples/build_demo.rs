//! Build the Hard Techno MIDI demo song (.rbse) from its song-v1 JSON
//! document (written by tools/midi_to_patterns.py) and the sampler's kit
//! WAVs (~/workspace/samples/kit-inicial-hard-techno/).
//!
//! Usage: `cargo run -p rbs --example build_demo -- demo.json kit-dir out.rbse`
//!
//! The JSON gives the four machines' patterns and the song-mode tracks
//! (one pattern per bar); the sampler gets the 909's patterns in the SMPL
//! chunk, its parameters from the 909's, and the kit's samples on its
//! lanes. The output is verified by parsing it back with `Song::parse`
//! before it is written.

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use rbs::{Smpl, SmplLane, Song, SMPL_LANES, SMPL_PARAMS_LEN, SMPL_PATTERNS_LEN};

/// The sampler's 11 lanes, in the SMPL chunk's order (the 909's columns
/// without the accent column).
const LANES: [&str; SMPL_LANES] = [
    "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
];

fn fail(message: String) -> ExitCode {
    eprintln!("build_demo: {message}");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return fail(format!(
            "usage: {} <demo.json> <kit-dir> <out.rbse>",
            args.first().map(String::as_str).unwrap_or("build_demo")
        ));
    }
    let (json_path, kit_dir, out_path) = (&args[1], &args[2], &args[3]);
    let text = match fs::read_to_string(json_path) {
        Ok(t) => t,
        Err(e) => return fail(format!("{json_path}: cannot read: {e}")),
    };
    let mut song = match rbs::json::song_from_json(&text, &rbs::json::default_song()) {
        Ok(s) => s,
        Err(e) => return fail(format!("{json_path}: {e}")),
    };
    // The sampler's patterns are the 909's, in 909 form (shuffle, length,
    // 16 steps x 12 columns per pattern).
    let mut patterns = [0u8; SMPL_PATTERNS_LEN];
    for (i, p) in song.tr909.patterns.iter().enumerate().take(32) {
        let at = i * 194;
        patterns[at] = p.shuffle;
        patterns[at + 1] = p.length;
        for (s, step) in p.steps.iter().enumerate() {
            patterns[at + 2 + 12 * s..at + 14 + 12 * s].copy_from_slice(step);
        }
    }
    // The sampler's parameters are the 909's (30 controller bytes, then
    // three zero bytes, as the 909's block holds them).
    let mut params = [0u8; SMPL_PARAMS_LEN];
    for (i, v) in song.tr909.params.iter().take(30).enumerate() {
        params[i] = *v;
    }
    let mut lanes: [Option<SmplLane>; SMPL_LANES] = Default::default();
    let mut loaded = 0;
    for (i, lane) in LANES.iter().enumerate() {
        let path = Path::new(kit_dir).join(format!("{lane}.wav"));
        if let Ok(bytes) = fs::read(&path) {
            lanes[i] = Some(SmplLane {
                name: format!("{lane}.wav"),
                format: "wav".to_string(),
                bytes,
            });
            loaded += 1;
        }
    }
    song.smpl = Some(Smpl {
        patterns,
        params,
        lanes,
    });
    let bytes = match song.write() {
        Ok(b) => b,
        Err(e) => return fail(format!("cannot write the song: {e}")),
    };
    // Verify by parsing it back with the repo's reader.
    match Song::parse(&bytes) {
        Ok(back) => match &back.smpl {
            Some(smpl) if smpl.patterns == patterns && smpl.params == params => {}
            Some(_) => return fail("the SMPL chunk did not round-trip".to_string()),
            None => return fail("the written song has no SMPL chunk".to_string()),
        },
        Err(e) => return fail(format!("the written song does not parse: {e}")),
    }
    if let Err(e) = fs::write(out_path, &bytes) {
        return fail(format!("{out_path}: cannot write: {e}"));
    }
    let non_empty_drum = |patterns: &[rbs::PatternDrum]| {
        patterns
            .iter()
            .filter(|p| p.steps.iter().any(|s| s.iter().any(|b| *b != 0)))
            .count()
    };
    let non_empty_303 = |patterns: &[rbs::Pattern303]| {
        patterns
            .iter()
            .filter(|p| p.steps.iter().any(|s| s.rest == 0))
            .count()
    };
    println!(
        "wrote {out_path} ({} bytes): 303-1 {}/32, 303-2 {}/32, 808 {}/32, \
         909 {}/32 patterns, sampler {loaded}/11 lanes",
        bytes.len(),
        non_empty_303(&song.tb303[0].patterns),
        non_empty_303(&song.tb303[1].patterns),
        non_empty_drum(&song.tr808.patterns),
        non_empty_drum(&song.tr909.patterns),
    );
    ExitCode::SUCCESS
}
