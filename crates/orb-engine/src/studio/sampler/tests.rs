//! The 3-M4T1C as a 909 of samples: the pattern bank, the accent/flam equality against
//! `Tr909`, the per-instrument params, and the silence of a lane without a sample.

use super::*;
use crate::frame::SongDevice;
use crate::process::ProcessState;
use crate::samples::{COUNT, FIRST_ID, Sample, SampleSet};
use crate::tr909::{DEFAULT_PARAMS, Tr909};
use std::sync::Arc;

/// 120 BPM in the engine's ticks: 192 ticks a quarter, 44100 frames a second.
const TICKS_PER_FRAME: f64 = 120.0 * 192.0 / (60.0 * 44100.0);
/// The tempo the step loop passes to the 909: BPM*1000.
const TEMPO: i32 = 120_000;

fn settings_with(steps: &[[u8; 12]], params: tr909::Params) -> super::super::Settings {
    let mut settings = super::super::Settings {
        sampler_params: params,
        ..Default::default()
    };
    let at = 0;
    for (s, row) in steps.iter().enumerate() {
        settings.sampler_patterns[at + 2 + 12 * s..at + 2 + 12 * s + 12].copy_from_slice(row);
    }
    settings
}

fn setup(steps: &[[u8; 12]]) -> (Sampler, super::super::Settings) {
    setup_params(steps, DEFAULT_PARAMS)
}

fn setup_params(steps: &[[u8; 12]], params: tr909::Params) -> (Sampler, super::super::Settings) {
    let mut sampler = Sampler::default();
    for (i, value) in [
        0.2, -0.1, 0.3, -0.2, 0.1, -0.3, 0.25, -0.15, 0.05, -0.05, 0.4,
    ]
    .into_iter()
    .enumerate()
    {
        sampler.replace(
            i,
            Some(Box::new(Wave {
                frames: vec![[value, -value]; 50000],
            })),
        );
    }
    (sampler, settings_with(steps, params))
}

/// A step with column `c` at value `v` for each `(c, v)`.
fn row(cols: &[(usize, u8)]) -> [u8; 12] {
    let mut r = [0; 12];
    for &(c, v) in cols {
        r[c] = v;
    }
    r
}

fn block(
    sampler: &mut Sampler,
    settings: &super::super::Settings,
    tick: f64,
    playing: bool,
) -> [[f64; 64]; 2] {
    block_shuffled(sampler, settings, tick, tick, playing)
}

/// A block whose shuffled tick differs from its raw tick (a shuffled pattern).
fn block_shuffled(
    sampler: &mut Sampler,
    settings: &super::super::Settings,
    tick: f64,
    shuffled: f64,
    playing: bool,
) -> [[f64; 64]; 2] {
    let mut out = [[0.0; 64]; 2];
    sampler.process(
        settings,
        tick,
        shuffled,
        TICKS_PER_FRAME,
        playing,
        &mut out,
        &mut [[0.0; 64]; 2],
    );
    out
}

/// The 909 with the same pattern 0 and params, for the equality check: a sample set whose
/// resource `id` holds `id - 900` frames, so every voice can trigger (the values do not
/// matter here, only the hits and the gain).
fn device_909(steps: &[[u8; 12]], params: tr909::Params) -> Tr909 {
    let set = Arc::new(SampleSet::from_samples(
        (0..COUNT)
            .map(|i| {
                let id = FIRST_ID as usize + i;
                Sample::from_audio(&vec![id as i16 - 1000; id - 900])
            })
            .collect(),
    ));
    let mut d = Tr909::new(set, ProcessState::new());
    let mut payload = params.to_vec();
    for p in 0..PATTERNS {
        payload.extend([0, 16]);
        for s in 0..16 {
            let st = if p == 0 { steps.get(s).copied() } else { None };
            payload.extend(st.unwrap_or([0; 12]));
        }
    }
    d.data(&payload, false);
    d.relocate(0, 0);
    d.start(0);
    d
}

/// The 909's triggers over `ticks`: (column, gain) per step call that fired, from the hit
/// counts and the gain the step left behind.
fn triggers_909(d: &mut Tr909, ticks: &[i32]) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    let mut before = d.sounding().hits;
    for &t in ticks {
        d.step(t, t, TEMPO);
        let after = d.sounding().hits;
        for (col, (&a, &b)) in after.iter().zip(&before).enumerate() {
            if a > b {
                out.push((col + 1, d.gain));
            }
        }
        before = after;
    }
    out
}

