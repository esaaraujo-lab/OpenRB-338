//! The pattern editor's MIDI files: the Purgatory fixtures (the 13 synth-loop MIDIs of
//! the Elton's Hard Techno library) and synthetic files built by the writer.

use rbs::midi::{
    Device, PartKind, detect_key_mode, drums_to_machine, export_pattern, import,
    key_sig_of, melodic_to_303, notes_of, parse, parts_of, pattern_303_to_notes,
    velocity_band_909, write_smf, ExportControls, Mode, Note,
};
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("midi")
        .join(name);
    std::fs::read(p).unwrap()
}

fn purgatory(n: u8) -> Vec<u8> {
    let names = [
        "VS_Purgatory_Synth_MIDI_1_FPhrygian.mid",
        "VS_Purgatory_Synth_MIDI_2_D#.mid",
        "VS_Purgatory_Synth_MIDI_3_D#Phrygian.mid",
        "VS_Purgatory_Synth_MIDI_4_F#minor.mid",
        "VS_Purgatory_Synth_MIDI_5_E.mid",
        "VS_Purgatory_Synth_MIDI_6_AMajor.mid",
        "VS_Purgatory_Synth_MIDI_7_Aminor.mid",
        "VS_Purgatory_Synth_MIDI_8_A#minor.mid",
        "VS_Purgatory_Synth_MIDI_9_E.mid",
        "VS_Purgatory_Synth_MIDI_10_Fminor.mid",
        "VS_Purgatory_Synth_MIDI_11_160BPM_E.mid",
        "VS_Purgatory_Synth_MIDI_12_160BPM_D#Phrygian.mid",
        "VS_Purgatory_Synth_MIDI_13_160BPM_D#minor.mid",
    ];
    fixture(names[(n - 1) as usize])
}

#[test]
fn purgatory_files_parse() {
    for n in 1..=13 {
        let bytes = purgatory(n);
        let smf = parse(&bytes).unwrap();
        assert_eq!(smf.format, 0, "file {n}");
        assert_eq!(smf.ppq, 96, "file {n}");
        assert_eq!(smf.tracks.len(), 1, "file {n}");
        let notes = notes_of(&smf.tracks[0]);
        assert!(!notes.is_empty(), "file {n} has notes");
    }
}

#[test]
fn purgatory_modes_match_their_names() {
    // The file name carries the mode; the notes must agree with it. File 13 has only
    // two pitch classes, so its mode is ambiguous from the notes alone (D# major and
    // D# minor both fit perfectly) — the tonic and the fit are asserted, not the mode.
    let cases = [(1, 5, Mode::Phrygian), (12, 3, Mode::Phrygian)];
    for (n, tonic, mode) in cases {
        let smf = parse(&purgatory(n)).unwrap();
        let notes: Vec<Note> = smf
            .tracks
            .iter()
            .flat_map(|t| notes_of(t))
            .collect();
        let key = detect_key_mode(&smf, &notes);
        assert_eq!(key.tonic, tonic, "file {n} tonic");
        assert_eq!(key.mode, mode, "file {n} mode");
        assert!((key.fit - 1.0).abs() < f32::EPSILON, "file {n} fit");
        assert!(!key.from_meta, "file {n} has no key signature");
    }
    let smf = parse(&purgatory(13)).unwrap();
    let notes: Vec<Note> = smf
        .tracks
        .iter()
        .flat_map(|t| notes_of(t))
        .collect();
    let key = detect_key_mode(&smf, &notes);
    assert_eq!(key.tonic, 3, "file 13 tonic");
    assert!((key.fit - 1.0).abs() < f32::EPSILON, "file 13 fit");
}

#[test]
fn purgatory_file_4_is_phrygian_by_its_notes() {
    // The name says F# minor, but the notes hold a G natural: the histogram says F#
    // Phrygian, and the inference follows the notes, not the name.
    let smf = parse(&purgatory(4)).unwrap();
    let notes: Vec<Note> = smf
        .tracks
        .iter()
        .flat_map(|t| notes_of(t))
        .collect();
    let key = detect_key_mode(&smf, &notes);
    assert_eq!(key.tonic, 6);
    assert_eq!(key.mode, Mode::Phrygian);
    assert!((key.fit - 1.0).abs() < f32::EPSILON);
}

