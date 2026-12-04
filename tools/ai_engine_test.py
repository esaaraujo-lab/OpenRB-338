#!/usr/bin/env python3
"""Tests for tools/ai_engine.py (run: python3 tools/ai_engine_test.py)."""

import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))

import ai_engine  # noqa: E402
import rbs  # noqa: E402


class TestAiEngine(unittest.TestCase):
    def test_deterministic(self):
        a, _, _, _, _ = ai_engine.build_song_bytes(seed=42)
        b, _, _, _, _ = ai_engine.build_song_bytes(seed=42)
        self.assertEqual(a, b, "same seed, same song bytes")

    def test_different_seeds_differ(self):
        a, _, _, _, _ = ai_engine.build_song_bytes(seed=1)
        b, _, _, _, _ = ai_engine.build_song_bytes(seed=2)
        self.assertNotEqual(a, b)

    def test_notes_in_scale(self):
        for style, key in (("acid", "A"), ("house", "C"), ("techno", "F#")):
            patterns, _, _, _ = ai_engine.gen_track(style=style, key=key, seed=7)
            scale = set(ai_engine.SCALES[ai_engine.STYLES[style]["scale"]])
            root = ai_engine.KEYS.index(key)
            for pat in patterns:
                for s in pat["steps"]:
                    if s["rest"]:
                        continue
                    semi = s["note"] + (12 if s["up"] else 0) - (12 if s["down"] else 0)
                    self.assertIn((semi - root) % 12, scale,
                                  "%s %s: note %d off scale" % (style, key, semi))
                    self.assertLessEqual(s["note"], 12)

    def test_arrangement(self):
        _, arrangement, _, _ = ai_engine.gen_track(bars=16, seed=3)
        self.assertEqual(len(arrangement), 16)
        self.assertTrue(all(0 <= s <= 2 for s in arrangement))
        self.assertEqual(arrangement[7], 2, "bar 8 is the fill")
        self.assertEqual(arrangement[15], 2, "bar 16 is the fill")
        self.assertEqual(arrangement[2], 1, "bar 3 is the variation")

    def test_fill_ends_on_root(self):
        patterns, _, _, _ = ai_engine.gen_track(key="D", seed=5)
        last = patterns[2]["steps"][-1]
        self.assertEqual(last["rest"], 0)
        self.assertEqual(last["accent"], 1)
        semi = last["note"] + (12 if last["up"] else 0) - (12 if last["down"] else 0)
        self.assertEqual(semi, ai_engine.KEYS.index("D"))

    def test_song_validates(self):
        data, _, _, _, _ = ai_engine.build_song_bytes(seed=11)
        song = rbs.Song.parse(data)
        rbs.validate(song)
        self.assertEqual(song.glob.song_mode, 1)
        self.assertEqual(song.glob.tempo, 132000)
        self.assertEqual(song.glob.loop_end, 16 * 768)

    def test_styles(self):
        for style in ai_engine.STYLES:
            _, _, timbre, bpm = ai_engine.gen_track(style=style, seed=1)
            self.assertTrue(0 < bpm <= 200)
            for v in timbre.values():
                self.assertTrue(0 <= v <= 127)


if __name__ == "__main__":
    unittest.main()
