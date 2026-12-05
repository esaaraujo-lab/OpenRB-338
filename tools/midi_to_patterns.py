#!/usr/bin/env python3
"""MIDI -> Reborn 338 factory patterns (task midi-to-303-patterns).

Reads the .mid/.midi files of Elton's "Hard Techno" library (Google Drive),
classifies each track (melodic vs drum, lead vs bass) and converts every bar
into a 16-step pattern in the clipboard format of schema/pattern-v1.json
(docs/song_json.md sections 3-5):

  * melodic tracks -> TB-303 patterns (303-1 lead, 303-2 bass, extras fill
    the leftover slots; the full bank keeps everything).
  * drum tracks (MIDI channel 10, or a drum-named / single-pitch GM-drum
    track) -> 808, 909 and sampler patterns (the sampler shares the 909
    form), mapping GM drum notes to each machine's lanes.

Conversion rules (also in memory/state.md):
  * 16 steps per bar (4/4 only; other meters are listed as skipped).
  * onsets quantized to the nearest 16th; same-lane collisions keep the
    loudest hit (counted).
  * 303 pitch: only whole-octave transposes, so the mode is preserved
    (pitch classes never change). The file's melodic median is centered on
    MIDI 42; pattern semitones are MIDI - 36 (MIDI_C in tb303.rs), in
    [-12, +24] (note 0..12, up, down); stragglers clamp to the edge (counted).
  * 303 accent at velocity >= 100 (ACCENT_VELOCITY in tb303.rs); slide on
    the last step of a note when it overlaps the next note's onset (legato).
  * drum accent: 909/sampler 'X' (loud) at velocity >= 100, 'x' below;
    flam ('f'/'F') when a lane has a second onset a 32nd after the first
    inside the same 16th step. 808 has no flam: 'x' for any hit, and the
    AC lane marks steps where any hit is >= 100 (909 AC 'X' likewise).
  * polyphony on a 303 step (a chord) keeps the loudest note (counted);
    the 303 is monophonic.

Outputs (written next to the script's --out dir):
  * factory-bank-full.json  every converted pattern, with name + source.
  * factory-bank.json       the curated 32 patterns per device, slotted
                            (A1..D8) -- what template.rs embeds.
  * demo-hard-techno.json   the song-v1 document of the demo song: the
                            curated patterns plus song-mode tracks that
                            play one pattern per bar, tempo 160.

The demo .rbse itself is built by crates/rbs/examples/build_demo.rs
(`orb from-json` for the .rbs part, then the SMPL chunk for the sampler).
"""

from __future__ import annotations

import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

import mido

MIDI_C = 36            # pattern note 0 at Tune center (tb303.rs)
ACCENT_VELOCITY = 100  # tb303.rs
PATTERN_MIN = -12      # note 0 + down
PATTERN_MAX = 24       # note 12 + up
CENTER_PITCH = 42      # middle of the pattern range, for the file transpose

NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C'"]

DRUM_KEYWORDS = (
    "drum", "drums", "beat", "beats", "perc", "percussion", "kick", "snare",
    "hat", "hats", "hihat", "tom", "toms", "clap", "ride", "crash",
    "groove", "top", "rhythm", "cymbal",
)

MELODIC_KEYWORDS = (
    "synth", "melody", "melodic", "lead", "bass", "chord", "chords", "keys",
    "piano", "arp", "arpeggio", "pad", "pluck", "stab", "riff",
)

# A lone pitch is a drum only for the core kit (kick/snare/clap/hat/rim):
# a lone 51/52 is far more often a synth note (E/D#) than a cymbal loop.
CORE_KIT_PITCHES = {35, 36, 37, 38, 39, 40, 42, 44, 46}

