# MEMORY — OpenRB-338 fork (esaaraujo-lab)

The fork's persistent memory: one small master file linked to sub-files. An agent reads THIS
file and only the sub-files the current task needs — never the whole memory at once (cheap
tokens). Every delivered change appends one entry to `memory/state.md` (newest first) and,
when the change belongs to a topic, updates that topic's sub-file. The memory lives in the
repo, so GitHub holds the second copy; the sandbox keeps the tree at `src/OpenRB-338`.
Append, never rewrite history here.

## Golden rules (the owner's, binding)

1. The project lives in the sandbox at `src/OpenRB-338` and on GitHub. Every successful change
   is committed AND pushed right away: a sandbox reset must never lose work, and the GitHub
   tree stays comparable with the sandbox's (no rework).
2. Nothing is "done" before it passes the QC gates (`memory/qc.md`): fmt, clippy (wasm for
   web-touching code), the touched crate's tests, and a green CI run on the push. Commit only
   what passed QC; keep the push CI green (it has been red before — see `memory/state.md`).
3. Every instrument gets a note editor (piano roll), like the 303s. New instruments included.
4. The rack is modular (T9): any number of instruments, integrated (transport, mixer, MIDI,
   save). See `memory/t9-rack.md`.
5. Disk is scarce in the sandbox: keep `CARGO_INCREMENTAL=0`, clean `target/debug/incremental`
   and superseded clones before big builds.

## How a session starts ("sendnow")

1. Read this file, then `memory/state.md` (what happened since the last session).
2. Read `ROADMAP.md`'s still-open items; pick the top task; check the topic's sub-file.
3. Work per `memory/qc.md` (commit + push per change, QC gates before each commit).
4. Before finishing: append the session's result to `memory/state.md` and update the topic
   sub-file. `SENDNOW.md` has the exact flow and the owner's full needs list.

## Sub-files (read only what the task needs)

| file | topic |
| --- | --- |
| `memory/state.md` | the running log: delivered, broken, fixed, how (newest first) |
| `memory/qc.md` | the QC gates, the exact commands, the sandbox recipes (alsa, wasm) |
| `memory/t8-sampler.md` | the 3-M4T1C: engine, row, LOAD paths, what remains |
| `memory/t9-rack.md` | the modular rack, note editors, the Reason 1.0-inspired plan |
| `memory/t10-daw.md` | the sampler inside the rack + its own PCF/delay + the modular DAW arc (T10, plan) |
| `memory/deploy.md` | Actions, releases, installers, the web page, Pages |
| `SENDNOW.md` | the prompt flow for "sendnow" and the owner's needs list, captured |
