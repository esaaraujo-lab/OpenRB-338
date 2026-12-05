//! The new-song drum gain (task: the 808 at +5 dB and the 909 at +3.2 dB): a song
//! created after the gain was added plays its drums louder, the 303s byte for byte the
//! same, and a song without the gain renders exactly as before.
//!
//! The gain is the Studio's drum calibration, applied to a drum channel's bus after
//! its tap is taken and before the mix — so the mix, not the taps, carries it.

mod common;

use std::sync::Arc;

use orb_engine::frame::{Devices, Engine};
use orb_engine::tables::Tables;

/// A song with a bass drum on the beats of one drum machine (`drums`: `Some(2)` the
/// 808, `Some(3)` the 909, `None` no drums) and, when `with_303` is on, a 303-1 line.
fn song(drums: Option<usize>, with_303: bool) -> orb_engine::song::Song {
    let mut f = rbs::Song::empty();
    f.mixer.master = 80;
    for c in 0..4 {
        f.mixer.channels[c].enabled = 1;
        f.mixer.channels[c].level = 80;
    }
    if with_303 {
        let t = &mut f.tb303[0];
        t.params[0] = 1;
        t.params[3..].fill(64);
        for (i, s) in t.patterns[0].steps.iter_mut().enumerate() {
            s.note = 48 + (i % 8) as u8;
            s.rest = 0;
        }
    }
    if let Some(drums) = drums {
        let machine = if drums == 2 {
            &mut f.tr808
        } else {
            &mut f.tr909
        };
        machine.params[0] = 1;
        machine.params[2..].fill(64);
        machine.patterns[0].length = 16;
        for s in (0..16).step_by(4) {
            machine.patterns[0].steps[s][1] = 1;
        }
    }
    orb_engine::load::convert(&f).unwrap()
}

/// The stereo mix of `song`, rendered for two seconds, with the drum gain on when
/// `gain` is on (via the Studio settings, as the app and the plugin install it).
/// The first tenth of a second is skipped in the peak: the gain's smoothing starts
/// at 1.0 and converges from there.
fn render(song: &orb_engine::song::Song, gain: bool) -> Vec<i16> {
    let tables = Arc::new(Tables::new());
    let mut eng = Engine::new(tables, Devices::implemented(Some(common::samples())));
    if gain {
        let mut settings = Box::new(orb_engine::studio::Settings::default());
        settings.drum_gain_db = orb_engine::studio::DRUM_GAIN_DB;
        let _old = eng.frame.set_studio_settings(settings);
    }
    eng.load(song).unwrap();
    eng.play();
    let mut out = Vec::new();
    let mut buf = vec![0i16; 2 * 16384];
    let mut frames = 0;
    while frames < 88200 {
        let n = 16384usize.min(88200 - frames);
        eng.render(&mut buf, n);
        out.extend_from_slice(&buf[..2 * n]);
        frames += n;
    }
    out
}

/// The mix peak after the first tenth of a second.
fn peak(samples: &[i16]) -> i16 {
    samples[2 * 4410..]
        .iter()
        .map(|x| x.abs())
        .max()
        .unwrap_or(0)
}

#[test]
fn the_drum_gain_lifts_the_drums_and_nothing_else() {
    // each drum machine alone in the mix: its peak grows by the gain (+5 dB is
    // 1.78x, +3.2 dB 1.45x)
    for (drums, want) in [(2, 10f64.powf(5.0 / 20.0)), (3, 10f64.powf(3.2 / 20.0))] {
        let s = song(Some(drums), false);
        let (p, g) = (peak(&render(&s, false)), peak(&render(&s, true)));
        assert!(p > 100, "channel {drums} is silent without the gain");
        let ratio = (g as f64) / (p as f64);
        assert!(
            (ratio - want).abs() < 0.02,
            "channel {drums}: the gain is {ratio:.3}x, not {want:.3}x"
        );
    }
    // a 303-only song renders byte for byte the same with the gain on
    let s = song(None, true);
    assert_eq!(render(&s, false), render(&s, true));
}