#[test]
fn purgatory_parts_classify() {
    let cases = [
        (3, PartKind::Bass),
        (5, PartKind::Bass),
        (6, PartKind::Pad),
        (11, PartKind::Scratch),
        (13, PartKind::Lead),
    ];
    for (n, kind) in cases {
        let smf = parse(&purgatory(n)).unwrap();
        let parts = parts_of(&smf);
        assert_eq!(parts.len(), 1, "file {n} has one part");
        assert_eq!(parts[0].kind, kind, "file {n} class");
    }
}

#[test]
fn smart_import_places_a_melody_on_303_1() {
    let bytes = purgatory(12);
    let r = import(&bytes, "VS_Purgatory_Synth_MIDI_12_160BPM_D#Phrygian.mid", 0).unwrap();
    assert_eq!(r.key_mode.tonic, 3);
    assert_eq!(r.key_mode.mode, Mode::Phrygian);
    assert!((r.bpm - 160.0).abs() < 0.1, "BPM from the file name");
    assert_eq!(r.parts.len(), 1);
    assert_eq!(r.parts[0].device, Device::Tb3031);
    assert_eq!(r.parts[0].first_pattern, 0);
    assert_eq!(r.parts[0].bars, 4);
    assert!(r.dropped.is_empty());
    assert_eq!(r.writes.len(), 4);
    assert!(r.writes.iter().all(|w| w.device == Device::Tb3031));
    // The patterns keep the loop's pitches: every exported note is inside the 303's
    // MIDI range (24..60), and the mode survives where the notes fit.
    let keys: Vec<u8> = r
        .writes
        .iter()
        .flat_map(|w| {
            let notes = pattern_303_to_notes(&w.bytes, &ExportControls::default());
            notes.into_iter().map(|n| n.key)
        })
        .collect();
    assert!(!keys.is_empty());
    for key in keys {
        assert!((24..=60).contains(&key), "key {key} is in the 303's range");
    }
}

#[test]
fn smart_import_splits_drums_to_the_three_drum_machines() {
    // A channel-10 file: BD, SD and CH on three steps of one bar.
    let notes = vec![
        Note {
            start: 0,
            end: 48,
            key: 36,
            velocity: 127,
            channel: 9,
        },
        Note {
            start: 192,
            end: 240,
            key: 38,
            velocity: 80,
            channel: 9,
        },
        Note {
            start: 384,
            end: 432,
            key: 42,
            velocity: 100,
            channel: 9,
        },
    ];
    let bytes = write_smf(9, "drums", &notes, 768);
    let r = import(&bytes, "drums.mid", 0).unwrap();
    assert_eq!(r.parts.len(), 1);
    assert_eq!(r.parts[0].kind, PartKind::Drums);
    // One bar on the 808, the 909 and the sampler, at the same slot.
    assert_eq!(r.writes.len(), 3);
    let devs: Vec<Device> = r.writes.iter().map(|w| w.device).collect();
    assert!(devs.contains(&Device::Tr808));
    assert!(devs.contains(&Device::Tr909));
    assert!(devs.contains(&Device::Sampler));
    assert!(r.writes.iter().all(|w| w.pattern == 0));
    // The 808's pattern holds the three hits (BD, SD, CH) with the AC on the CH step.
    let w808 = r
        .writes
        .iter()
        .find(|w| w.device == Device::Tr808)
        .unwrap();
    assert_eq!(w808.bytes[2 + 12 * 0 + 1], 1);
    assert_eq!(w808.bytes[2 + 12 * 4 + 2], 1);
    assert_eq!(w808.bytes[2 + 12 * 8 + 11], 1);
    assert_eq!(w808.bytes[2 + 12 * 8], 1);
    // The 909's BD at velocity 127 is high + AC (value 2, AC 2).
    let w909 = r
        .writes
        .iter()
        .find(|w| w.device == Device::Tr909)
        .unwrap();
    assert_eq!(w909.bytes[2 + 12 * 0 + 1], 2);
    assert_eq!(w909.bytes[2 + 12 * 0], 2);
}

