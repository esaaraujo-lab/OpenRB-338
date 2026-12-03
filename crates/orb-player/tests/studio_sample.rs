//! The 3-M4T1C's LOAD on the web: the sample arrives before any StudioSettings and must
//! still sound. The boot's settings box rides a transport whose port only connects at the
//! first gesture (the browser holds the AudioContext back), which drops it, so the
//! player's StudioSample builds the Studio frame itself instead of throwing the wave.

mod common;

use common::{manifest, run, samples, send, song, tables};
use orb_engine::song::Song;
use orb_engine::studio::audio_file::Wave;
use orb_player::{Command, Player};

/// A song of the manifest's diag set, as live.rs's tests load theirs.
fn diag(name: &str) -> Song {
    song(&manifest()["diag"][name])
}

fn peak(x: &[i16]) -> i32 {
    x.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0)
}

/// A one-frame-per-sample wave: a decaying click of 480 frames at the engine's rate.
fn click() -> Wave {
    let mut frames = Vec::with_capacity(480);
    for i in 0..480 {
        let a = 0.6 * (1.0 - i as f32 / 480.0);
        frames.push([a, a]);
    }
    Wave { frames }
}

#[test]
fn a_sample_before_any_settings_builds_the_studio() {
    let (mut p, mut a) = Player::new(tables(), Some(samples()));
    let s = diag("303_accent0");
    assert!(p.load(&s, Some(samples())).is_ok());
    send(&mut p, Command::Play);
    run(&mut a, 1);
    // the LOAD's wave, with no StudioSettings sent before it
    send(
        &mut p,
        Command::StudioSample {
            lane: 0,
            wave: Some(Box::new(click())),
        },
    );
    run(&mut a, 1);
    // the pad hit sounds: the wave is in the sampler, not in the garbage
    send(&mut p, Command::StudioAudition { lane: 0, step: 0 });
    let out = run(&mut a, 2);
    assert!(
        peak(&out) > 0,
        "a sample loaded before any settings must sound"
    );
}
