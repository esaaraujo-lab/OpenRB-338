# state — the running log (newest first)

One entry per delivered change or diagnosed problem. Format: date, what, the commit, and the
next agent's takeaway. Read this file at session start; do not re-derive what is here.

## 2026-12-02 (session: web LOAD + full-width row + CI repair + the memory system)

- **Delivered, the memory system + sendnow + QC skill + dashboard** (`a3e4125`):
  `MEMORY.md` (master, links to sub-files), `memory/{state,qc,t8-sampler,t9-rack,deploy}.md`,
  `SENDNOW.md` (the flow + the owner's captured needs), `scripts/qc.sh` (the gates in one
  command, writes `docs/status.json`), `docs/dashboard.html` (a single responsive page: gates,
  roadmap cards, Actions table, memory links, a sendnow composer; localStorage + optional
  fetch of status.json; works offline like on the desktop), and ROADMAP's T9 opened
  (rack slots, the note-editor rule, the Reason 1.0-inspired stages in `memory/t9-rack.md`).
  The sandbox skill `skills/qc-dev/SKILL.md` mirrors the QC loop for the agent.
- **Delivered, CI green again** (`78f7b03`): the red since the row's commits was (1) the
  layout count (402, not 382), (2) the focus-bar test (the full-width row's bar at x=0),
  (3) the classic set test (the fork's ids are modern-only), (4) the real bug: the classic
  harness clicked ~58px off because `View::fit_size` centers the 510-high classic panel in
  the 625-high window since the row — the harness now translates through the app's own view.
  Local: lib 180/180, classic 18/18, fmt, engine, wasm clippy all green. The 4702f43
  standalone "failure" was only the macOS-Intel job cancelled by concurrency (Windows, ARM
  and the rolling release passed).


## 2026-12-02 (session: web LOAD + full-width row + CI repair)

- **Delivered, web LOAD** (`76cbaf5`): the page's LOAD was a stub ("Sample import is native
  for now"), so no sample ever reached the 3-M4T1C on the web even after ddda98e made the
  wire/worklet carry the commands. Now: `Pick::Sample` (`/Samples` in the memory fs,
  `Picked::Sample`), the wasm `studio_load` opens the browser picker for the lane, dropped
  audio (wav/aiff/aif/mp3) decodes into the row's selected lane, and both paths share
  `App::studio_wave_done` (envelope → wave screen, `StudioSample` → player → worklet).
- **Delivered, full-width row** (`4702f43`): the owner asked the 3-M4T1C to be the ReBirth
  screen's width and not centered. `bg_ondamoler` is now 624×115 at x=0 (mixer5's plate still
  composes over the right part); the wave screen grew to 300, MODE at 316, CHOP at 392, LOAD
  at 240, the 16 step keys spread at 27.5 spacing. The row's focus bar sits at the plate's
  left edge; the wave paint area follows the screen. Generated via `cargo run -p orb-ui-art
  -- gen && -- check` (252 parts × 3 scales, 0 problems).
- **Diagnosed, CI red since ~e22b5af**: `cargo test --workspace` failed on ubuntu/windows/
  macOS. Causes: (1) `layout_has_every_control` expected 382 controls, the row made it 402
  (the row adds 43 + mixer5's 8; the old comment said 32 — stale); (2) three classic-skin
  tests died because `Harness::frame`'s screen is 624×625 and `View::fit_size` centers the
  classic panel (510 high) in it → every classic click was ~58 px off and hit nothing. Fix:
  the harness translates layout→screen points through `View::fit_size` (its own `at()`), the
  classic-set test filters the fork's `ondamoler.`/`mixer5.` ids. Lesson: tests that click
  panel pixels must go through the app's view, any skin.
- **Sandbox recipes (save a session)**: no sudo, no ALSA headers → build alsa-lib once into
  `work/alsa/prefix` (configure+make+install), then
  `export PKG_CONFIG_PATH=/home/z/my-project/work/alsa/prefix/lib/pkgconfig
   LD_LIBRARY_PATH=/home/z/my-project/work/alsa/prefix/lib CARGO_INCREMENTAL=0`
  and native `cargo test -p orb-ui` works. The fork is private: the PAT in
  `upload/GITHUB PAR REBIRTH.txt` (github_pat_…) feeds the credential store
  `/home/z/my-project/.git-credentials`; the repo's local `credential.helper` reads it.
  Disk: 9.9G cap — `target/debug/incremental` grows GBs; `CARGO_INCREMENTAL=0`, and remove
  superseded clones (`work/upstream`, `work/acid`, `work/fork` were deleted 2026-12-02).
- **Next**: the T8 remainder (see ROADMAP and `memory/t8-sampler.md`), then T9 (rack).
