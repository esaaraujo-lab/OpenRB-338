#!/usr/bin/env python3
"""Reborn AI: the 303 track generator (Phase 1).

Offline-first, no login, no key: a seeded local generator (scales, a
first-order Markov walk over scale degrees, Euclidean-style density) that
writes a COMPLETE 303 track -- patterns plus their alternation (order,
variation, fill) -- as a valid `.rbs` song the player renders.

Usage:
    python3 tools/ai_engine.py --style acid --key A --bpm 132 --bars 16 \
        --seed 42 --out ai-303.rbs

The same musical rules live in the Rust engine (`crates/orb-engine/src/ai.rs`),
which the AI screen in the UI calls; this script is the Python motor (the
reference implementation and the offline CLI). The two engines are
deterministic per engine (same seed, same track) but are not required to agree
bit for bit: they share the rules, not the RNG.

A track is three patterns in slots 0..2 (A the main line, B its variation,
C the fill) and a pattern-change event on every bar line of the 303's track,
plus the timbre as tick-0 controller events. Everything stays inside what
`tools/rbs.py:validate` accepts: 16 steps, notes 0..12 with up/down, pattern
changes on bars, values 0..127.
"""

import argparse
import json
import math
import os
import random
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))

import rbs  # noqa: E402

# --------------------------------------------------------------------------- scales

# Semitone sets, one octave, as in the GENERATE of ORB-338X (the v1 set; the
# full 37-scale table is a follow-up, the table is the extension point).
SCALES = {
    "minor": [0, 2, 3, 5, 7, 8, 10],
    "minor-pentatonic": [0, 3, 5, 7, 10],
    "major": [0, 2, 4, 5, 7, 9, 11],
    "major-pentatonic": [0, 2, 4, 7, 9],
    "dorian": [0, 2, 3, 5, 7, 9, 10],
    "phrygian": [0, 1, 3, 5, 7, 8, 10],
    "harmonic-minor": [0, 2, 3, 5, 7, 8, 11],
    "melodic-minor": [0, 2, 3, 5, 7, 9, 11],
    "blues": [0, 3, 5, 6, 7, 10],
    "lydian": [0, 2, 4, 6, 7, 9, 11],
    "mixolydian": [0, 2, 4, 5, 7, 9, 10],
    "locrian": [0, 1, 3, 5, 6, 8, 10],
}

KEYS = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]

# --------------------------------------------------------------------------- styles

# Timbre (knob values 0..127, waveform 0 saw / 1 square) and tempo per style.
STYLES = {
    "acid": {
        "scale": "minor", "bpm": 132,
        "timbre": {"tune": 64, "cutoff": 90, "resonance": 110, "env_mod": 100,
                   "decay": 70, "accent": 90, "waveform": 0},
    },
    "house": {
        "scale": "minor-pentatonic", "bpm": 124,
        "timbre": {"tune": 64, "cutoff": 70, "resonance": 60, "env_mod": 70,
                   "decay": 80, "accent": 60, "waveform": 0},
    },
    "techno": {
        "scale": "phrygian", "bpm": 128,
        "timbre": {"tune": 64, "cutoff": 80, "resonance": 90, "env_mod": 80,
                   "decay": 60, "accent": 80, "waveform": 1},
    },
    "trance": {
        "scale": "minor", "bpm": 138,
        "timbre": {"tune": 64, "cutoff": 100, "resonance": 70, "env_mod": 90,
                   "decay": 90, "accent": 70, "waveform": 0},
    },
    "electro": {
        "scale": "dorian", "bpm": 120,
        "timbre": {"tune": 64, "cutoff": 60, "resonance": 100, "env_mod": 60,
                   "decay": 50, "accent": 100, "waveform": 1},
    },
}

# --------------------------------------------------------------------------- generation


