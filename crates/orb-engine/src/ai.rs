//! Reborn AI: the local pattern and track generator (Phase 1: the 303).
//!
//! Offline-first, no login, no key: a seeded generator (scales, a first-order
//! Markov walk over scale degrees) that writes a COMPLETE 303 track -- three
//! patterns (the main line, its variation, the fill) plus the bar-by-bar
//! arrangement -- for the pattern editor's AI screen. The same musical rules
//! live in the Python motor (`tools/ai_engine.py`), the reference
//! implementation and the offline CLI; the two engines are deterministic per
//! engine (same seed, same track) but are not required to agree bit for bit:
//! they share the rules, not the RNG.
//!
//! The generator is pure computation (no I/O, no allocation on the audio
//! thread beyond the returned track), so the web build (wasm) runs it as-is.
//! The VST has no AI (the user's order, 2026-12-04): this module is never
//! wired into `orb-plugin`.

use crate::song::{Pattern303, Step303};

/// The scales, one octave of semitones (the v1 set; the full 37-scale table
/// of ORB-338X's GENERATE is the extension point).
pub const SCALES: &[(&str, &[u8])] = &[
    ("minor", &[0, 2, 3, 5, 7, 8, 10]),
    ("minor-pentatonic", &[0, 3, 5, 7, 10]),
    ("major", &[0, 2, 4, 5, 7, 9, 11]),
    ("major-pentatonic", &[0, 2, 4, 7, 9]),
    ("dorian", &[0, 2, 3, 5, 7, 9, 10]),
    ("phrygian", &[0, 1, 3, 5, 7, 8, 10]),
    ("harmonic-minor", &[0, 2, 3, 5, 7, 8, 11]),
    ("melodic-minor", &[0, 2, 3, 5, 7, 9, 11]),
    ("blues", &[0, 3, 5, 6, 7, 10]),
    ("lydian", &[0, 2, 4, 6, 7, 9, 11]),
    ("mixolydian", &[0, 2, 4, 5, 7, 9, 10]),
    ("locrian", &[0, 1, 3, 5, 6, 8, 10]),
];

/// A style: its scale, its tempo and its 303 timbre (knob values 0..127,
/// waveform 0 saw / 1 square).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub name: &'static str,
    pub scale: &'static str,
    pub bpm: u32,
    pub tune: u8,
    pub cutoff: u8,
    pub resonance: u8,
    pub env_mod: u8,
    pub decay: u8,
    pub accent: u8,
    pub waveform: u8,
}

/// The styles the AI screen offers.
pub const STYLES: &[Style] = &[
    Style {
        name: "acid",
        scale: "minor",
        bpm: 132,
        tune: 64,
        cutoff: 90,
        resonance: 110,
        env_mod: 100,
        decay: 70,
        accent: 90,
        waveform: 0,
    },
    Style {
        name: "house",
        scale: "minor-pentatonic",
        bpm: 124,
        tune: 64,
        cutoff: 70,
        resonance: 60,
        env_mod: 70,
        decay: 80,
        accent: 60,
        waveform: 0,
    },
    Style {
        name: "techno",
        scale: "phrygian",
        bpm: 128,
        tune: 64,
        cutoff: 80,
        resonance: 90,
        env_mod: 80,
        decay: 60,
        accent: 80,
        waveform: 1,
    },
    Style {
        name: "trance",
        scale: "minor",
        bpm: 138,
        tune: 64,
        cutoff: 100,
        resonance: 70,
        env_mod: 90,
        decay: 90,
        accent: 70,
        waveform: 0,
    },
    Style {
        name: "electro",
        scale: "dorian",
        bpm: 120,
        tune: 64,
        cutoff: 60,
        resonance: 100,
        env_mod: 60,
        decay: 50,
        accent: 100,
        waveform: 1,
    },
];

/// The style by name, `None` when unknown.
pub fn style_named(name: &str) -> Option<Style> {
    STYLES.iter().find(|s| s.name == name).copied()
}

/// The scale by name, `None` when unknown.
pub fn scale_named(name: &str) -> Option<&'static [u8]> {
    SCALES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

/// What the AI screen asks for: a complete 303 track.
#[derive(Debug, Clone, Copy)]
pub struct Ai303Request {
    /// One of [`STYLES`]' names.
    pub style: &'static str,
    /// The key: 0 C .. 11 B.
    pub root: u8,
    /// 0 = the style's tempo.
    pub bpm: u32,
    /// 1..=64 bars.
    pub bars: u8,
    /// The deterministic seed.
    pub seed: u64,
    /// 0..=1: how many steps sound.
    pub density: f32,
    /// 0..=1: how much the variation changes the main line.
    pub variation: f32,
    /// The fill every N bars.
    pub fill_every: u8,
}

