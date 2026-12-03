# The community skins' sprites (assets/ui/skins)

The four skin packs the owner uploaded on 2026-12-03 (ReBirth community skins in the
`Script` skin format: one `Script.xml`/`ScriptViewCommon.xml` per machine plus PNG sprite
strips) live unpacked at `work/skins-src/{909,808,707,303}` (not in the repo) — the packs
hold the 909, the 808, a TR-707 and a TB-303 set. The strips the fork curates are copied
here, under `assets/ui/skins/<machine>/`, and slice into panel parts through the art
generator (`orb-ui-art`).

## What the pipeline does with them

- The app's SVG rasterizer (resvg) gained the `raster-images` feature: a part may embed a
  raster frame as a data URI (`<image href="data:image/png;base64,...">`).
- `orb-ui-art` slices a strip into frame parts at generation time (PNG in, one part per
  frame, re-encoded): the first of these is `knob_909s` — 65 frames of the 909 skin's
  small knob (`assets/ui/skins/909/knobS.png`, 3250x50). The frame index follows
  `behavior::knob_angle` (frame 0 at the full left, 32 up, 64 full right), the paint is
  `skin::svg.rs`'s knob branch: frames when `{part}_0` exists, body+pointer otherwise.
- The 3-M4T1C row's own FX plates (S·PCF, S·DLY) use the design `KNOB_909S`.

## The full strip inventory (what each pack offers, by its best use)

| Material | Frames | Best use |
| --- | --- | --- |
| `knobS` (all packs) | 61-65 x 32-50px | the small knobs (the S plates today) |
| `knobM`/`knobL` | 61-65 x 60-134px | the 303/808/909s' big knobs |
| `knob11steps` (808) | 11 x 72px | the instrument selector knob |
| `buttonStep` (909) | 22 x 48px | the step keys with their lights |
| `buttonStep{White,Orange,Yellow,Lightorange}` (808) | 8 x 64px | the 808's step keys |
| `buttonStep{D,L,S,U}` (303) | runs x 18-26px | the 303's small step keys |
| `buttonRed/Green/Orange A..H` | 4-6 x 28-48px | the run/bank buttons |
| `buttonStart` | 134x192 / 404x102 | START/STOP |
| `matrixDot`, `lcdDot`, `lcdLine` (707) | dots | LCD displays |
| `panelBase{Compact,Expand}` | 1600x596-940 | the machines' full plate textures |
| `panel707Base{Original,Aged}` | 1600x930 | the 707's plate, with an aged variant |
| `slider`, `sliderS`, `level` | tracks/thumbs | faders |

The whole packs are the owner's material; the curated copies in `assets/ui/skins` are the
only ones the build reads. The `Script.xml` files (317KB each) are the skins' own layout
definitions — reference material, not used by the generator.
