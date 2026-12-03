# t9 — the modular rack, note editors, and the Reason 1.0 plan (opened 2026-12-02)

The owner's ask: "quero poder colocar no rack quantos instrumentos eu precisar, por exemplo
3 303 2 808 1 909 e 1 sampler, e deve estar totalmente integrado"; "todos os novos
instrumentos que criarmos devem ter o editor de notas"; the sampler must get one too; take
Reason 1.0 as the reference for a professional DAW feel. Everything below is a plan until a
commit lands it (then it moves to `memory/state.md` and the ROADMAP).

## What landed: T9.1 Fase 0 (2026-12-03, commits feace3a + f504d95, pushed to main)

The rack's foundation, as amended by the owner's orders of 2026-12-03 17:03/17:21/17:22
(which overrule the PDF plan's fork-state-only rule — see the format section below):

- **Persistence is the song, not only the fork's state**: two new chunks directly under
  `RB40`, after `TRKL`, little-endian and versioned (`u16` version 1). `RKIT` carries the
  fixed 808/909 kit assignment; `RACK` carries the module list (`u8` kind, `u32` id, and
  for a drum machine its kit reference: `u8` kind 0 standard / 1 mod INFO name / 2 user
  folder + a 256-byte Z-string). The `rbs` crate parses them into `Song.rkit`/`Song.rack`
  and writes them back; an unparsable fork chunk is kept as an `Unknown` chunk byte for
  byte (a newer fork's rack survives an older fork's save); a duplicate is an error.
- **The model** (`crates/orb-engine/src/rack.rs`): `ModuleKind` (Tb303, Tr808, Tr909,
  Sampler, Pcf, Delay, Dist, Comp), `KitSource` (Standard, Mod by INFO name, User folder)
  and `ModuleSpec { kind, id, kit }`, with conversions to/from the `rbs` chunk types.
  `validate` drops unset ids (0), dedupes by id and caps the list at 8.
- **The registry**: `build_modules` instantiates each spec from the same device code the
  fixed rack uses (the two 303s are the mold), with a kit resolver per drum spec: the
  resolved set, else the song's kit (ROADMAP 5.2's loader rule), else silent. A built
  module records the set it was built with. The sampler kind builds nothing yet (the
  engine holds a single `Studio`).
- **The frame** holds the built modules (`Frame.modules`, `Frame::set_modules`, a no-op
  when the list is unchanged so a sampler-only settings swap does not reallocate on the
  audio thread). Nothing sounds yet: the block loop still renders only the fixed four
  channels, and an empty list builds nothing — old songs render bit-identically
  (`corpus_golden` green).
- **The wire** needs no new command: the list rides `studio::Settings.modules` (the last
  field, so it sits at the end of the Settings JSON), validated by `Settings::sanitize`
  on every swap; the player's drain arm rebuilds the frame's registry from it.
- **The UI loop**: `App.modules` is the session's list — set from the song's `RACK` chunk
  on open (`adopt_as`, then `studio_start` so the frame builds it at once), reset on New,
  carried into every settings box by `sampler_settings`, and written back by
  `document::compose` (which also writes `RKIT`: from the song's mod, or keeps the
  file's divergent assignment while the mod does not change; no chunk is written when
  there is nothing modular, so an unedited old song stays byte-clean of the extension).
  The fixed pair's kits apply on open (`samples_for`: a divergent `RKIT` composes one
  set from two kits via `SampleSet::composed` — the 808 half, IDs 1000..1024, from one
  kit, the 909 half, 1025..1045, from the other). The plugin's editor gets the same
  loop (`embed_refresh` sets `App.modules` from the song's bytes) — VSTi parity for the
  rack; the plugin still plays its single kit, so a divergent `RKIT` falls back to it
  (recorded gap, Phase 1).
- **Still open (Phase 1+)**: the built modules sounding (transport, mixer strips and
  pattern banks per slot), per-instance kit resolution in the player (the drain passes a
  no-op resolver until the T4 mods library exists), the add/remove/reorder UI (T9.2),
  the `.rbse` open/save/export UI (planned, not implemented — see below), the sampler FX
  plates fix (Task 2, separate).

## The format: one canonical `.rbse` file (owner's decisions 2026-12-03 17:21/17:22)

- **`.rbse` is the fork's working format: a valid `.rbs`** (the same IFF `CAT RB40`
  container) **with the extra chunk** (`RKIT`/`RACK`) carrying the extra modules and the
  mod per instance (808 A, 808 B, 909 A, 909 B, each with its own). One canonical file
  per save — never a `.rbs` + `.rbse` side by side, no divergence.