# GM drum note -> lane, per machine. 808 has cow bell (cb) and cymbal (cy);
# 909/sampler have crash (cc) and ride (rc) instead.
GM_808 = {
    35: "bd", 36: "bd", 37: "rs", 38: "sd", 39: "cp", 40: "sd",
    41: "lt", 42: "ch", 43: "lt", 44: "ch", 45: "mt", 46: "oh",
    47: "mt", 48: "ht", 49: "cy", 50: "ht", 51: "cy", 52: "cy",
    53: "cy", 54: "rs", 55: "cy", 56: "cb", 57: "cy", 59: "cy",
    60: "lt", 61: "lt", 62: "mt", 63: "mt", 64: "ht", 65: "ht",
    66: "ht", 67: "mt", 68: "lt", 69: "rs", 70: "rs", 75: "rs",
    76: "rs", 77: "rs",
}
GM_909 = {
    35: "bd", 36: "bd", 37: "rs", 38: "sd", 39: "cp", 40: "sd",
    41: "lt", 42: "ch", 43: "lt", 44: "ch", 45: "mt", 46: "oh",
    47: "mt", 48: "ht", 49: "cc", 50: "ht", 51: "rc", 52: "cc",
    53: "rc", 54: "rs", 55: "cc", 56: "rs", 57: "cc", 59: "rc",
    60: "lt", 61: "lt", 62: "mt", 63: "mt", 64: "ht", 65: "ht",
    66: "ht", 67: "mt", 68: "lt", 69: "rs", 70: "rs", 75: "rs",
    76: "rs", 77: "rs",
}
LANES_808 = ["ac", "bd", "sd", "lt", "mt", "ht", "rs", "cp", "cb", "cy", "oh", "ch"]
LANES_909 = ["ac", "bd", "sd", "lt", "mt", "ht", "rs", "cp", "ch", "oh", "cc", "rc"]
GM_DRUM_NOTES = set(GM_808) | set(GM_909)


def semis_to_step(semis: int, accent: bool, slide: bool) -> str:
    """A pattern semitone (-12..24) as a clipboard step string."""
    if semis >= 13:
        text = NOTE_NAMES[semis - 12] + "^"
    elif semis <= -1:
        text = NOTE_NAMES[semis + 12] + "v"
    else:
        text = NOTE_NAMES[semis]
    if accent:
        text += "!"
    if slide:
        text += "~"
    return text


class Note:
    __slots__ = ("start", "end", "pitch", "vel", "channel", "track")

    def __init__(self, start, end, pitch, vel, channel, track):
        self.start, self.end, self.pitch = start, end, pitch
        self.vel, self.channel, self.track = vel, channel, track


def parse_midi(path: Path):
    """Notes per track, tempo, meter and key signature of a MIDI file."""
    mid = mido.MidiFile(str(path))
    tpq = mid.ticks_per_beat
    tempo = 500000  # 120 BPM default
    numerator, denominator = 4, 4
    key = None
    tracks = []
    for ti, track in enumerate(mid.tracks):
        name = ""
        notes = []
        open_notes = {}
        tick = 0
        for msg in track:
            tick += msg.time
            if msg.type == "track_name":
                name = msg.name
            elif msg.type == "set_tempo":
                tempo = msg.tempo
            elif msg.type == "time_signature":
                numerator, denominator = msg.numerator, msg.denominator
            elif msg.type == "key_signature":
                key = msg.key
            elif msg.type == "note_on" and msg.velocity > 0:
                open_notes.setdefault(msg.note, []).append(
                    (tick, msg.velocity, msg.channel))
            elif msg.type in ("note_off",) or (msg.type == "note_on" and msg.velocity == 0):
                stack = open_notes.get(msg.note)
                if stack:
                    start, vel, ch = stack.pop(0)
                    notes.append(Note(start, tick, msg.note, vel, ch, ti))
        # notes left open at the end of the track end at the last tick
        for pitch, stack in open_notes.items():
            for start, vel, ch in stack:
                notes.append(Note(start, tick, pitch, vel, ch, ti))
        tracks.append({"name": name, "notes": sorted(notes, key=lambda n: n.start)})
    return {
        "tpq": tpq, "tempo": tempo, "bpm": round(60_000_000 / tempo, 2),
        "meter": (numerator, denominator), "key": key, "tracks": tracks,
    }


def tokens(text: str):
    return set("".join(c if c.isalnum() else " " for c in text.lower()).split())


def classify_track(track_notes, track_name: str, file_name: str, path: str = "") -> str:
    """'drum' or 'melodic', with the rule that decided it.

    Channel 10 decides first; then the words of the path (folder, file and
    track names): a synth/melodic word wins over a lone pitch, a drum word
    wins over a melody. A lone pitch is a drum only for the core kit
    (kick/snare/clap/hat/rim); a lone 51/52 is a synth note, not a cymbal.
    """
    if not track_notes:
        return "empty"
    if any(n.channel == 9 for n in track_notes):
        return "drum"
    words = tokens(path + " " + track_name + " " + file_name)
    has_drum = bool(words & set(DRUM_KEYWORDS))
    has_melodic = bool(words & set(MELODIC_KEYWORDS))
    if has_melodic and not has_drum:
        return "melodic"
    if has_drum and not has_melodic:
        return "drum"
    pitches = {n.pitch for n in track_notes}
    if len(pitches) == 1 and pitches <= CORE_KIT_PITCHES:
        return "drum"
    return "melodic"

