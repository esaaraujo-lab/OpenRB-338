# t9 — the modular rack, note editors, and the Reason 1.0 plan (opened 2026-12-02)

The owner's ask: "quero poder colocar no rack quantos instrumentos eu precisar, por exemplo
3 303 2 808 1 909 e 1 sampler, e deve estar totalmente integrado"; "todos os novos
instrumentos que criarmos devem ter o editor de notas"; the sampler must get one too; take
Reason 1.0 as the reference for a professional DAW feel. Everything below is a plan until a
commit lands it (then it moves to `memory/state.md` and the ROADMAP).

## Stages

- **T9.1 rack slots (engine)**: the frame holds N devices instead of the fixed 303/303/808/
  909/sampler. A `RackSlot { kind, mixer_channel, pattern_bank }` list in the song (a new
  RB40-level chunk `RACK`, like T3's RKIT plan); the frame builds each device from the slot's
  kind and wires its bus through the same PCF/COMP path. The old layout is the default song's
  slot list — nothing breaks.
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