#[test]
fn unclassifiable_goes_melodic_on_303_1_and_is_flagged() {
    // Two short mid-range notes, no strong signal: a melody, flagged uncertain.
    let notes = vec![
        Note {
            start: 0,
            end: 12,
            key: 55,
            velocity: 90,
            channel: 0,
        },
        Note {
            start: 96,
            end: 108,
            key: 57,
            velocity: 90,
            channel: 0,
        },
    ];
    let bytes = write_smf(0, "vague", &notes, 192);
    let r = import(&bytes, "vague.mid", 0).unwrap();
    assert_eq!(r.parts.len(), 1);
    assert_eq!(r.parts[0].kind, PartKind::Melody);
    assert!(!r.parts[0].certain);
    assert_eq!(r.parts[0].device, Device::Tb3031);
}

#[test]
fn velocity_bands_match_the_engine_table() {
    // The 909's bands (`docs/midi.md` 5.5): the flam slice at the bottom of each band.
    assert_eq!(velocity_band_909(1), (3, 0));
    assert_eq!(velocity_band_909(7), (3, 0));
    assert_eq!(velocity_band_909(8), (1, 0));
    assert_eq!(velocity_band_909(47), (1, 0));
    assert_eq!(velocity_band_909(48), (4, 0));
    assert_eq!(velocity_band_909(55), (4, 0));
    assert_eq!(velocity_band_909(56), (2, 0));
    assert_eq!(velocity_band_909(95), (2, 0));
    assert_eq!(velocity_band_909(96), (3, 2));
    assert_eq!(velocity_band_909(99), (3, 2));
    assert_eq!(velocity_band_909(100), (1, 2));
    assert_eq!(velocity_band_909(111), (1, 2));
    assert_eq!(velocity_band_909(112), (4, 2));
    assert_eq!(velocity_band_909(115), (4, 2));
    assert_eq!(velocity_band_909(127), (2, 2));
}

#[test]
fn melodic_conversion_quantizes_and_slides() {
    // Two overlapping notes a step apart at 96 PPQ (24 ticks a step): the first step
    // slides into the second.
    let notes = vec![
        Note {
            start: 0,
            end: 48,
            key: 60,
            velocity: 127,
            channel: 0,
        },
        Note {
            start: 24,
            end: 72,
            key: 64,
            velocity: 80,
            channel: 0,
        },
    ];
    let (pats, clamped) = melodic_to_303(&notes, 96, 4, 4);
    assert_eq!(clamped, 0);
    assert_eq!(pats.len(), 1);
    let p = &pats[0];
    assert_eq!(p[1], 16);
    // C4 (60) is 24 semitones above C2; E4 (64) is 28, so the part shifts one octave
    // down: C4 lands on note 12, E4 on note 4 with Up.
    assert_eq!(p[2], 12);
    assert_eq!(p[2 + 3], 0);
    assert_eq!(p[2 + 2], 1);
    assert_eq!(p[2 + 1], 1);
    // E4 (64) on step 1, no accent.
    assert_eq!(p[2 + 6], 4);
    assert_eq!(p[2 + 6 + 3], 1);
    assert_eq!(p[2 + 6 + 2], 0);
    // The rest steps rest with the previous note.
    assert_eq!(p[2 + 12 + 5], 1);
}

#[test]
fn drum_conversion_maps_the_gm_notes() {
    let notes = vec![
        Note {
            start: 0,
            end: 24,
            key: 36,
            velocity: 90,
            channel: 9,
        },
        Note {
            start: 24,
            end: 48,
            key: 49,
            velocity: 90,
            channel: 9,
        },
    ];
    let p808 = drums_to_machine(&notes, 96, 4, 4, false);
    assert_eq!(p808.len(), 1);
    assert_eq!(p808[0][2 + 12 * 0 + 1], 1);
    assert_eq!(p808[0][2 + 12 * 1 + 9], 1);
    let p909 = drums_to_machine(&notes, 96, 4, 4, true);
    assert_eq!(p909[0][2 + 12 * 0 + 1], 2);
    assert_eq!(p909[0][2 + 12 * 1 + 10], 2);
}

