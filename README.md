<p align="center">
  <img src="assets/readme/logo.webp" alt="Reborn 338" width="378">
</p>

<div align="center">

# Reborn 338

</div>

<p align="center">
  <a href="https://github.com/esaaraujo-lab/Reborn-338/releases"><b>Download</b></a>
</p>

Reborn 338 is a rebranded fork of OpenRB-338 (by pingw33n) — a reimplementation of
[ReBirth RB-338](https://en.wikipedia.org/wiki/ReBirth_RB-338), the 1997 software synth of two
303 bass lines, an 808 and a 909, for today's macOS, Linux and Windows — with MIDI Clock sync
(master/slave) and the Standard Mapping (MIDI control of the panel) added to the standalone app
by Black Tie.

## Features

- **Sounds exactly like the original.** The audio engine was rebuilt from ReBirth 2.01 to the
  bit. A song's exported loop equals the original's "Export Loop as Audio File" byte for byte. This
  is tested on over 5,000 songs, 3,054 of them on 135 third-party mods.
- **The whole machine on screen:** the two 303s, the 808 and the 909, the mixer, the delay,
  distortion, PCF and compressor, with pattern and song mode, the loop, shuffle and recording.
- **A scalable vector-graphics panel** in the original's layout and look, drawn from scratch,
  that stays sharp at any window size and pixel density.
- **A classic theme:** View > Classic / Modern switches the standalone's panel to the loaded
  mod's original panel art, fully playable, with a short crossfade between the two.
- **Songs:** opens ReBirth 2.x songs (`.rbs`, RBS 4.0 to 4.2) and ReBirth 1.x songs, and saves
  RBS 4.2 files that the original opens. File > Info shows and edits the song's title, text, web
  page and copyright.
- **Mods:** plays the drum samples of ReBirth mods (`.rbm`), chosen per song, with the mod's
  startup sound. The standard kit is built in, so no file of the original is needed.
- **Audio export** of the loop to WAV, FLAC or Ogg Vorbis.
- **Plays from the computer keyboard:** program the synths and select patterns without a mouse
  (Help > Keyboard Shortcuts).
- **Pattern commands:** cut, copy, paste and duplicate a pattern, with one level of undo (the
  Edit menu).
- **MIDI Clock sync and the Standard Mapping** (added by Black Tie): the standalone follows an
  external MIDI Clock (slave) or sends one (master), and CC 7-127 plus notes drive the whole
  panel — the two 303s, the 808, the 909, the mixer and the effects — exactly as ReBirth's
  Standard MIDI Mapping (see [docs/standard_midi_mapping.md](docs/standard_midi_mapping.md)). Two
  Reborn 338 instances sync over MIDI: one sends clock, the other follows.
- **A VST 3 instrument plugin** with the same engine and panel (see The plugin below).
  Besides the Mix it has outputs for the 303-1, 303-2, 808 and 909, tapped like ReBirth's
  ReWire channels, after each channel's effects and before its level and pan.
- **`orb`, a command-line tool,** to work with songs and mods from the terminal:
  - `orb render`: render a song's loop to WAV, FLAC or Ogg, far faster than real time (a
    five-minute song takes about a second and a half);
  - `orb-play` (also `orb play`, which runs it from the folder of `orb`): play a song without
    the UI. `orb` itself uses no audio output, so it runs on a server or in a container;
  - `orb info`: print a song's facts (format, title, mod, tempo, loop), also as JSON;
  - `orb to-json` and `orb from-json`: a song as readable, editable JSON and back
    (`orb help song-json`);
  - `orb mod`: recrypt mods, and unpack a mod to a folder or pack one from it.
- **Packages** for macOS (Apple silicon and Intel), Windows (x64 and ARM64) and Linux (x86_64 and
  ARM64).

## Not implemented

- ReWire.
- Mod themes other than the classic panel: a mod's panel art is drawn as it is, with no
  higher-resolution sets.
- The original's other Edit menu functions on patterns (clear, shift, randomize and the like).
- The original's preferences and its Windows menu.
- Export to AIFF (use WAV, FLAC or Ogg).

## The plugin

Reborn 338 also comes as an instrument plugin in the VST 3 format (`OpenRB-338.vst3`), with the
same engine and panel inside a DAW. Quick start step 2 installs it;
[docs/plugin_usage.md](docs/plugin_usage.md) is the guide to its modes and MIDI mappings (also
in the plugin: Help > Plugin Usage), and docs/plugin.md describes how it works.