#[test]
fn pattern_steps_trigger_the_right_sample_in_the_right_column() {
    let steps = [
        row(&[(tr909::BD, 1)]),
        row(&[(tr909::SD, 2)]),
        row(&[]),
        row(&[]),
        row(&[]),
        row(&[(tr909::RC, 1)]),
    ];
    let (mut sampler, settings) = setup(&steps);
    // Step 0 is BD: the first block renders lane 0's wave only.
    let out = block(&mut sampler, &settings, 0.0, true);
    assert_eq!(sampler.log, vec![(0, 0.8)]);
    assert!(out[0].iter().any(|&x| x > 0.0));
    assert!(out[1].iter().any(|&x| x < 0.0));
    // Step 1 is SD, step 5 is RC, in descending column order within a step.
    let steps = [
        row(&[(tr909::BD, 1), (tr909::RC, 2)]),
        row(&[(tr909::SD, 1)]),
    ];
    let (mut sampler, settings) = setup(&steps);
    block(&mut sampler, &settings, 0.0, true);
    block(&mut sampler, &settings, 48.0, true);
    assert_eq!(sampler.log, vec![(10, 2.0), (0, 0.8), (1, 0.8)]);
}

#[test]
fn accent_and_flam_match_the_909() {
    // One column per case, so the 909's gain after the step is that trigger's gain.
    for (ac, value, column) in [
        (0, 1, tr909::BD),
        (0, 2, tr909::SD),
        (2, 1, tr909::LT),
        (2, 2, tr909::MT),
        (0, 3, tr909::HT),
        (2, 4, tr909::RS),
        (0, 3, tr909::CP),
        (2, 4, tr909::CH),
    ] {
        let mut params = DEFAULT_PARAMS;
        params[tr909::ACCENT] = 32;
        let steps = [row(&[(AC, ac), (column, value)])];
        let mut d909 = device_909(&steps, params);
        // The step at tick 0, then a call past the flam tick (FLAM 64: 64*120000/700000
        // = 10, +1 = 11), then the next step.
        let expected = triggers_909(&mut d909, &[0, 12, 48]);
        let (mut sampler, settings) = setup_params(&steps, params);
        block(&mut sampler, &settings, 0.0, true);
        for n in 1..=22 {
            block(&mut sampler, &settings, n as f64 * 0.64, true);
        }
        block(&mut sampler, &settings, 48.0, true);
        assert_eq!(
            sampler.log,
            expected
                .iter()
                .map(|&(c, g)| (c - 1, g))
                .collect::<Vec<_>>(),
            "AC {ac} value {value} column {column}: sampler {:?} vs 909 {expected:?}",
            sampler.log
        );
    }
}

#[test]
fn a_lane_without_a_sample_is_silent() {
    let steps = [row(&[
        (tr909::BD, 2),
        (tr909::SD, 2),
        (tr909::LT, 2),
        (tr909::MT, 2),
        (tr909::HT, 2),
        (tr909::RS, 2),
        (tr909::CP, 2),
        (tr909::CH, 2),
        (tr909::OH, 2),
        (tr909::CC, 2),
        (tr909::RC, 2),
    ])];
    let (mut sampler, settings) = setup(&steps);
    for i in 0..LANES {
        if i != 5 {
            sampler.replace(i, None);
        }
    }
    let out = block(&mut sampler, &settings, 0.0, true);
    assert_eq!(sampler.log, vec![(5, 2.0)]);
    // Only lane 5's wave (constant -0.3) sounds, through its LEVEL gain of 1.0.
    assert!(out[0].iter().all(|&x| x <= 0.0));
    assert!(out[1].iter().all(|&x| x >= 0.0));
    assert!(out[0].iter().any(|&x| x < 0.0));
}