impl Default for Ai303Request {
    fn default() -> Self {
        Self {
            style: "acid",
            root: 9,
            bpm: 0,
            bars: 16,
            seed: 0,
            density: 0.75,
            variation: 0.5,
            fill_every: 8,
        }
    }
}

/// A generated 303 track: the three patterns for slots 0..2 (main, variation,
/// fill), the slot per bar, and the timbre to play them with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ai303Track {
    pub patterns: [Pattern303; 3],
    pub arrangement: Vec<u8>,
    pub style: Style,
    pub bpm: u32,
}

/// A small deterministic RNG (xorshift64star): no dependency, wasm-safe.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A uniform `f64` in [0, 1).
    fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    fn chance(&mut self, p: f64) -> bool {
        self.f64() < p
    }

    fn pick(&mut self, xs: &[i32]) -> i32 {
        xs[self.below(xs.len() as u64) as usize]
    }
}

/// The semitone of `degree` (0..2*len) over `root` (0..11).
fn semitone(root: u8, scale: &[u8], degree: i32) -> i32 {
    let n = scale.len() as i32;
    root as i32 + scale[(degree % n) as usize] as i32 + 12 * (degree / n)
}

/// A semitone in [-12, 24] as a 303 step (note 0..12, up/down flags).
fn to_step(semi: i32) -> Step303 {
    if semi > 12 {
        Step303 {
            note: (semi - 12) as u8,
            slide: 0,
            accent: 0,
            up: 1,
            down: 0,
            rest: 0,
        }
    } else if semi < 0 {
        Step303 {
            note: (semi + 12) as u8,
            slide: 0,
            accent: 0,
            up: 0,
            down: 1,
            rest: 0,
        }
    } else {
        Step303 {
            note: semi as u8,
            slide: 0,
            accent: 0,
            up: 0,
            down: 0,
            rest: 0,
        }
    }
}

/// One 16-step 303 pattern: a Markov walk over scale degrees.
///
/// Stepwise motion is likely, leaps are rare; a rest is `(1 - density)`;
/// accents sit on the downbeats, slides tie repeated notes.
fn gen_pattern(rng: &mut Rng, root: u8, scale: &[u8], density: f32, fill: bool) -> Pattern303 {
    let n = scale.len() as i32;
    let max_deg = 2 * n - 1;
    let mut deg = rng.below(n as u64) as i32;
    let mut steps = [Step303::default(); 16];
    let mut prev: Option<i32> = None;
    for (s, step) in steps.iter_mut().enumerate() {
        if rng.f64() as f32 > density {
            step.rest = 1;
            prev = None;
            continue;
        }
        let r = rng.f64();
        if r < 0.55 {
            deg += rng.pick(&[-1, 1]);
        } else if r < 0.75 {
            // Stay on the degree.
        } else if r < 0.90 {
            deg += rng.pick(&[-2, 2]);
        } else {
            deg += rng.pick(&[-3, 3]);
        }
        deg = deg.clamp(0, max_deg);
        let mut semi = semitone(root, scale, deg);
        if semi > 24 {
            deg -= n;
            semi = semitone(root, scale, deg);
        }
        if semi < -12 {
            deg += n;
            semi = semitone(root, scale, deg);
        }
        *step = to_step(semi);
        let downbeat = s % 4 == 0;
        let p_accent = if downbeat {
            if fill { 0.40 } else { 0.25 }
        } else {
            0.10
        };
        step.accent = u8::from(rng.chance(p_accent));
        step.slide = u8::from(
            (prev == Some(semi) && rng.chance(0.6))
                || (prev.is_some_and(|p| (semi - p).abs() == 1) && rng.chance(0.15)),
        );
        prev = Some(semi);
    }
    if fill {
        // The fill ends on the root, accented.
        steps[15] = to_step(root as i32);
        steps[15].accent = 1;
    }
    Pattern303 {
        shuffle: 0,
        length: 16,
        steps,
    }
}

/// ALTER (as in ORB-338X GENERATE): change a few steps of a pattern.
fn alter_pattern(
    rng: &mut Rng,
    pattern: &Pattern303,
    root: u8,
    scale: &[u8],
    changes: usize,
) -> Pattern303 {
    let mut out = *pattern;
    for _ in 0..changes {
        let s = rng.below(16) as usize;
        let step = &mut out.steps[s];
        if step.rest == 1 {
            step.rest = 0;
            let deg = rng.below(scale.len() as u64) as i32;
            *step = to_step(semitone(root, scale, deg));
        } else if rng.chance(0.5) {
            step.accent ^= 1;
        } else {
            step.slide ^= 1;
        }
    }
    out
}