def semitone(root, scale, degree):
    """The semitone of `degree` (0..2*len(scale)) over `root` (0..11)."""
    n = len(scale)
    return root + scale[degree % n] + 12 * (degree // n)


def to_step(semi):
    """A semitone in [-12, 24] as a 303 step (note 0..12, up/down flags)."""
    if semi > 12:
        return {"note": semi - 12, "up": 1, "down": 0}
    if semi < 0:
        return {"note": semi + 12, "up": 0, "down": 1}
    return {"note": semi, "up": 0, "down": 0}


def gen_pattern(rng, root, scale, density=0.75, accent_boost=0.0, fill=False):
    """One 16-step 303 pattern: a Markov walk over scale degrees.

    Stepwise motion is likely, leaps are rare; a rest is `(1 - density)`;
    accents sit on the downbeats, slides tie repeated notes.
    """
    n = len(scale)
    max_deg = 2 * n - 1
    deg = rng.randrange(n)  # start anywhere in the first octave
    steps = []
    prev_semi = None
    for s in range(16):
        if rng.random() > density:
            steps.append({"note": 0, "slide": 0, "accent": 0,
                          "up": 0, "down": 0, "rest": 1})
            prev_semi = None
            continue
        r = rng.random()
        if r < 0.55:
            deg += rng.choice([-1, 1])
        elif r < 0.75:
            pass  # stay on the degree
        elif r < 0.90:
            deg += rng.choice([-2, 2])
        else:
            deg += rng.choice([-3, 3])
        deg = max(0, min(max_deg, deg))
        semi = semitone(root, scale, deg)
        # Keep the semitone inside what one up/down flag can hold.
        if semi > 24:
            deg -= n
            semi = semitone(root, scale, deg)
        if semi < -12:
            deg += n
            semi = semitone(root, scale, deg)
        step = to_step(semi)
        downbeat = s % 4 == 0
        p_accent = (0.40 if fill else 0.25) + accent_boost if downbeat else 0.10
        step["accent"] = 1 if rng.random() < p_accent else 0
        step["slide"] = 1 if (prev_semi == semi and rng.random() < 0.6) or \
            (prev_semi is not None and abs(semi - prev_semi) == 1
             and rng.random() < 0.15) else 0
        step["rest"] = 0
        steps.append(step)
        prev_semi = semi
    if fill:
        # The fill ends on the root, accented.
        steps[-1] = dict(to_step(root), accent=1, slide=0, rest=0)
    return {"shuffle": 0, "length": 16, "steps": steps}


def alter_pattern(rng, pattern, root, scale, changes=4):
    """ALTER (as in ORB-338X GENERATE): change a few steps of a pattern."""
    out = {"shuffle": pattern["shuffle"], "length": pattern["length"],
           "steps": [dict(s) for s in pattern["steps"]]}
    for _ in range(changes):
        s = rng.randrange(16)
        step = out["steps"][s]
        if step["rest"]:
            step["rest"] = 0
            step.update(to_step(semitone(root, scale, rng.randrange(len(scale)))))
        elif rng.random() < 0.5:
            step["accent"] ^= 1
        else:
            step["slide"] ^= 1
    return out


def gen_track(style="acid", key="A", bpm=None, bars=16, seed=0,
              density=0.75, variation=0.5, fill_every=8):
    """A complete 303 track: patterns A/B/C plus the bar-by-bar arrangement.

    Returns (patterns, arrangement, timbre, bpm): `patterns` the three pattern
    dicts for slots 0..2, `arrangement` the slot per bar, `timbre` the knob
    values, `bpm` the tempo. Bar i (0-based) is the fill when (i+1) is a
    multiple of `fill_every`, the variation when (i+1) % 4 == 3, else the main
    line.
    """
    if style not in STYLES:
        raise ValueError("unknown style %r (one of %s)" % (style, ", ".join(STYLES)))
    if key not in KEYS:
        raise ValueError("unknown key %r (one of %s)" % (key, ", ".join(KEYS)))
    if bars < 1 or bars > 64:
        raise ValueError("bars must be 1..64")
    spec = STYLES[style]
    scale = SCALES[spec["scale"]]
    root = KEYS.index(key)
    bpm = bpm or spec["bpm"]
    rng = random.Random(seed)
    main = gen_pattern(rng, root, scale, density=density)
    variation_pat = alter_pattern(
        rng, main, root, scale,
        changes=max(2, round(4 * variation)))
    fill_pat = gen_pattern(rng, root, scale, density=min(0.95, density + 0.15),
                           fill=True)
    patterns = [main, variation_pat, fill_pat]
    arrangement = []
    for i in range(bars):
        if (i + 1) % fill_every == 0:
            arrangement.append(2)
        elif (i + 1) % 4 == 3:
            arrangement.append(1)
        else:
            arrangement.append(0)
    return patterns, arrangement, dict(spec["timbre"]), bpm


def track_events(patterns, arrangement, timbre):
    """The 303 track's events: the timbre at tick 0, a pattern change per bar."""
    events = [{"pos": 0, "ctrl": "pattern", "value": arrangement[0]},
              {"pos": 0, "ctrl": "enabled", "value": 1}]
    for name, value in timbre.items():
        events.append({"pos": 0, "ctrl": name, "value": value})
    for bar, slot in enumerate(arrangement):
        if bar == 0:
            continue
        events.append({"pos": bar * 32, "ctrl": "pattern", "value": slot})
    return events


def build_song_bytes(style="acid", key="A", bpm=None, bars=16, seed=0,
                     density=0.75, variation=0.5, fill_every=8,
                     template_path=None):
    """A complete `.rbs` song (bytes) with the generated 303 track."""
    patterns, arrangement, timbre, bpm = gen_track(
        style, key, bpm, bars, seed, density, variation, fill_every)
    template = rbs.read_song(template_path or rbs.DEFAULT_TEMPLATE)
    spec = rbs.to_json(template)
    spec["version"] = "4.2"  # the template is 4.1; build_song converts it
    spec["glob"] = dict(spec["glob"], song_mode=1, loop=1, tempo=bpm * 1000,
                        loop_start=0, loop_end=bars * 768, shuffle=0)
    spec["usri"] = dict(spec["usri"],
                        window_title="Reborn AI - %s %s (%d BPM)" % (style, key, bpm))
    t303 = spec["tb303"][0]
    t303["params"] = dict(t303["params"], enabled=1, **timbre)
    pats = list(t303["patterns"])
    for i, p in enumerate(patterns):
        pats[i] = p
    t303["patterns"] = pats
    track = spec["tracks"]["tb303_1"]
    keep = [e for e in track if e["pos"] != 0 or e["ctrl"] not in
            ("pattern", "enabled", "tune", "cutoff", "resonance", "env_mod",
             "decay", "accent", "waveform")]
    # Sorted by position: the merged list must stay sorted for validate().
    spec["tracks"]["tb303_1"] = sorted(
        keep + track_events(patterns, arrangement, timbre),
        key=lambda e: e["pos"])
    song = rbs.build_song(spec, template_path)
    return song.build(), patterns, arrangement, timbre, bpm


# --------------------------------------------------------------------------- CLI

def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[2])
    p.add_argument("--style", default="acid", choices=sorted(STYLES))
    p.add_argument("--key", default="A", choices=KEYS)
    p.add_argument("--bpm", type=int, default=None)
    p.add_argument("--bars", type=int, default=16)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--density", type=float, default=0.75)
    p.add_argument("--variation", type=float, default=0.5)
    p.add_argument("--fill-every", type=int, default=8)
    p.add_argument("--out", required=True, help="the .rbs file to write")
    p.add_argument("--print", action="store_true",
                   help="print the patterns and the arrangement")
    args = p.parse_args(argv)
    data, patterns, arrangement, timbre, bpm = build_song_bytes(
        args.style, args.key, args.bpm, args.bars, args.seed,
        args.density, args.variation, args.fill_every)
    with open(args.out, "wb") as f:
        f.write(data)
    print("wrote %s (%d bytes): %s %s, %d BPM, %d bars, seed %d"
          % (args.out, len(data), args.style, args.key, bpm, args.bars,
             args.seed))
    print("timbre: %s" % " ".join("%s=%d" % kv for kv in timbre.items()))
    print("arrangement (slot per bar): %s" % " ".join(map(str, arrangement)))
    if args.print:
        for i, pat in enumerate(patterns):
            notes = " ".join(
                ("-" if s["rest"] else "%d%s%s%s%s" % (
                    s["note"], "s" if s["slide"] else "", "a" if s["accent"] else "",
                    "^" if s["up"] else "", "v" if s["down"] else ""))
                for s in pat["steps"])
            print("  pattern %d: %s" % (i, notes))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