#[test]
fn level_tune_and_decay_shape_the_voice() {
    // LEVEL 0 is silence, LEVEL 50 a quarter of LEVEL 100 (the quadratic level law).
    let steps = [row(&[(tr909::BD, 1)])];
    for (level, want) in [(0u8, 0.0), (50, 0.05), (100, 0.2)] {
        let (mut sampler, mut settings) = setup(&steps);
        settings.sampler_params[tr909::BD_LEVEL] = level;
        sampler.replace(
            0,
            Some(Box::new(Wave {
                frames: vec![[0.2; 2]; 200000],
            })),
        );
        sampler.audition(0, 0);
        let mut last = [[0.0; 64]; 2];
        for _ in 0..2000 {
            last = block(&mut sampler, &settings, 0.0, false);
        }
        let mean = last[0].iter().sum::<f64>() / 64.0;
        assert!(
            (mean - want).abs() < 0.005,
            "LEVEL {level}: mean {mean}, want {want}"
        );
    }
    // TUNE 127 is nearly an octave up: the voice runs through the sample almost
    // twice as fast.
    let steps = [row(&[(tr909::BD, 1)])];
    let (mut sampler, mut settings) = setup(&steps);
    settings.sampler_params[tr909::BD_TUNE] = 127;
    sampler.audition(0, 0);
    for _ in 0..400 {
        block(&mut sampler, &settings, 0.0, false);
    }
    assert!(
        sampler.voices[0].iter().all(|v| !v.active),
        "an octave up finishes a 50000-frame sample in 25000 frames"
    );
    let (mut sampler, settings) = setup(&steps);
    sampler.audition(0, 0);
    for _ in 0..400 {
        block(&mut sampler, &settings, 0.0, false);
    }
    assert!(
        sampler.voices[0].iter().any(|v| v.active),
        "at unit pitch the same sample is still playing"
    );
    // DECAY 0 ends the voice within a few hundred frames; DECAY 127 plays whole.
    let (mut sampler, mut settings) = setup(&steps);
    settings.sampler_params[tr909::BD_DECAY] = 0;
    sampler.audition(0, 0);
    for _ in 0..200 {
        block(&mut sampler, &settings, 0.0, false);
    }
    assert!(sampler.voices[0].iter().all(|v| !v.active));
    let (mut sampler, settings) = setup(&steps);
    sampler.audition(0, 0);
    for _ in 0..200 {
        block(&mut sampler, &settings, 0.0, false);
    }
    assert!(sampler.voices[0].iter().any(|v| v.active));
}

#[test]
fn pattern_length_and_the_current_pattern_select_the_steps() {
    let mut settings = super::super::Settings {
        sampler_pattern: 1,
        ..Default::default()
    };
    // Pattern 1, length 4: only steps 0..3 fire, step 5 never does.
    let at = PATTERN_LEN;
    settings.sampler_patterns[at] = 0;
    settings.sampler_patterns[at + 1] = 4;
    settings.sampler_patterns[at + 2 + 12 * 3 + tr909::BD] = 1;
    settings.sampler_patterns[at + 2 + 12 * 5 + tr909::BD] = 1;
    let (mut sampler, _) = setup(&[]);
    block(&mut sampler, &settings, 3.0 * 48.0, true);
    assert_eq!(sampler.log, vec![(0, 0.8)]);
    // The bar wraps: tick 192 is step 0 again, which is empty.
    block(&mut sampler, &settings, 4.0 * 48.0, true);
    assert_eq!(sampler.log.len(), 1, "the wrapped step 0 is empty");
    // Pattern 0 stays empty: switching to it silences the row.
    settings.sampler_pattern = 0;
    sampler.log.clear();
    block(&mut sampler, &settings, 6.0 * 48.0, true);
    assert!(sampler.log.is_empty());
}

#[test]
fn an_audition_plays_the_whole_sample_and_stop_cuts_it() {
    let (mut sampler, settings) = setup(&[]);
    sampler.audition(3, 0);
    let out = block(&mut sampler, &settings, 0.0, false);
    assert_eq!(sampler.log, vec![(3, 1.0)]);
    assert!(out[0].iter().any(|&x| x != 0.0));
    sampler.stop();
    for _ in 0..12 {
        block(&mut sampler, &settings, 0.0, false);
    }
    let out = block(&mut sampler, &settings, 0.0, false);
    assert!(out.iter().flatten().all(|&x| x == 0.0));
}

/// The trim is the lane's played region: the voice starts at the start and stops at
/// the end, and a trim over silence sounds nothing. Lane 0's wave is 0 for frames
/// 0..100, 0.5 for 100..200, 0 after.
#[test]
fn the_trim_plays_only_the_trimmed_region() {
    let wave = |from: usize, to: usize| {
        let mut frames = vec![[0.0f32; 2]; 300];
        for f in &mut frames[from..to] {
            *f = [0.5; 2];
        }
        frames
    };
    for (trim, sounds) in [((0, 100), false), ((100, 200), true), ((200, 300), false)] {
        let (mut sampler, mut settings) = setup(&[]);
        sampler.replace(
            0,
            Some(Box::new(Wave {
                frames: wave(100, 200),
            })),
        );
        settings.sampler_trim[0] = trim;
        sampler.audition(0, 0);
        let out = block(&mut sampler, &settings, 0.0, false);
        assert_eq!(sampler.log, vec![(0, 1.0)]);
        assert_eq!(
            out.iter().flatten().any(|&x| x != 0.0),
            sounds,
            "trim {trim:?}: sounds {sounds}"
        );
    }
    // the default trim plays the whole sample (the 0.5 region sounds)
    let (mut sampler, settings) = setup(&[]);
    sampler.replace(
        0,
        Some(Box::new(Wave {
            frames: wave(100, 200),
        })),
    );
    sampler.audition(0, 0);
    let out = block(&mut sampler, &settings, 0.0, false);
    assert!(out.iter().flatten().any(|&x| x != 0.0));
    // and a voice past the trim's end goes silent: after the (100, 200) region the
    // output decays (the tails) to exactly 0
    let (mut sampler, mut settings) = setup(&[]);
    sampler.replace(
        0,
        Some(Box::new(Wave {
            frames: wave(100, 200),
        })),
    );
    settings.sampler_trim[0] = (100, 200);
    sampler.audition(0, 0);
    let mut silent = false;
    for _ in 0..400 {
        let out = block(&mut sampler, &settings, 0.0, false);
        silent = out.iter().flatten().all(|&x| x == 0.0);
        if silent {
            break;
        }
    }
    assert!(silent, "the voice never went silent past the trim's end");
}

