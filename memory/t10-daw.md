# t10 — the sampler inside the rack + its own FX + the modular DAW arc (plan)

## T10.1 — the layout: the row becomes the machines' plate (the owner's order)

The 3-M4T1C row is the odd one: `bg_ondamoler` is 624×115 at x=0, so it runs over both wood
borders (`wood_left` 0..8, `wood_right` 608..616) and leaves the right column's y 510..625
blank (below `comp`, x 526..616). Every machine plate is 366×115 at x=90, the mixer strips
at 456, the FX column at 526. The fix, all in `crates/orb-ui-art/src/{layout.rs,parts.rs}`
(never hand-edit the TSV/SVGs; `cargo run -p orb-ui-art -- gen && -- check`):

1. `bg_ondamoler` → 366×115, section at (90.0, 510.0) — the tr909's grid, inside the wood.
2. Re-flow the content (current → new, plate-local x):
   - header chip 6.4 (keep); lane pads `76+20i` → `64+18i`; LOAD 240 → 200 (label follows);
   - wave screen 300 wide → 148 (6.0, 20.0), the app's envelope painting follows
     `ondamoler.wave`'s rect (`layout.tsv` row, `crates/orb-ui/src/model.rs` reads it);
   - MODE stack 316 → 162, CHOP stack 392 → 252 (labels `351.5/427.5` → `197.5/287.5`);
   - knobs `6+25i` → `6+22i` (labels follow), REV 218 → 190, WARP 252 → 222;
   - `STEP_X0_S3M` 6.0 stays, `STEP_DX_S3M` 27.5 → 18.6 (16 keys = 297.6, inside 366);
   - `STEP_Y_S3M` 95.5 stays (the knobs' row ends before it).
3. The right column at y 510..625: two half-height FX plates in the 526 column's language:
   `s3m_pcf` at (526.0, 510.0) and `s3m_delay` at (526.0, 568.0), each ~88×55: an
   `fx_header` lamp + meter, one display + arrows for the PCF's pattern, and 4 mini faders
   (freq/q/amt/dec) for the PCF, pan/feedback knobs + a steps display for the delay —
   drawn like `bg_pcf`/`bg_delay` but half height (new parts `bg_s3m_pcf`, `bg_s3m_delay`
   in parts.rs, composed after bg_mixer_5).
4. mixer5 stays at (456.0, 510.0) — already the machines' pattern. The wood does not move.
5. Update `layout_has_every_control`'s count (+ the new controls), the `ondamoler.*` ids
   the tests click (they read positions from the layout, so the move is safe), and
   regenerate: `cargo run -p orb-ui-art -- gen && -- check`, then the native orb-ui suite.

## T10.2 — the engine: the sampler's own PCF (and delay), interlinked to the master

Today the sampler bus goes through the SHARED PCF/COMP (`orb-engine::studio`; see
t8-sampler). The owner wants the sampler's own devices, feeding the master chain:

1. `orb-engine/src/studio/`: `SamplerBusSettings` gains `pcf: bool` + the PCF's params
   (freq, q, amt, dec — the master's four, static, no pattern at first) and `delay: bool`
   + pan/feedback/steps. `Settings` derives serde, so the web path carries them for free
   (the wire's JSON crosses whole; no wire.rs change).
2. The bus path in the studio frame hooks (`frame/mod.rs`): bus → sampler PCF (reuse
   `pcf::Pcf`, one instance in the studio, params set from Settings on swap) → sampler
   delay (reuse `delay.rs`) → the shared COMP → master — the same tap point as today, so
   the export keeps carrying the samples (already true; the FX now shape it).
3. The PCF's pattern clock: sync to the transport like the master's PCF (task-226's
   lookahead rules apply to the worklet too); start static, then the pattern.
4. Engine tests: the studio suite grows the two devices (on/off, params audible, the bus
   still sums to the master, no allocation in the process path).

## T10.3 — the UI wiring

`Panel::sampler_settings()` builds the whole Settings box per Edit (t8-sampler): the new
plates' controls join it (`s3m_pcf.on/freq/q/amt/dec`, `s3m_delay.on/steps/pan/feedback`),
the plate lamps light from the settings, the mixer5 strip's `pcf`/`delay` radios select
the row's focus. The web needs nothing new (Settings JSON crosses; the worklet applies
whole).

## T10.4 — the modular DAW arc (after T10.1-3, staged like T9)

- T10.5 rack slots (T9.1's engine work): the frame holds N devices instead of the fixed
  303/303/808/909/sampler; a song's `RACK` chunk lists `{kind, mixer_channel, banks}`.
- T10.6 per-device FX inserts: today's per-machine `pcf`/`dist`/`comp` radios on each
  mixer strip become real insert chains (device → its FX → bus), the FX column shows the
  selected device's chain — the rack becomes modular, the FX column follows the selection.
- T10.7 routing: a per-device output matrix (direct/insert/send), stems on export per
  device, the master chain last.
- T10.8 persistence: the song carries the rack (RKIT covers the kit; the sampler's state
  rides T3's chunk), so a saved song restores the rack, the FX and the samples.
- T10.9 the shell: the app's panel becomes a host that renders N machine rows from the
  song's rack (the UI's `Machine::ALL` static list dissolves), one mixer strip per slot.