def steps_303_bar(notes, bar_start: int, sixteenth: int, shift: int, stats: Counter):
    """One bar of a melodic track as 16 clipboard step strings."""
    bar_end = bar_start + 16 * sixteenth
    in_bar = [n for n in notes if bar_start <= n.start < bar_end]
    if not in_bar:
        return None
    # quantize onsets; a chord on one step keeps the loudest note
    by_step = {}
    for n in in_bar:
        step = round((n.start - bar_start) / sixteenth)
        step = min(max(step, 0), 15)
        if step not in by_step or n.vel > by_step[step].vel:
            if step in by_step:
                stats["chord_notes_dropped"] += 1
            by_step[step] = n
    steps = ["." for _ in range(16)]
    ordered = sorted(by_step.items())
    for idx, (step, n) in enumerate(ordered):
        semis = n.pitch + shift - MIDI_C
        if semis < PATTERN_MIN:
            stats["notes_clamped_low"] += 1
            semis = PATTERN_MIN
        elif semis > PATTERN_MAX:
            stats["notes_clamped_high"] += 1
            semis = PATTERN_MAX
        # the note occupies steps until its end (clipped to the bar);
        # slide on its last step when it overlaps the next note's onset
        next_onset = ordered[idx + 1][1].start if idx + 1 < len(ordered) else None
        slide = next_onset is not None and n.end > next_onset
        last = min(15, math.ceil((min(n.end, bar_end) - bar_start) / sixteenth) - 1)
        last = max(last, step)
        accent = n.vel >= ACCENT_VELOCITY
        steps[step] = semis_to_step(semis, accent, slide and last == step)
        for s in range(step + 1, last + 1):
            steps[s] = "." + semis_to_step(semis, False, slide and s == last)
    return steps


def lanes_drum_bar(notes, bar_start: int, sixteenth: int, gm_map, lanes, stats: Counter):
    """One bar of a drum track as lane strings (16 chars each)."""
    bar_end = bar_start + 16 * sixteenth
    in_bar = [n for n in notes if bar_start <= n.start < bar_end]
    if not in_bar:
        return None
    # (lane, step) -> (velocity, flam); a 32nd double-hit inside one step
    # becomes a flam; other collisions keep the loudest hit
    hits = {}
    for n in in_bar:
        lane = gm_map.get(n.pitch)
        if lane is None:
            stats["drum_notes_unmapped"] += 1
            continue
        step = round((n.start - bar_start) / sixteenth)
        step = min(max(step, 0), 15)
        key = (lane, step)
        within_32nd = (n.start - bar_start) % sixteenth >= sixteenth // 2
        if key in hits:
            old_vel, old_flam = hits[key]
            if within_32nd and not old_flam:
                hits[key] = (max(old_vel, n.vel), True)
                stats["flams"] += 1
            elif n.vel > old_vel:
                hits[key] = (n.vel, old_flam)
            stats["drum_hits_merged"] += 1
        else:
            hits[key] = (n.vel, within_32nd and n.start > bar_start + step * sixteenth)
            if hits[key][1]:
                stats["flams"] += 1
    is_909 = "cc" in lanes
    out = {lane: ["." for _ in range(16)] for lane in lanes}
    for (lane, step), (vel, flam) in hits.items():
        loud = vel >= ACCENT_VELOCITY
        if is_909:
            out[lane][step] = ("F" if loud else "f") if flam else ("X" if loud else "x")
        else:
            out[lane][step] = "x"
        if loud:
            out["ac"][step] = "X" if is_909 else "x"
    return {lane: "".join(out[lane]) for lane in lanes}