#[test]
fn a_full_voice_pool_ignores_the_excess_trigger() {
    let (mut sampler, settings) = setup(&[]);
    for _ in 0..4 {
        sampler.audition(0, 0);
        block(&mut sampler, &settings, 0.0, false);
    }
    assert_eq!(sampler.voices[0].iter().filter(|v| v.active).count(), 4);
    let ages = sampler.voices[0].map(|v| v.age);
    sampler.audition(0, 0);
    block(&mut sampler, &settings, 0.0, false);
    assert_eq!(sampler.voices[0].map(|v| v.age), ages.map(|age| age + 64));
}

#[test]
fn mute_and_solo_gate_the_row() {
    let steps = [row(&[(tr909::BD, 1), (tr909::SD, 1)])];
    let (mut sampler, mut settings) = setup(&steps);
    settings.lanes[0].muted = true;
    block(&mut sampler, &settings, 0.0, true);
    assert_eq!(sampler.log, vec![(1, 0.8)]);
    let (mut sampler, mut settings) = setup(&steps);
    settings.lanes[1].solo = true;
    block(&mut sampler, &settings, 0.0, true);
    assert_eq!(sampler.log, vec![(1, 0.8)]);
}

#[test]
fn the_global_sidechain_ducks_the_whole_row() {
    let (mut sampler, settings) = setup(&[]);
    sampler.audition(0, 0);
    let mut first = 0.0;
    for _ in 0..300 {
        let out = block(&mut sampler, &settings, 0.0, false);
        first = out[0].iter().sum::<f64>();
    }
    assert!(first > 0.0);
    sampler.set_modulation([0.0; 64]);
    let mut last = 0.0;
    for _ in 0..300 {
        let out = block(&mut sampler, &settings, 0.0, false);
        last = out[0].iter().sum::<f64>();
    }
    assert!(
        last < first * 0.1,
        "a zero duck must silence the row, got {last} vs {first}"
    );
}

#[test]
fn a_shuffled_pattern_steps_on_the_shuffled_tick() {
    // BD only on step 1. With the pattern's shuffle flag set, the raw tick 48 (step 1)
    // does not fire while the shuffled tick still reads step 0; it fires when the
    // shuffled tick reaches step 1. With the flag clear, the shuffled tick is ignored.
    let steps = [row(&[]), row(&[(tr909::BD, 1)])];
    let (mut sampler, mut settings) = setup(&steps);
    settings.sampler_patterns[0] = 1;
    block(&mut sampler, &settings, 0.0, true);
    block_shuffled(&mut sampler, &settings, 48.0, 24.0, true);
    assert!(
        sampler.log.is_empty(),
        "shuffled step 0 must not fire: {:?}",
        sampler.log
    );
    block_shuffled(&mut sampler, &settings, 48.0, 48.0, true);
    assert_eq!(sampler.log, vec![(0, 0.8)]);
    let (mut sampler, mut settings) = setup(&steps);
    settings.sampler_patterns[0] = 0;
    block(&mut sampler, &settings, 0.0, true);
    block_shuffled(&mut sampler, &settings, 48.0, 24.0, true);
    assert_eq!(sampler.log, vec![(0, 0.8)]);
}

#[test]
fn old_settings_json_loads_with_the_new_sampler_defaults() {
    let mut old = serde_json::to_value(super::super::Settings::default()).unwrap();
    let map = old.as_object_mut().unwrap();
    map.remove("sampler_patterns");
    map.remove("sampler_params");
    map.remove("sampler_pattern");
    let restored: super::super::Settings = serde_json::from_value(old).unwrap();
    assert_eq!(restored.sampler_params, DEFAULT_PARAMS);
    assert_eq!(restored.sampler_pattern, 0);
    assert!(
        restored
            .sampler_patterns
            .chunks(PATTERN_LEN)
            .all(|p| p[1] == 16)
    );
}