## Quick start

1. **Download** the standalone archive for your system from
   [Releases](https://github.com/esaaraujo-lab/Reborn-338/releases):

   | System | File |
   |---|---|
   | Windows, x64 | `Rebirth-<version>-x86_64-pc-windows-msvc.zip` |
   | macOS, Apple silicon | `Rebirth-<version>-aarch64-apple-darwin.tar.gz` |
   | macOS, Intel | `Rebirth-<version>-x86_64-apple-darwin.tar.gz` |

   Each archive holds Reborn 338 (the app — `OpenRB-338.exe` on Windows, `Rebirth.app` on macOS),
   `orb` (the command line) and `orb-play` (its player), plus `LICENSE` and `README.txt`. It is
   the standalone-only build — no VST3 plugin. The standard drum kit is built in, so no file of
   the original program is needed.

2. **Run it.** The binaries are not signed, so the first start needs your permission:
   - **macOS:** open the `.tar.gz` and drag `Rebirth.app` to Applications (or run it in place).
     macOS refuses the unsigned app the first time: System Settings > Privacy & Security > Open
     Anyway, or `xattr -dr com.apple.quarantine /path/to/Rebirth.app`.
   - **Windows:** unzip and run `OpenRB-338.exe`. SmartScreen says "Windows protected your PC" —
     More info > Run anyway. If it exits silently on a PC with an Intel GPU (a crash in Intel's
     Vulkan driver), set `WGPU_BACKEND=dx12` (e.g. `set WGPU_BACKEND=dx12` in `cmd`, then start
     `OpenRB-338.exe`); the build uses DX12 on Windows by default.

3. **Point it at your songs and mods.** ReBirth songs (`.rbs`) and mods (`.rbm`) from the
   community work as they are. File > Open... opens the file browser; Mods > Choose File...
   picks a mod. Mods must be recrypted to load (see `orb mod recrypt` below); the mods of the
   community collections already are.

6. **Play:** press Play, or Space.

## Making mods work in Reborn 338

The mods of the [mod collection](https://github.com/pingw33n/rb-mods) already work: open them
as they are.

Other mods need one step first. A ReBirth mod's samples are encrypted with a key that ReBirth
reads from `RB20FUL.DAT`, a file on the ReBirth CD. Instead of making you keep that file around,
Reborn 338 carries the small part of the key that mods use, and needs mods re-encrypted with that
part. `orb mod recrypt` does this:

```sh
# one mod
orb mod recrypt --rb20ful RB20FUL.DAT MyMod.rbm -o MyMod-recrypted.rbm

# every mod of a folder, into another folder
orb mod recrypt --rb20ful RB20FUL.DAT ~/Mods -o ~/Mods-recrypted

# the key read straight from the ReBirth CD image
orb mod recrypt --iso "ReBirth.iso" ~/Mods -o ~/Mods-recrypted
```

Recrypting changes nothing else in the mod: its samples, panel pictures and text stay as they
were. The recrypted file is still a complete mod, and the original ReBirth opens it as before.
`RB20FUL.DAT` must be the one of the 2001 reissue CD (its checksum is checked). A mod that is
already recrypted is only checked and copied.

## Building

See [docs/building.md](docs/building.md).

## License

Reborn 338 is free software under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-only).

Copyright (C) 2026 Black Tie. Reborn 338 is a rebranded fork of OpenRB-338, Copyright (C) 2026 the
OpenRB-338 authors (pingw33n), on which it is based and to which it owes its audio engine, UI and
file formats. The MIDI Clock sync (master/slave) and the Standard Mapping in the standalone app
are © 2026 Black Tie.

The Windows x86_64 build can play through ASIO drivers, with Steinberg's ASIO SDK under the GPL
Version 3 option of its license ([third_party/asiosdk](third_party/asiosdk/README.md)).
ASIO is a trademark and software of Steinberg Media Technologies GmbH.

ReBirth RB-338 is a trademark of Propellerhead Software (now Reason Studios). “Reason” is a
trademark of Reason Studios. Reborn 338 is not affiliated with or endorsed by them. The built-in standard kit (`assets/Standard.rbm`) holds
ReBirth's own drum samples and panel pictures. See [assets/README.md](assets/README.md). The
panel's labels are outlines of the Inter typeface (SIL Open Font License 1.1,
[crates/orb-ui-art/fonts/LICENSE.txt](crates/orb-ui-art/fonts/LICENSE.txt)).