def convert_file(path: Path, rel: str, stats: Counter):
    """All patterns of one MIDI file, as bank entries (unslotted)."""
    data = parse_midi(path)
    if data["meter"] != (4, 4):
        stats["files_skipped_meter"] += 1
        return [], {"file": rel, "skip": f"meter {data['meter'][0]}/{data['meter'][1]}"}
    tpq = data["tpq"]
    sixteenth = tpq // 4
    bar_ticks = 4 * tpq
    entries = []
    melodic_tracks = []
    for ti, tr in enumerate(data["tracks"]):
        kind = classify_track(tr["notes"], tr["name"], path.name, rel)
        if kind == "empty":
            continue
        if kind == "drum":
            stats["drum_tracks"] += 1
            bars = defaultdict(list)
            for n in tr["notes"]:
                bars[n.start // bar_ticks].append(n)
            for bar_no in sorted(bars):
                bar_start = bar_no * bar_ticks
                for gm_map, lanes, device in (
                        (GM_808, LANES_808, "808"), (GM_909, LANES_909, "909")):
                    lanes_out = lanes_drum_bar(
                        bars[bar_no], bar_start, sixteenth, gm_map, lanes, stats)
                    if lanes_out is None:
                        continue
                    entries.append({
                        "device": device,
                        "name": f"{path.stem} bar {bar_no + 1}",
                        "source": {"file": rel, "bar": bar_no + 1,
                                   "track": tr["name"] or f"track {ti + 1}",
                                   "bpm": data["bpm"], "key": data["key"]},
                        "pattern": {"length": 16, "shuffle": False,
                                    "lanes": lanes_out},
                    })
                    if device == "808":
                        stats["drum_patterns_808"] += 1
                    else:
                        stats["drum_patterns_909"] += 1
        else:
            stats["melodic_tracks"] += 1
            melodic_tracks.append((ti, tr))
    if melodic_tracks:
        # one whole-octave transpose per file: the shift (in octaves) that
        # leaves the fewest notes outside the pattern range, so the mode
        # (pitch classes) is kept; ties go to the shift that centers the
        # file's median pitch on CENTER_PITCH
        pitches = sorted(n.pitch for _, tr in melodic_tracks for n in tr["notes"])
        median = pitches[len(pitches) // 2]
        best_shift, best_key = 0, None
        for shift in range(-48, 49, 12):
            outside = sum(
                1 for p in pitches
                if not (MIDI_C + PATTERN_MIN <= p + shift <= MIDI_C + PATTERN_MAX))
            key = (outside, abs(median + shift - CENTER_PITCH))
            if best_key is None or key < best_key:
                best_shift, best_key = shift, key
        shift = best_shift
        # lead = highest median pitch, bass = lowest; the rest are extras
        ranked = sorted(
            melodic_tracks,
            key=lambda it: sorted(n.pitch for n in it[1]["notes"])[
                len(it[1]["notes"]) // 2],
            reverse=True)
        roles = {}
        for i, (ti, _) in enumerate(ranked):
            roles[ti] = "lead" if i == 0 else ("bass" if i == 1 else "extra")
        for ti, tr in melodic_tracks:
            bars = defaultdict(list)
            for n in tr["notes"]:
                bars[n.start // bar_ticks].append(n)
            for bar_no in sorted(bars):
                bar_start = bar_no * bar_ticks
                steps = steps_303_bar(
                    bars[bar_no], bar_start, sixteenth, shift, stats)
                if steps is None:
                    continue
                stats["patterns_303"] += 1
                entries.append({
                    "device": "303",
                    "role": roles[ti],
                    "name": f"{path.stem} bar {bar_no + 1}",
                    "source": {"file": rel, "bar": bar_no + 1,
                               "track": tr["name"] or f"track {ti + 1}",
                               "bpm": data["bpm"], "key": data["key"]},
                    "pattern": {"length": 16, "shuffle": False, "steps": steps},
                })
    stats["files_converted"] += 1
    return entries, None


SLOT_NAMES = [f"{b}{n}" for b in "ABCD" for n in range(1, 9)]


def curate(entries, stats: Counter):
    """32 patterns per device, round-robin across source packs.

    303-1 takes lead tracks, 303-2 bass tracks; extras fill the leftover
    slots of both. 808/909 take drum patterns (the same conversion in
    both forms). Packs take turns so no single pack owns the bank.
    """
    by_device = {"303-1": [], "303-2": [], "808": [], "909": []}
    lead = [e for e in entries if e["device"] == "303" and e.get("role") == "lead"]
    bass = [e for e in entries if e["device"] == "303" and e.get("role") == "bass"]
    extra = [e for e in entries if e["device"] == "303" and e.get("role") == "extra"]
    # extras fill 303-1 after the leads, then the leftover 303-2 slots
    pool1 = lead + extra
    in_pool1 = {id(x) for x in pool1[:32]}
    pool2 = bass + [e for e in extra if id(e) not in in_pool1]
    by_device["303-1"] = pool1
    by_device["303-2"] = pool2
    by_device["808"] = [e for e in entries if e["device"] == "808"]
    by_device["909"] = [e for e in entries if e["device"] == "909"]

    def pack_of(e):
        return e["source"]["file"].split("/")[1] if "/" in e["source"]["file"] else "?"

    curated = {}
    for device, pool in by_device.items():
        # round-robin by pack, keeping file order inside a pack
        packs = defaultdict(list)
        for e in pool:
            packs[pack_of(e)].append(e)
        order = []
        while len(order) < len(pool):
            progressed = False
            for pack in sorted(packs):
                if packs[pack]:
                    order.append(packs[pack].pop(0))
                    progressed = True
            if not progressed:
                break
        picked = order[:32]
        stats[f"curated_{device}"] = len(picked)
        stats[f"left_out_{device}"] = len(order) - len(picked)
        for slot, e in zip(SLOT_NAMES, picked):
            curated.setdefault(device, {})[slot] = e
    return curated


def demo_song_json(curated):
    """The song-v1 document: the curated patterns, one per bar in song mode."""
    patterns = {}
    for device, slots in curated.items():
        patterns[device] = {
            slot: e["pattern"] for slot, e in slots.items()}
    song = {"303-1": {}, "303-2": {}, "808": {}, "909": {}}
    n_bars = max(len(slots) for slots in curated.values())
    for bar in range(n_bars):
        pos = f"{bar + 1}.1"
        for device in ("303-1", "303-2", "808", "909"):
            slots = sorted(curated.get(device, {}))
            if bar < len(slots):
                song[device][pos] = {"pattern": slots[bar]}
    info_lines = ["Demo: patterns from Elton's Hard Techno MIDI library.",
                  "One pattern per bar, in slot order (A1..D8)."]
    for device, slots in curated.items():
        info_lines.append(f"{device}: " + ", ".join(
            f"{slot}={e['name']}" for slot, e in sorted(slots.items())))
    return {
        "$schema": "https://pingw33n.github.io/OpenRB-338/schema/song-v1.json",
        "info": {"title": "Hard Techno MIDI Demo",
                 "text": "\n".join(info_lines)[:400]},
        "global": {"mode": "song", "tempo": 160, "shuffle": 64,
                   "loop": {"on": True, "start": "1.1",
                            "end": f"{n_bars + 1}.1"}},
        "patterns": patterns,
        "song": song,
    }


def main(argv):
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("midis", nargs="+", help="MIDI files (or dirs) to convert")
    ap.add_argument("--out", required=True, help="output directory")
    ap.add_argument("--rel-base", default="", help="strip this prefix from source paths")
    args = ap.parse_args(argv)
    files = []
    for item in args.midis:
        p = Path(item)
        if p.is_dir():
            files += sorted(p.rglob("*.mid")) + sorted(p.rglob("*.midi"))
        else:
            files.append(p)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    stats: Counter = Counter()
    skipped = []
    all_entries = []
    for path in sorted(files):
        rel = str(path)
        if args.rel_base and rel.startswith(args.rel_base):
            rel = rel[len(args.rel_base):].lstrip("/")
        try:
            entries, skip = convert_file(path, rel, stats)
        except Exception as exc:  # a broken MIDI must not stop the bank
            stats["files_failed"] += 1
            skipped.append({"file": rel, "skip": f"parse error: {exc}"})
            continue
        if skip:
            skipped.append(skip)
        all_entries.extend(entries)
    stats["files_seen"] = len(files)
    stats["entries_total"] = len(all_entries)
    curated = curate(all_entries, stats)
    bank_full = {"generated_by": "tools/midi_to_patterns.py",
                 "entries": all_entries, "skipped": skipped}
    bank = {"generated_by": "tools/midi_to_patterns.py",
            "entries": [
                {"slot": f"{device}/{slot}", "device": device,
                 "name": e["name"], "source": e["source"],
                 "pattern": {"device": device.replace("303-1", "303").replace("303-2", "303"),
                             **e["pattern"]}}
                for device, slots in curated.items()
                for slot, e in sorted(slots.items())]}
    (out / "factory-bank-full.json").write_text(json.dumps(bank_full, indent=1))
    (out / "factory-bank.json").write_text(json.dumps(bank, indent=1))
    (out / "demo-hard-techno.json").write_text(
        json.dumps(demo_song_json(curated), indent=1))
    (out / "conversion-stats.json").write_text(json.dumps(dict(stats), indent=1))
    print(json.dumps(dict(stats), indent=1, sort_keys=True))
    if skipped:
        print(f"skipped files: {len(skipped)} (see factory-bank-full.json)")


if __name__ == "__main__":
    main(sys.argv[1:])
