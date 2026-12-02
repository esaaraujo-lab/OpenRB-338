# t8 — the 3-M4T1C sampler (state)

- Engine: `orb-engine::studio`, ported from ACID RECALL (commits 051ed06..441f1bd, a67faa0).
  8 lanes, AutoCut chop 8/16/32/64, the bus goes through the shared PCF/COMP; the Studio frame
  hooks are wired (`frame/mod.rs`), the engine tests include the studio suite (green).
- UI: the row is the panel's full width (624×115 at x=0, commit 4702f43), in the 909's look:
  lane pads 1–8, LOAD, wave screen (the app paints the lane's envelope into `ondamoler.wave`),
  MODE (one shot / auto cut / gate / loop), CHOP (8/16/32/64), 8 knobs (LEVEL…BEAT), REV,
  WARP, 16 step keys of the selected lane, mixer5 strip composed over the right part.
- The UI's state is the source of truth: `Panel::sampler_settings()` builds the whole
  `studio::Settings` box on every Edit and the audio side swaps it whole.
- LOAD: native = `rfd` dialog + decode thread; web = browser picker (`Pick::Sample`) or a
  dropped audio file → `audio_file::Wave::decode` → `App::studio_wave_done` → `StudioSample`
  → remote player encodes (frames as f32 pairs) → the worklet applies (ddda98e). Auditions go
  through `StudioAudition`.
- What remains in T8 (as of 2026-12-02): the lane sequence's bar pages beyond one bar (the
  engine takes up to 64), the mixer5 meter's feed, the RBS persistence of the row's state
  (T3's RKIT chunk covers kit and should cover the sampler too), the owner's Windows smoke
  test of the standalone build, and the note editor (T9's rule).
- Generated assets: `assets/ui/{bg_ondamoler.svg,layout.tsv,panel.svg,preview/*}` come from
  the generator — edit `crates/orb-ui-art/src/{parts.rs,layout.rs}`, then
  `cargo run -p orb-ui-art -- gen && -- check`. Never hand-edit the TSV/SVGs.