- **Compatibility**: the ReBirth original must open a `.rbse` with the defaults, no
  error — the extra chunk is ignored by it. **ASSUMPTION, not yet proven**: the format
  spec fixes only the DEVL/TRKL order and says the RB40 order is not fixed, and the
  fork's own loader keeps unknown chunks, but the original has not been seen to skip an
  `RKIT`/`RACK` chunk yet. The compatibility check (open a song with the chunk in the
  original ReBirth 2.01) is required before release; if the original chokes, the fallback
  is the `USRI` spare space (ROADMAP 5.2). If the original's open dialog filters
  `*.rbs` only, renaming `.rbse` → `.rbs` is enough (same bytes).
- **Opening**: the fork opens both `.rbs` and `.rbse`. A standard `.rbs` loads with all
  defaults (no extra modules, Standard kit); a `.rbse` loads the extra modules and each
  instance's mod from the chunk.
- **Exportar .rbs padrão**: a separate action (planned, not implemented) that writes a
  clean `.rbs` — `compose` then the fork's chunks dropped — for sending to the original
  ReBirth, without losing the `.rbse`.
- **Tests that prove it** (rbs + document/menu suites): save with modules+mods →
  reload gives each instance its mod; open the same file through the standard path
  (no chunk) → all defaults; export → the file carries no chunk.

## Dedicated FX rack per instrument (owner's decision 2026-12-03 18:01)

- **Routing (closed).** Each module instance (303, 808, 909, sampler 3-M4T1C, extra
  modules) may have its own dedicated FX rack. If it has one, the instrument routes to
  its dedicated rack and NOT to the Master rack; without one, it uses the Master rack
  (the horizontal top strip) — the default, as before. The dedicated rack has NO master
  outlet and no master volume: its output goes to the Master, and the complete song is
  exported from the Master. Path: instrument → dedicated rack (if any) → Master rack →
  export; without: instrument → Master rack → export.
