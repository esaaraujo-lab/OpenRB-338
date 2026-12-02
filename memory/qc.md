# qc — the gates (low-token)

The point: verify a change with the fewest commands that still prove it. Run only the gates
the change can affect; `scripts/qc.sh` runs the standard set and writes `docs/status.json`
for the dashboard. Commit only after the touched gates pass; push right away (golden rule 1).

## Standard gates (in order, stop at the first red)

| gate | command | when |
| --- | --- | --- |
| fmt | `cargo fmt --all --check` | always (CI runs the pinned nightly) |
| wasm clippy | `cargo clippy --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings` | any change touching orb-ui/orb-player/orb-engine/orb-web |
| engine | `cargo test -p orb-engine` | orb-engine/orb-ui changes |
| ui | `cargo test -p orb-ui` | orb-ui/orb-ui-art changes (needs the alsa recipe) |
| assets | `cargo run -p orb-ui-art -- check` | after any `orb-ui-art` edit, then `-- gen` |
| CI | the push's run on GitHub Actions must end green | always |

Targeted first when iterating: `cargo test -p orb-ui --test classic -- the_failing_one` runs
one test in seconds; the full crate run is the commit gate.

## Sandbox recipes (2026-12-02 state)

- Native ui tests need ALSA headers; the sandbox has no sudo. Built once into
  `work/alsa/prefix`; export (see `memory/state.md`) before any native build/test.
- The fork is private: push via the repo-local credential store
  (`/home/z/my-project/.git-credentials`, fed from the owner's PAT upload file). Do not print
  or copy the token.
- Disk: keep `CARGO_INCREMENTAL=0`; when the cap (9.9G) nears, delete
  `target/debug/incremental` first.
- rustfmt is stable here but the CI's is a pinned nightly (`wrap_comments`): wrap comments
  manually at ≤100 columns and the check agrees.
- Web build: `scripts/build-web.sh` (wasm32); orb-player's `web` feature only on wasm32.

## CI on GitHub

`ci.yml` (fmt, clippy+tests on three OSes, wasm renders, validators) and `standalone.yml`
(release assets: Windows, macOS Intel, Linux AppImage, NSIS from the inherited release.yml).
After a push, check the run (API or the web) before calling work done; a red CI is a bug to
fix before anything else.
