#!/usr/bin/env python3
"""Catalog the rb-songs collection by style (task-340).

Reads the published web index (the same `index.json` the radio mode uses) and
groups the songs the radio can play (song mode, loop on, loop of 1 to 16 minutes)
by their inferred style. The .rbs format has no genre field, so the style is
INFERRED, never a fact of the file, with the same rules as `Song::style` in
`crates/orb-ui/src/collection.rs` (keep the two in sync):

1. the song's folder first (the curated packs): AcidPack/ChemicalPack -> Acid,
   TrancePack -> Trance, dnbPack -> Drum & Bass, EuroPack -> House (eurodance),
   FreestylePack -> Other;
2. whole words of the title and file name ("psy" must not match "gypsy", "dub"
   not "dubai"): acid techno -> Acid Techno, acid -> Acid, detroit -> Detroit
   Techno, minimal -> Minimal Techno, hard techno -> Hard Techno, melodic ->
   Melodic Techno, dub -> Dub Techno, techno -> Techno, trance/goa/psy ->
   Trance, progressive -> Trance, house/disco/funk -> House, electro -> Electro,
   dnb/jungle/drum and bass -> Drum & Bass, hardcore/gabber -> Hardcore,
   tribal -> Techno, ambient/chill -> Ambient;
3. the tempo band, weakest signal: 165-200 BPM -> Drum & Bass, 155-165 ->
   Hardcore, 140-155 -> Trance, 125-140 -> Techno, 100-125 -> House,
   60-100 -> Ambient; anything else (no tempo, absurd tempo) -> Other.

The "folders by style" are virtual: no .rbs is copied anywhere (third-party
copyright — the collection is pingw33n/rb-songs, songs by their authors). This
writes only the catalog (paths by style) and the method counts.

Usage:
    python3 tools/catalog_rbs_by_style.py [--index URL-or-path] [--out PATH]
Defaults: the published index, tools/rbs-catalog-by-style.json next to this script.
"""

import argparse
import json
import re
import sys
import urllib.request
from collections import Counter, defaultdict
from datetime import datetime, timezone

INDEX_URL = "https://esaaraujo-lab.github.io/Reborn-338/web/index.json"
RANDOM_MIN_SECS = 60.0
RANDOM_MAX_SECS = 960.0

# the techno family (the filter's `Techno` takes every one of these)
TECHNO_FAMILY = {
    "Techno",
    "Acid Techno",
    "Detroit Techno",
    "Minimal Techno",
    "Hard Techno",
    "Melodic Techno",
    "Dub Techno",
}

# folder (pack) rules, in order: substring of the lowercased dir
PACK_RULES = [
    ("acidpack", "Acid"),
    ("chemicalpack", "Acid"),
    ("trancepack", "Trance"),
    ("dnbpack", "Drum & Bass"),
    ("europack", "House"),
    ("freestylepack", "Other"),
]

# title/file-name rules, in order: whole words (the haystack is padded with a
# space and non-alphanumeric is a space, so " psy " never matches "gypsy")
TITLE_RULES = [
    (" acid techno ", "Acid Techno"),
    (" techno acid ", "Acid Techno"),
    (" acid ", "Acid"),
    (" detroit ", "Detroit Techno"),
    (" minimal ", "Minimal Techno"),
    (" hard techno ", "Hard Techno"),
    (" hardtechno ", "Hard Techno"),
    (" melodic ", "Melodic Techno"),
    (" dub ", "Dub Techno"),
    (" techno ", "Techno"),
    (" trance ", "Trance"),
    (" goa ", "Trance"),
    (" psy ", "Trance"),
    (" progressive ", "Trance"),
    (" house ", "House"),
    (" disco ", "House"),
    (" funk ", "House"),
    (" electro ", "Electro"),
    (" dnb ", "Drum & Bass"),
    (" jungle ", "Drum & Bass"),
    (" drum and bass ", "Drum & Bass"),
    (" drum bass ", "Drum & Bass"),
    (" hardcore ", "Hardcore"),
    (" gabber ", "Hardcore"),
    (" tribal ", "Techno"),
    (" ambient ", "Ambient"),
    (" chill ", "Ambient"),
]

