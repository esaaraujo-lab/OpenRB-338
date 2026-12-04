//! Passo 4: the generic slot with a real VST3 plugin (Dexed, as in the spike).
//! Gated on the `vst-host` feature and on the plugin's presence (the spike's
//! location: `ORB_VST3_TEST_PLUGIN` or `ORB_VST3_TEST_PLUGIN_DIR`, default
//! `/tmp/vst3-spike`). A test without the plugin skips with a message, like the
//! spike's tests.

#![cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use orb_engine::frame::{Devices, Engine};
use orb_engine::rack::{MidiEvent, ModuleKind, ModuleSpec};
use orb_engine::tables::Tables;

/// The tests load the same `.so` and run on parallel threads by default; the
/// `SERIAL` queues them, as the spike's (`tests/spike.rs`): creating VST3
/// instances does not like concurrency (two simultaneous Dexed loads spin).
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn plugin_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ORB_VST3_TEST_PLUGIN") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let dir = std::env::var_os("ORB_VST3_TEST_PLUGIN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/vst3-spike"));
    let p = dir.join("Dexed.vst3");
    p.exists().then_some(p)
}

fn vsti_engine(path: &PathBuf) -> Engine {
    let mut engine = Engine::new(Arc::new(Tables::new()), Devices::placeholders());
    engine.frame.set_modules(
        &[ModuleSpec {
            kind: ModuleKind::Vsti,
            id: 1,
            kit: Default::default(),
            plugin: Some(path.to_string_lossy().into_owned()),
        }],
        None,
        &|_| None,
    );
    assert_eq!(engine.frame.modules.len(), 1);
    engine
}

fn note_on(engine: &mut Engine) {
    engine.module_midi(
        1,
        MidiEvent {
            frame: 0,
            channel: 0,
            note: 60,
            velocity: 100,
            on: true,
        },
    );
}

fn note_off(engine: &mut Engine) {
    engine.module_midi(
        1,
        MidiEvent {
            frame: 0,
            channel: 0,
            note: 60,
            velocity: 0,
            on: false,
        },
    );
}

/// Render `blocks` blocks, the note on at the first block and off halfway.
fn render(path: &PathBuf, blocks: usize) -> Vec<f32> {
    let mut engine = vsti_engine(path);
    note_on(&mut engine);
    let mut out = Vec::with_capacity(blocks * 128);
    for block in 0..blocks {
        if block == blocks / 2 {
            note_off(&mut engine);
        }
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        engine.frame.block(&mut l, &mut r).unwrap();
        out.extend_from_slice(&l);
        out.extend_from_slice(&r);
    }
    out
}

/// The slot with a real plugin: the note sounds (peak well above silence) and
/// the same notes render the same samples twice (the Fase 1 criterion).
#[test]
fn vsti_module_plays_dexed_through_the_slot() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no Dexed at the spike's location (set ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let first = render(&path, 70);
    let peak = first
        .iter()
        .fold(0.0f32, |max, sample| max.max(sample.abs()));
    assert!(
        peak > 0.01,
        "Dexed stayed silent through the slot (peak {peak})"
    );
    let second = render(&path, 70);
    // The same notes must render the same samples, to the float noise floor:
    // Dexed itself is not bit-deterministic across fresh loads (the first
    // sample already differs by ~3e-11, max ~4e-9 over 1 s — floating-point
    // state inside the plugin), so exact equality is the wrong bar. The slot
    // is deterministic; the plugin is not, and 1e-6 is far below audibility.
    let mut max_diff = 0.0f32;
    for (a, b) in first.iter().zip(second.iter()) {
        max_diff = max_diff.max((a - b).abs());
    }
    println!("dexed determinism: max diff {max_diff} over 1 s");
    assert!(
        max_diff < 1e-6,
        "the same notes must render the same samples (max diff {max_diff})"
    );
}

/// The slot's block time fits the callback: 200 blocks through the frame with
/// the plugin, mean under 500 us (the spike's criterion); the worst block is
/// recorded, not asserted (it varies with the shared VM's scheduler).
#[test]
fn vsti_block_time_fits_the_callback() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no Dexed at the spike's location (set ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let mut engine = vsti_engine(&path);
    note_on(&mut engine);
    for _ in 0..10 {
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        engine.frame.block(&mut l, &mut r).unwrap();
    }
    let mut total = std::time::Duration::ZERO;
    let mut worst = std::time::Duration::ZERO;
    for _ in 0..200 {
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        let start = Instant::now();
        engine.frame.block(&mut l, &mut r).unwrap();
        let took = start.elapsed();
        total += took;
        worst = worst.max(took);
    }
    let mean = total / 200;
    println!("vsti block time: mean {mean:?}, worst {worst:?} (200 blocks, Dexed)");
    assert!(
        mean < std::time::Duration::from_micros(500),
        "mean {mean:?} over 500 us"
    );
}