#[test]
fn smf_write_parse_round_trip() {
    let notes = vec![
        Note {
            start: 0,
            end: 96,
            key: 60,
            velocity: 100,
            channel: 0,
        },
        Note {
            start: 96,
            end: 192,
            key: 64,
            velocity: 80,
            channel: 0,
        },
    ];
    let bytes = write_smf(0, "round trip", &notes, 192);
    let smf = parse(&bytes).unwrap();
    assert_eq!(smf.ppq, 192);
    assert_eq!(smf.tracks.len(), 1);
    assert_eq!(smf.tracks[0].name, "round trip");
    let back = notes_of(&smf.tracks[0]);
    assert_eq!(back, notes);
}

#[test]
fn export_round_trip_keeps_the_steps() {
    // A 303 pattern exported and re-imported keeps its steps' pitches and accents.
    let notes = vec![
        Note {
            start: 0,
            end: 48,
            key: 48,
            velocity: 127,
            channel: 0,
        },
        Note {
            start: 48,
            end: 96,
            key: 51,
            velocity: 80,
            channel: 0,
        },
    ];
    let (pats, _) = melodic_to_303(&notes, 96, 4, 4);
    let bytes = export_pattern(
        Device::Tb3031,
        &pats[0],
        "303-1 A1",
        &ExportControls::default(),
    );
    let smf = parse(&bytes).unwrap();
    let back = notes_of(&smf.tracks[0]);
    assert_eq!(back.len(), 2);
    assert_eq!(back[0].key, 48);
    assert_eq!(back[0].velocity, 127);
    assert_eq!(back[1].key, 51);
    assert_eq!(back[1].velocity, 80);
}

#[test]
fn debug_file4_notes() {
    let smf = parse(&purgatory(4)).unwrap();
    let notes: Vec<Note> = smf
        .tracks
        .iter()
        .flat_map(|t| notes_of(t))
        .collect();
    let mut keys: Vec<u8> = notes.iter().map(|n| n.key).collect();
    keys.sort_unstable();
    eprintln!("file4 notes={} keys={:?}", notes.len(), keys);
    let smf12 = parse(&purgatory(12)).unwrap();
    let notes12: Vec<Note> = smf12
        .tracks
        .iter()
        .flat_map(|t| notes_of(t))
        .collect();
    let mut keys12: Vec<u8> = notes12.iter().map(|n| n.key).collect();
    keys12.sort_unstable();
    eprintln!("file12 notes={} keys={:?}", notes12.len(), keys12);
    let parts12 = parts_of(&smf12);
    for p in &parts12 {
        eprintln!("file12 part {:?} notes={}", p.kind, p.notes.len());
    }
}

#[test]
fn debug_detect4() {
    let smf = parse(&purgatory(4)).unwrap();
    eprintln!("key_sig file4: {:?}", key_sig_of(&smf));
    let notes: Vec<Note> = smf
        .tracks
        .iter()
        .flat_map(|t| notes_of(t))
        .collect();
    let key = detect_key_mode(&smf, &notes);
    eprintln!("detect file4: tonic={} mode={:?} fit={}", key.tonic, key.mode, key.fit);
    let smf12 = parse(&purgatory(12)).unwrap();
    eprintln!("key_sig file12: {:?}", key_sig_of(&smf12));
    let r = import(
        &purgatory(12),
        "VS_Purgatory_Synth_MIDI_12_160BPM_D#Phrygian.mid",
        0,
    )
    .unwrap();
    eprintln!(
        "import12: tonic={} mode={:?} fit={} parts={:?}",
        r.key_mode.tonic,
        r.key_mode.mode,
        r.key_mode.fit,
        r.parts
            .iter()
            .map(|p| (p.kind, p.device, p.bars))
            .collect::<Vec<_>>()
    );
}