# tempo band rules, in order: (low, high, style), weakest signal
BPM_RULES = [
    (165.0, 200.0, "Drum & Bass"),
    (155.0, 165.0, "Hardcore"),
    (140.0, 155.0, "Trance"),
    (125.0, 140.0, "Techno"),
    (100.0, 125.0, "House"),
    (60.0, 100.0, "Ambient"),
]


def infer_style(dir_path, title, file_name, tempo_bpm):
    """(style, method): method is dir, title, bpm or other."""
    d = dir_path.lower()
    for needle, style in PACK_RULES:
        if needle in d:
            return style, "dir"
    hay = " " + re.sub(r"[^a-z0-9]+", " ", (file_name + " " + (title or "")).lower()) + " "
    for needle, style in TITLE_RULES:
        if needle in hay:
            return style, "title"
    if tempo_bpm is not None:
        if 165.0 <= tempo_bpm <= 200.0:
            return "Drum & Bass", "bpm"
        for low, high, style in BPM_RULES[1:]:
            if low <= tempo_bpm < high:
                return style, "bpm"
    return "Other", "other"


def is_radio_ok(row, cols):
    """The same rule as PlayFacts::is_radio_ok: song mode, loop on, loop 1-16 min."""
    if row[cols["mode"]] != "song" or row[cols["loop_on"]] != 1:
        return False
    tempo = row[cols["tempo_bpm"]]
    bars = row[cols["loop_bars"]]
    if not tempo or not bars:
        return False
    secs = bars * 240.0 / tempo
    return RANDOM_MIN_SECS <= secs <= RANDOM_MAX_SECS


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--index", default=INDEX_URL, help="index.json URL or path")
    ap.add_argument("--out", default=None, help="catalog JSON to write")
    args = ap.parse_args()

    if args.index.startswith(("http://", "https://")):
        # the index is ~1 MB; a dropped connection mid-body is retried, then curl
        # (urllib stalls on this host in the sandbox, curl does not)
        index = None
        last = None
        for _ in range(3):
            try:
                with urllib.request.urlopen(args.index) as r:
                    index = json.loads(r.read())
                break
            except Exception as e:  # IncompleteRead, URLError, ...
                last = e
        if index is None:
            import subprocess

            try:
                out = subprocess.run(
                    ["curl", "-fsSL", args.index],
                    capture_output=True,
                    timeout=120,
                    check=True,
                )
                index = json.loads(out.stdout)
            except Exception:
                raise last
    else:
        with open(args.index, encoding="utf-8") as f:
            index = json.load(f)

    cols = {name: i for i, name in enumerate(index["song_columns"])}
    dirs = index["song_dirs"]
    catalog = defaultdict(list)
    method = Counter()
    style_count = Counter()
    total = 0
    radio_ok = 0
    for row in index["songs"]:
        total += 1
        if not is_radio_ok(row, cols):
            continue
        radio_ok += 1
        dir_path = dirs[row[cols["dir"]]]
        style, how = infer_style(
            dir_path,
            row[cols["title"]],
            row[cols["file"]],
            row[cols["tempo_bpm"]],
        )
        catalog[style].append(f"{dir_path}/{row[cols['file']]}")
        method[how] += 1
        style_count[style] += 1

    out = args.out or __file__.replace("catalog_rbs_by_style.py", "rbs-catalog-by-style.json")
    data = {
        "_meta": {
            "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "index": args.index,
            "songs_repo": index["songs_repo"]["name"],
            "total_songs": total,
            "radio_ok_songs": radio_ok,
            "method": dict(method),
            "note": "Style is inferred (folder, title, tempo), not a fact of the file. "
            "The lists hold the radio-ok songs only: what the radio can pick.",
        },
        "styles": {style: sorted(catalog[style]) for style in sorted(catalog)},
    }
    with open(out, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=1, ensure_ascii=False)
        f.write("\n")

    print(f"{total} songs in the index, {radio_ok} radio-ok")
    for style in sorted(style_count, key=lambda s: -style_count[s]):
        fam = " (techno family)" if style in TECHNO_FAMILY else ""
        print(f"  {style_count[style]:5d}  {style}{fam}")
    print(f"by method: {dict(method)}")
    print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
