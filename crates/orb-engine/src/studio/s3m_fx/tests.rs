//! The row's own FX: the filter's shaping, the delay's echo at the step, the off states.

use super::{OwnDelay, OwnPcf};
use crate::studio::bus::{OwnDelaySettings, OwnPcfSettings};

/// A 2 kHz tone of one block, both sides.
fn block_tone() -> [[f64; 64]; 2] {
    let mut b = [[0.0; 64]; 2];
    let [l, r] = b.each_mut();
    for (j, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
        let t = j as f64 / 44_100.0;
        let v = (2.0 * std::f64::consts::PI * 2_000.0 * t).sin() * 0.5;
        *l = v;
        *r = v;
    }
    b
}

fn rms(b: &[[f64; 64]; 2]) -> f64 {
    let s: f64 = b.iter().flatten().map(|v| v * v).sum();
    (s / ((b.len() * 64) as f64)).sqrt()
}

#[test]
fn the_filter_off_leaves_the_block_alone() {
    let mut p = OwnPcf::default();
    let mut b = block_tone();
    let before = rms(&b);
    p.process(&mut b, &OwnPcfSettings::default());
    assert_eq!(rms(&b), before);
}

#[test]
fn the_filter_cuts_the_highs_at_a_low_cutoff() {
    let closed = OwnPcfSettings {
        enabled: true,
        freq: 0.05,
        ..OwnPcfSettings::default()
    };
    let mut p = OwnPcf::default();
    let mut b = block_tone();
    for _ in 0..20 {
        p.process(&mut b, &closed);
    }
    let cut = rms(&b);
    let open_s = OwnPcfSettings {
        enabled: true,
        freq: 0.95,
        ..OwnPcfSettings::default()
    };
    let mut p = OwnPcf::default();
    let mut b = block_tone();
    for _ in 0..20 {
        p.process(&mut b, &open_s);
    }
    let open = rms(&b);
    assert!(cut < open * 0.5, "closed {cut} against open {open}");
}

#[test]
fn the_filter_switch_keeps_the_state_clean() {
    let s = OwnPcfSettings {
        enabled: true,
        freq: 0.3,
        amt: 0.8,
        ..OwnPcfSettings::default()
    };
    let mut p = OwnPcf::default();
    let mut b = block_tone();
    for _ in 0..4 {
        p.process(&mut b, &s);
    }
    // off resets the poles and the envelope, so on again matches a fresh filter
    let off = OwnPcfSettings::default();
    p.process(&mut b, &off);
    let mut after = block_tone();
    p.process(&mut after, &s);
    let mut fresh = OwnPcf::default();
    let mut from_fresh = block_tone();
    fresh.process(&mut from_fresh, &s);
    for (a, c) in after.iter().flatten().zip(from_fresh.iter().flatten()) {
        assert!((a - c).abs() < 1e-9, "the switch must reset the state");
    }
}

#[test]
fn the_delay_echoes_one_step_later() {
    let s = OwnDelaySettings {
        enabled: true,
        steps: 1,
        feedback: 0.5,
        level: 0.8,
        ..OwnDelaySettings::default()
    };
    // 4410 frames per sixteenth: 120 BPM
    let fps = 4410.0;
    let mut d = OwnDelay::default();
    let mut b = [[0.0; 64]; 2];
    b[0][0] = 1.0;
    b[1][0] = 1.0;
    d.process(&mut b, &s, fps);
    // the echo walks the buffer: it leaves at the step's length (68.9 blocks)
    let mut peak = 0.0;
    let mut peak_at = 0;
    let mut blk = [[0.0; 64]; 2];
    for i in 0..120 {
        d.process(&mut blk, &s, fps);
        let m = blk.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        if m > peak {
            peak = m;
            peak_at = i;
        }
        blk = [[0.0; 64]; 2];
    }
    assert!(peak > 0.01, "an echo must come back, got {peak}");
    assert!(
        (60..=80).contains(&peak_at),
        "the first echo at the step's length, got block {peak_at}"
    );
}

#[test]
fn the_delay_off_is_silent_and_clears() {
    let s = OwnDelaySettings {
        enabled: true,
        steps: 2,
        feedback: 0.8,
        ..OwnDelaySettings::default()
    };
    let mut d = OwnDelay::default();
    let mut b = [[0.0; 64]; 2];
    b[0][0] = 1.0;
    d.process(&mut b, &s, 4410.0);
    // the switch goes dark: no tail on the next blocks
    let off = OwnDelaySettings::default();
    let mut blk = [[0.0; 64]; 2];
    d.process(&mut blk, &off, 4410.0);
    assert_eq!(blk, [[0.0; 64]; 2]);
    // and on again, the buffer is empty: no old echo
    d.process(&mut blk, &s, 4410.0);
    assert_eq!(blk, [[0.0; 64]; 2]);
}
