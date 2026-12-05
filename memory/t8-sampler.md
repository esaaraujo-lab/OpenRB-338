# t8 — the 3-M4T1C sampler (state)

The 3-M4T1C is a second TR-909 whose voice is a sample, not a synthesis
(Elton, 2026-12-05 03:23; plan `memory/sampler-909-plano.md`, branch
`sampler-909-engine`). The old sampler by slices is dead: no `Mode`,
`slices`, `warp`, `gater` or per-lane sidechain in the code or the UI.

- Engine: `orb-engine::studio::sampler`, rewritten (Steps 0–1). 11 lanes
  (BD SD LT MT HT RS CP CH OH CC RC) + the AC column, a bank of 32 patterns
  in 909 form (32 × 194 bytes: shuffle flag + length + 16 steps × 12
  columns), the 909's 33 parameter bytes (LEVEL/TUNE/DECAY, FLAM, ACCENT);
  accent 0.8/2.0 and flam equal a live `Tr909` (equality test, 8 cases);
  a lane without a sample is silence. `Settings` carries
  `sampler_patterns`/`sampler_params`/`sampler_pattern`; the frame passes
  the song's shuffled tick to the sampler, so a shuffled pattern swings
  (commit `59a4547`). Tests: `studio` 44/44, engine lib 313.
- UI: the panel is the 909's geometry (366×115, 16 step keys, PATTERN
  1–8/BANK/SHUFFLE/STEPS, two rows of small knobs) in the sampler's own
  dark + green-wave identity, never the 909 industrial gunmetal+orange
  (commit `e7f4d92`). 11 lane pads + AC, LOAD per lane (native picker,
  web pick/drop), the wave screen paints the selected lane's sample whole
  (no slices, no trim), knobs LEVEL/TUNE/DECAY per instrument (25 knobs;
  CH/OH share the 909's single `hh_level`). PCF left and DELAY right stay.
  The classic skin is frozen (15b3197, no sampler row): only the modern
  changes.
- State owner: the document/model is the source of truth
  (`Panel::sampler_patterns`, `sampler_pattern`/`sampler_bank`,
  `sampler_samples: [Option<SampleRef>; 11]` with the original bytes;
  `SAMPLER_KNOB_BYTES` table + `Panel::sampler_params()`); `Settings`
  stays the box that travels to the audio, built from the panel
  (`App::sampler_settings()`). The shuffled tick fix and the panel are
  Step 2.
- Rack: fixed (Step 3, commit `6161edf`). No `+` button (`rack.add`), no
  Add instrument menu, no `App::add_module`, no `Cmd::AddModule` — for any
  kind. Duplicate/remove/collapse stay; duplicate of a fixed row is
  disabled (its copy would be a new machine). Songs with extra modules
  still load; the tests put those modules in place directly
  (`present_module` + the now-public `reset_next_module_id`).
- Persistence: the `SMPL` chunk v1 (Step 4, commit `410e0db`), in the
  RACK/RGEN pattern (`crates/rbs/src/lib.rs`: tag `SMPL`, `u16` version,
  `Song.smpl: Option<Smpl>`, tolerant parse, write only when present):
  32 patterns + 33 param bytes + per lane name/format/original bytes.
  `document::smpl_of` builds it (None when the sampler is empty, so an old
  song stays byte-identical); `Panel::apply_smpl`/`clear_sampler` load it
  back (a lane over the 16 MiB cap is skipped with a warning, never a
  failed load); `adopt_as` decodes each lane into the player and the wave
  screen. Tests: rbs 40 passed (3 new SMPL tests) + corpus 4 passed.
- Export: File > Export Standard .rbs (Step 5, commit `6f57514`) strips
  every fork chunk (RKIT, RACK, RFXD, RGEN, SMPL, OGEN) after compose, so
  the four devices stay byte-identical and a plain ReBirth opens the file.
  The export changes neither the song's file nor its modified flag.
- What remains: the selected sampler pattern is not persisted (SMPL v1
  carries patterns, params and samples only; a load starts at pattern 0);
  the plugin's `adopt_as` returns before the SMPL apply, so a song opened
  in the plugin does not load the sampler's state yet; the sampler has no
  MIDI event yet (MIDI front: channel 5 notes are discarded until the
  sampler front wires it).
- Generated assets: `assets/ui/{bg_ondamoler.svg,layout.tsv,panel.svg,preview/*}` come from
  the generator — edit `crates/orb-ui-art/src/{parts.rs,layout.rs}`, then
  `cargo run -p orb-ui-art -- gen && -- check`. Never hand-edit the TSV/SVGs.