- **Contents.** Horizontal, same style as the top strip: PCF, Delay, Distortion,
  Compressor + each effect's controls, but WITHOUT the Master section (no master volume,
  no master output). PCF = 4 faders + pattern display + mode switch; Delay = steps
  display + triplet switch + pan/feedback knobs only (same corrections as the top strip
  and the sampler's own plates).
- **UI.** Add (and remove) a dedicated rack per instrument; the rack shows clearly which
  instrument it belongs to (label, e.g. "FX — TR-808"). Proposed placement: a horizontal
  strip directly below its instrument's row — the skin planner (memory/skin-topo-plano.md)
  is measuring this; if it does not fit there, the plan must say so with measurements.
- **Persistence (.rbse).** Save which instruments have a dedicated rack and each effect's
  settings, in the versioned fork chunks (RACK chunk extension or a new chunk — to decide
  at implementation; a newer fork's chunk survives an older fork's save as Unknown). No
  dedicated rack saved = the instrument uses the Master. Old songs without any of this
  sound byte-identical (default path instrument → Master).
- **Engine precedent.** The sampler already has per-instrument FX (own_pcf/own_delay in
  studio/s3m_fx.rs) — that is the mold for per-instrument FX; Distortion/Compressor per
  instrument is new work. Each module's output passes its own FX chain before the mix;
  the Master FX stay on the summed path.
- **Tests required.** 808 with a dedicated rack processes only through it and then through
  the Master; 808 without a dedicated rack processes directly through the Master; the
  full export passes through the Master in both cases. Plus the .rbse round-trip:
  save with dedicated racks, reload, each instance keeps its rack and its effect settings.
- **Order.** Engine routing + model + persistence + tests first, then the UI rows (the UI
  depends on the top-strip skin layout). Not implemented yet at this writing.

## Interaction design: rack menus, VSTi slots, pattern editor per plugin
## (owner's decision 2026-12-03 18:12 — APPROVED, move to implementation)

- **Add instrument / rack.** Right-click on the rack (empty slot or background)
  opens "Add instrument" (303, 808, 909, 3-M4T1C, VSTi); a **+ button at the
  end of the rack** does the same (right-click alone nobody discovers).
  Right-click ON a module opens its menu: duplicate, remove, add dedicated FX
  rack, collapse, pattern editor, load mod/kit.
- **VSTi in the rack.** The plugin occupies a slot like any instrument. Width
  adjusts to the plugin editor's width, with a limit + horizontal scroll if
  wider than the rack. Height is the editor's needed size. Collapse: button on
  the module bar; collapsed shows only the header with the name and the level.
  Collapse applies to **ALL** modules, not just plugins.
- **Pattern editor per plugin.** Via right-click, "Pattern editor" opens the
  floating editor linked to that instance (piano roll/grid, like the existing
  303/808/909 editors). Notes become MIDI and go to the plugin; the plugin's
  audio returns to the module's channel, passes through the dedicated FX rack
  if any, then to Master. Each plugin's pattern notes are saved in the .rbse,
  per instance.
- **VST3 host (FUTURE, docs only this round).** OpenRB becomes a VST3 host:
  loads the .vst3, embeds its editor in the slot, sends the pattern editor's
  MIDI, receives audio. VST3 only; VST2 is out (discontinued). What gets ready
  NOW: the generic module slot with MIDI input and audio output (what a VSTi
  needs) and the routing (module → dedicated rack → Master). The host itself —
  VST3 library, .vst3 loading, embedded editor per platform, MIDI in, audio
  out — is the next phase; its architecture design is recorded here and in the
  ROADMAP as future work, not implemented now.
- A planner subagent (read-only) is producing the implementation plan in
  memory/rack-interaction-plano.md (menus, collapse, generic slot MIDI/audio,
  pattern editor per plugin, dedicated routing, VST3 host design, chunk shape,
  tests, order of work). Implementation follows from that plan + the skin plan.

## Stages

- **T9.1 rack slots (engine)**: the frame holds N devices instead of the fixed 303/303/808/
  909/sampler. A `RackSlot { kind, mixer_channel, pattern_bank }` list in the song (a new
  RB40-level chunk `RACK`, like T3's RKIT plan); the frame builds each device from the slot's
  kind and wires its bus through the same PCF/COMP path. The old layout is the default song's
  slot list — nothing breaks. (Landed as Fase 0 above, in the amended form: the list lives
  in the `RACK` chunk with a kit per drum module, and the frame holds the built instances
  without sounding them yet.)
- **T9.2 rack slots (UI)**: the panel's rows become generated from the slot list (the
  ui-art generator already keeps sections per machine; add a generic row builder). The mixer
  column follows the slots (the current mixer5 is the sampler's strip; it generalizes).
  A "rack" menu: add / remove / reorder instruments (303, 808, 909, 3-M4T1C to start).
- **T9.3 note editors everywhere**: the 303s have their step editor; the rule extends it:
  a piano-roll style editor per instrument — for the 3-M4T1C, notes select a lane + slice and
  their pitch/gate; reuse `pattern_editor.rs`'s machinery with a per-kind model adapter.
  New instruments ship with their editor or the rack refuses the slot (golden rule 3).
- **T9.4 Reason 1.0-inspired extras** (each small and shippable alone):
  - **Dr. Rex → the 3-M4T1C**: slice-to-steps generation (a chopped loop's slices spread over
    the lane's 16 steps by beat) — the chop already exists, add "fill steps from slices".
  - **Redrum → TR-808/909 editors**: per-channel page like the drum_editor's, plus a shuffle
    per channel.
  - **Subtractor-like synth**: a second 303-family instrument kind for the rack (new slots
    beyond the four originals) — only after T9.1/T9.2, as the first "new instrument" proving
    the rack + editor rule end to end.
  - **NN-19-like sample zones**: multi-sample lanes (a lane per key zone) — after the note
    editor proves the lane model.
  - **Pattern/song integration**: slots' patterns live in the song's banks (the RACK chunk
    maps slot → bank), the transport and MIDI mapping follow the slot order.

## DAW-professional extras the owner asked about (backlog, unprioritized)

Automation lanes per control (the RBS has no track for it yet), undo history with a list,
stems export, tempo map per bar, a sample browser with audition, a shortcut editor, a
recorded-take pool, and CLAP/VST plugin export of single instruments. These are suggestions,
not commitments; they enter the ROADMAP only when the owner picks them.
