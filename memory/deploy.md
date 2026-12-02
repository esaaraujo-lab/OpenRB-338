# deploy — releases, Actions, the web page

- Workflows: `ci.yml` (fmt, clippy+tests on ubuntu/windows/macos, wasm build + wasm-vs-native
  renders, validators) and `standalone.yml` (release assets per tag). The fork inherits
  upstream's `release.yml` (NSIS, AppImage, DMG) — T6 is mostly re-enabling/verifying them for
  the fork's tags.
- The web page (task-172): built by `scripts/build-web.sh` into the standalone page; a Pages
  deploy does not exist in the fork yet (T7). The web LOAD now works (2026-12-02); the owner
  tests the deployed page, so keep a deployment that matches the fork's HEAD — a stale page
  reads as "broken features".
- Standalone versions: `version.rs` builds from UTC to the minute; `standalone.yml` names
  assets with %H%M (fixed in 607714c).
- Check runs after every push (memory/qc.md): a red CI blocks everything else.