/// Generates the complete 303 track: patterns A/B/C plus the bar-by-bar
/// arrangement. Bar `i` (0-based) is the fill when `(i + 1)` is a multiple of
/// `fill_every`, the variation when `(i + 1) % 4 == 3`, else the main line.
/// Returns `None` for an unknown style, a root above 11, or bars out of
/// 1..=64.
pub fn generate_303(req: &Ai303Request) -> Option<Ai303Track> {
    let style = style_named(req.style)?;
    let scale = scale_named(style.scale)?;
    if req.root > 11 || req.bars == 0 || req.bars > 64 || req.fill_every == 0 {
        return None;
    }
    let mut rng = Rng(req.seed ^ 0x9E37_79B9_7F4A_7C15);
    let density = req.density.clamp(0.0, 1.0);
    let main = gen_pattern(&mut rng, req.root, scale, density, false);
    let changes = (4.0 * req.variation.clamp(0.0, 1.0)).round() as usize;
    let variation = alter_pattern(&mut rng, &main, req.root, scale, changes.max(2));
    let fill = gen_pattern(&mut rng, req.root, scale, (density + 0.15).min(0.95), true);
    let mut arrangement = Vec::with_capacity(req.bars as usize);
    for i in 0..req.bars {
        let bar = i + 1;
        arrangement.push(if bar % req.fill_every == 0 {
            2
        } else if bar % 4 == 3 {
            1
        } else {
            0
        });
    }
    Some(Ai303Track {
        patterns: [main, variation, fill],
        arrangement,
        style,
        bpm: if req.bpm == 0 { style.bpm } else { req.bpm },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(seed: u64) -> Ai303Track {
        generate_303(&Ai303Request {
            seed,
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn deterministic() {
        assert_eq!(track(42), track(42));
        assert_ne!(track(1), track(2));
    }

    #[test]
    fn notes_in_scale() {
        for (style, root) in [
            ("acid", 9u8),
            ("house", 0),
            ("techno", 6),
            ("trance", 2),
            ("electro", 4),
        ] {
            let t = generate_303(&Ai303Request {
                style,
                root,
                seed: 7,
                ..Default::default()
            })
            .unwrap();
            let scale = scale_named(t.style.scale).unwrap();
            for pat in &t.patterns {
                for s in &pat.steps {
                    assert!(s.note <= 12);
                    if s.rest == 1 {
                        continue;
                    }
                    let semi = s.note as i32 + if s.up == 1 { 12 } else { 0 }
                        - if s.down == 1 { 12 } else { 0 };
                    assert!(
                        scale.contains(&((semi - root as i32).rem_euclid(12) as u8)),
                        "{style}: note {semi} off scale"
                    );
                }
            }
        }
    }

    #[test]
    fn arrangement_rules() {
        let t = generate_303(&Ai303Request {
            bars: 16,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(t.arrangement.len(), 16);
        assert!(t.arrangement.iter().all(|&s| s <= 2));
        assert_eq!(t.arrangement[7], 2, "bar 8 is the fill");
        assert_eq!(t.arrangement[15], 2, "bar 16 is the fill");
        assert_eq!(t.arrangement[2], 1, "bar 3 is the variation");
    }

    #[test]
    fn fill_ends_on_root() {
        let t = generate_303(&Ai303Request {
            root: 2,
            seed: 5,
            ..Default::default()
        })
        .unwrap();
        let last = t.patterns[2].steps[15];
        assert_eq!(last.rest, 0);
        assert_eq!(last.accent, 1);
        assert_eq!(last.note, 2);
        assert_eq!(last.up, 0);
        assert_eq!(last.down, 0);
    }

    #[test]
    fn rejects_bad_requests() {
        assert!(
            generate_303(&Ai303Request {
                style: "nope",
                ..Default::default()
            })
            .is_none()
        );
        assert!(
            generate_303(&Ai303Request {
                root: 12,
                ..Default::default()
            })
            .is_none()
        );
        assert!(
            generate_303(&Ai303Request {
                bars: 0,
                ..Default::default()
            })
            .is_none()
        );
        assert!(
            generate_303(&Ai303Request {
                bars: 65,
                ..Default::default()
            })
            .is_none()
        );
    }
}
