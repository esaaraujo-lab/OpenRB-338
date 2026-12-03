# ROADMAP — Reason 338 (fork OpenRB-338)

> **Agent brief.** Read this file before doing anything else. It is the single source of truth
> for the fork's goals, its state, and the work still open. It lets a fresh session or a new
> agent continue exactly where the last one stopped — never start from zero.
> Written 2026-12-01 by the owner's session (`esaaraujo-lab`).

---

## 0. Resumo para o dono (PT-BR)

Este fork é o **Reason 338**: um fork "rebrand" do OpenRB-338 (pingw33n), a reimplementação fiel do
ReBirth RB-338. Até hoje o fork já tem: o motor de áudio bit-a-bit, a UI completa, mods (`.rbm`),
RBS 4.x, o `orb` CLI, o plugin VST3, e **MIDI Clock sync + Standard Mapping no app standalone**
(adicionado no fork em 2026-11-30), com CI que publica builds standalone (Windows x64 + macOS)
a cada push em `main` (release contínuo `standalone-latest`).

O que o dono pediu e ainda está aberto (detalhes na seção 4):
1. **MIDI nativo no Windows sem programa externo** — hoje o Windows exige um driver loopback
   (loopMIDI) porque o WinMM não tem portas virtuais; falta enumeração/seleção de dispositivos
   na UI, detecção de hot-plug e reconexão automática.
2. **Sampler no TR-808 e TR-909** — substituir samples por canal, com escolha livre de arquivos.
3. **Salvar as músicas em RBS com a informação dos samples trocados** — extensão do formato RBS.
4. **Banco de dados de mods** (próximas updates) — mods embutidos direto no 808 e no 909,
   misturando: 808 de um mod e 909 de outro.
5. **Skin do IPA** — substituir o modo clássico pela skin do IPA: extrair todos os PNGs do IPA,
   converter para o formato padrão do ReBirth e trocar a skin.
6. **Instaladores de cada versão** a partir do repositório original (revisar o release.yml:
   já existem NSIS/AppImage/DMG no upstream; o fork hoje publica só os zips standalone).
7. Analisar o projeto e seguir o deploy — CI em pé; releases devem ser cortados a cada marco.

Arquitetura proposta e ordem de execução: seções 5–7. Convenções do repositório: seção 8.

---

## 1. What this repository is

- `esaaraujo-lab/OpenRB-338` (private fork; upstream `pingw33n/OpenRB-338`, public). The fork is
  5 commits ahead of upstream `1bee17b` (2026-11-30): MIDI clock sync + Standard Mapping in the
  standalone app, the rebrand to **Rebirth**, a plugin-test fix, and two CI packaging fixes.
- The user-visible app name is **Reason 338**; the binary and crate names stay `OpenRB-338` /
  `orb-ui` on purpose (release pipeline consistency). The VST3 identity stays `OpenRB-338.vst3`.
- A Rust workspace: `crates/rbs` (RBS 4.x format), `crates/rbm` (mod format + recrypt),
  `crates/orb-engine` (the bit-exact audio engine), `crates/orb-cli` (`orb`), `crates/orb-play`
  (real-time player library), `crates/orb-ui` (the standalone app, binary `OpenRB-338`),
  `crates/orb-plugin` (VST3), `crates/orb-ui-art`, plus `xtask` (bundler) and the web crates.
- Toolchain pinned in `rust-toolchain.toml` (1.99.1); formatting needs nightly rustfmt
  (100-column limit, `cargo +nightly fmt --all`).
- The engine must stay **bit-exact with ReBirth 2.01** (the corpus tests prove it). Any engine
  change is checked against the reference corpus. Engine code computes in f64 and rounds to f32
  exactly where the original stores a float. **Never "improve" the DSP** — new features ride
  beside the model, never inside it.

## 2. Where things are (map)

| Path | What it holds |
|---|---|
| `AGENTS.md` | Upstream's agent brief: backlog rules, commit format, build/test, standing rules. Read it; it still applies. |
| `backlog/` | Backlog.md task/milestone store (CLI: `backlog task list`). Tasks task-001..task-345. |
| `docs/RBS42.txt` | The official RBS 4.2 file format (IFF-style: `CAT RB40` → `HEAD`, `GLOB`, `USRI`, `DEVL`, `TRKL`). |
| `docs/midi.md`, `docs/standard_midi_mapping.md` | The MIDI analysis and the Standard Mapping table. |
| `docs/rbm.md` | The mod format: samples, panel pictures, recrypting (12.4), the built-in kit (13). |
| `docs/building.md` | Every build/package/CI detail, the `ORB_*` variables. |
| `crates/orb-engine/src/samples.rs` | The 46 drum samples (24 x 808 + 21 x 909 + startup), `SampleSet`, `Retired`. |
| `crates/orb-engine/src/frame.rs` | The engine frame API; `set_samples` swaps a kit at run time. |
| `crates/orb-player/src/midi.rs` | MIDI parser, `StandardMapping`, `ClockSync` (slave), `MidiRouter`, `ClockMaster`. |
| `crates/orb-player/src/midi_io.rs` | midir wrapper: `MidiInputPort`/`MidiOutputPort` (real + virtual; virtual gated to macOS/Linux). |
| `crates/orb-ui/src/midi.rs` | The standalone's `MidiRuntime` (ports + router, driven by the App tick). |
| `crates/orb-ui/src/settings.rs` | `[midi]` settings table (`MidiSettings`), persisted in `OpenRB-338.toml`. |
| `crates/rbs/src/lib.rs` | RBS reader/writer. **Unknown chunks directly under `RB40` are kept and written back** — the extension hook for the sampler data. |
| `crates/orb-vst3-host` | Planned (T10): the VST3 host crate (`HostedVsti` over `vst3-host` 0.11.2); does not exist yet. |
| `memory/vst3-plano.md` | The VST3 host plan (T10), from `memory/vst3-host-pesquisa.md` (the research). |
| `.github/workflows/standalone.yml` | The fork's CI: Windows x64 + macOS arm64/Intel standalone packages → rolling release `standalone-latest` on every push to `main`. |
| `.github/workflows/release.yml` | The full six-target release (plugin, dmg, NSIS installer, AppImage) on a `v*` tag. |
| `scripts/package-standalone.sh` | Packs the standalone archive (`Rebirth-<version>-<target>`). |

## 3. State as of 2026-12-01 (what is already done)

**From upstream (pingw33n), all merged and green (1267+ tests, corpus EQUAL):**
- The bit-exact engine, the two 303s, TR-808, TR-909, mixer, delay, distortion, PCF, compressor.
- Songs: RBS 4.0–4.2 load/save; ReBirth 1.x import; `orb to-json`/`from-json` (song-v1/pattern-v1).
- Mods: recrypted `.rbm` per song, mod panel as the Classic theme (View > Classic/Modern);
  the standard kit is built in (`assets/Standard.rbm`).
- The `orb` CLI (render/info/to-json/from-json/mod recrypt/pack/unpack), `orb-play`.
- VST3 plugin; web build; six-target packaging (NSIS installer, AppImage, DMG) in `release.yml`.

**Fork additions (the "Black Tie" work, committed 2026-11-30):**
1. `orb-player`: `ClockSync` (MIDI Clock slave → transport/tempo/position Commands), `MidiRouter`
   (clock + Standard Mapping from one byte stream), `ClockMaster` (0xF8/0xFA/0xFB/0xFC),
   behind the `midi` feature; `midi_io` (midir in/out ports; crossbeam channel into the UI).
2. `orb-ui`: `MidiRuntime` + `MidiSettings` (`[midi]` table: `input_port`, `output_port`,
   `sync_to_clock`, `remote_control`, `send_clock`, `channel`) + the Options menu toggles
   (Sync to MIDI Clock / Remote MIDI Control / Send MIDI Clock) and the App-tick drain.
3. Rebrand to Rebirth everywhere user-visible; `Rebirth.app` wrapper on macOS.
4. `standalone.yml` CI: every push to `main` builds Windows x64 + macOS (arm64, Intel
   cross-compiled) and uploads to the rolling release **`standalone-latest`**; release job is
   `if: always()` and skips when no artifacts (a stuck target cannot block the others).
5. Windows MIDI build fix: midir virtual ports are gated behind macOS/Linux (WinMM has none);
   on Windows the user must name a real port (today: a loopback driver such as loopMIDI).

**Known limits to remove (the open work):** see section 4.

## 4. The owner's requirements (open work)

The owner's requests, verbatim (PT-BR), with the task that delivers each:

> "corrigir e embutir no windoes as funçoes midi sem precisar de programa externo, mapear e
> buscar midis conecatadas e mapear" → **T1 Windows native MIDI**.
> "Adicionara opção de substituir os sons nas nas TR808 e na 909" → **T2 sampler**.
> "ter como salvar esse nava musica no rbs com as informações dos samples trocado. como um
> sampler mesmo." → **T3 RBS extension**.
> "para proximas updates quero começar a implementar um banco de dados de mods e incorporar os
> mds direto no tr808 e e 909, podendo por exemplo usar um 808 de um mod e um 909 de outro mod"
> → **T4 mods database / per-machine kits**.
> "substituir o modo classico pelo modo dkin do ipa, extrair todos os pngs do ipa e converter
> para o formato oadrao do rebirth e trocar a skin" → **T5 IPA skin**.
> "analizar o repo original para criar os instaladores de cada versão" → **T6 installers**.
> "prosseguir com o deploy" → **T7 deploy discipline**.
> "pegue o sampler do repositorio acid e adicione logo em baixo do 909 ... o nome do Sampler é
> 3-M4T1C ... janela que mostra o sample para cortar editar com os slices 8 16 32 64" →
> **T8 3-M4T1C**, delivered in stages (2026-12-01): the ACID RECALL studio engine ported
> (commits 051ed06..441f1bd, a67faa0), the full machine-width row in the 909's look with the
> wave screen, the MODE and CHOP (8/16/32/64) stacks, the lane pads, the sixteen step keys,
> the working LOAD, the trim drag and the real settings path (ef6a230). Stages of 2026-12-02:
> the row is the panel's full width (the ReBirth screen's own, `4702f43`), the web LOAD works
> (the browser picks or drops a sample into a lane, `76cbaf5`), and the CI's red since the
> row's first commits turned green (`78f7b03`). Still open in T8:
> the lane sequence's bar pages beyond one bar (the engine takes up to 64 bars), the
> mixer5 meter's feed, the RBS persistence of the 3-M4T1C state (T3 covers it), the
> 3-M4T1C's note editor (T9.3), and the user's Windows smoke test of the standalone build.
> "quero poder colocar no rack quantos instrumentos eu precisar ... 3 303 2 808 1 909 e 1
> sampler, e deve estar totalmente integrado"; "o sampler tambem tem que ter editor de
> notas, e como regra de ouro todos os novos instrumentos que criarmos deve ter o editor de
> notas"; "usar o Reason 1.0 da propellerheads para adicionar mais funcionalidades" →
> **T9 the modular rack and the note editors** (the plan in `memory/t9-rack.md`):
> T9.1 rack slots in the engine (an RB40 `RACK` chunk, devices from the slot list), T9.2 the
> rack in the UI (generated rows, the add/remove/reorder menu, mixer strips per slot),
> T9.3 a note editor for every instrument — the 3-M4T1C first, new instruments included,
> T9.4 the Reason 1.0-inspired extras one by one (slice-to-steps, per-channel Redrum-style
> pages, a Subtractor-like second synth kind as the first new rack instrument, NN-19-like
> sample zones).
> "o OpenRB vira host VST3 — carrega o .vst3, embute o editor dele no slot, manda o MIDI do
> pattern editor e recebe o áudio. Foco em VST3; VST2 fica fora" →
> **T10 the VST3 host** (the plan in `memory/vst3-plano.md`, from the research in
> `memory/vst3-host-pesquisa.md`): Reason 338 as a VST3 host — third-party `.vst3`
> instruments as rack modules. Base: crate `vst3-host` 0.11.2 in a new crate `orb-vst3-host`
> over `vst3` 0.3.0 (plan B: a hand-rolled host over `vst3` 0.3.0). Phases 0–4: 0 spike the
> host outside the app (Dexed/Surge XT, Windows + macOS), 1 a VSTi module in the rack
> (pattern editor → EventList → channel → dedicated rack → Master), 2 the embedded editor
> in the slot (raw-window-handle/IPlugFrame; Windows test required — the `vst3-host` embed
> was only verified on macOS), 3 persistence in `.rbse` (`RACK` v2 + `RPLG` v1 with path +
> class ID + state blob, empty module when the plugin is missing), 4 sample-accurate
> automation + latency compensation. VST2 out of scope; CLAP discarded. The generic module
> slot with MIDI in + audio out (the interaction plan, `memory/rack-interaction-plano.md`)
> is the prerequisite, ready now.
> "E vamos criar os plugins VST de cada instrumento, num único instalador. Um plugin com o
> rack completo e os plugins separados, o 808 909 303 todos com o rack Master com os efeitos.
> E consigo carregar o RBS no rack completo e nos módulos separados. Um botão para ele criar
> a trilha Midi completa na daw. Um único clique no botão de import do instrumento separado,
> já cria a trilha Midi já desenhada ... Se abrir o rack completo no Vst na daw e eu arrastar
> um instrumento ele se destaca e arrastando para uma faixa Midi e vai o rack de efeitos
> colado nele e aí é só clicar no botão para exportar a Midi com o botão ... Isso para
> qualquer um dos instrumentos" → **T11 the VST plugin suite** (the plan in
> `memory/vst-plugin-suite-plano.md`): one installer with the full-rack plugin plus the
> separate plugins (TB-303, TR-808, TR-909, 3-M4T1C, any future rack instrument), all with
> the Master rack and its effects; `.rbs` loads in the full rack and in the separate modules
> (a module takes only its instrument); one button creates the complete MIDI track in the DAW;
> one click on a separate module's Import draws its MIDI track; dragging an instrument out
> of the full rack to a MIDI track carries its dedicated FX rack with it, and the Export MIDI
> button follows. A VST3 plugin cannot create DAW tracks or instantiate other plugins — the
> real mechanism is dragging the MIDI clip out of the plugin (plan §1) plus the module-state
> file (`.rbse`) and the Import button. The suite must be `.rbm`-compatible: one `.rbm` per
> instrument, referenced by path + SHA-256, Standard kit + warning when the mod is missing.

Notes the next agent needs:
- The IPA file itself is the owner's; the tooling must be built so the owner can drop an IPA in
  and get a Rebirth skin/mod. Do not block on the file: build the pipeline with a synthetic IPA.
- "Repo original" (T6) = upstream `pingw33n/OpenRB-338`, whose `release.yml` already builds the
  NSIS installer, AppImage and DMG. The fork inherits them; T6 is mostly re-enabling/verifying
  them for the fork's releases, not writing from scratch.
- The 3-M4T1C's engine module is `orb-engine::studio` (ported from `smldms/Acid-Recall`'s
  studio); its UI section key stays `ondamoler` as the codename — every user-visible surface
  says 3-M4T1C. The UI's state is the source of truth: `Panel::sampler_settings()` builds the
  whole `studio::Settings` box on every Edit and the audio side swaps it whole.

## 5. Architecture decisions (agreed design)

### 5.1 Kits and per-machine assignment (T2/T4 foundation)

Today a mod swaps the **whole** 46-sample `SampleSet` (both machines). The design keeps the
engine's `SampleSet` as the unit but composes it:

```
KitSource = Standard                    (the built-in kit)
          | Mod { name }                (a recrypted .rbm from the mods folder)
          | User { dir }                (a folder of WAV/AIFF per channel, saved by the app)
KitAssign = { tr808: KitSource, tr909: KitSource }
```

- `orb-engine` gains `KitAssign` resolution → one `SampleSet` per machine slot: take the 808
  half (IDs 1000..1023 + startup) from the first source's set and the 909 half (1025..1045)
  from the second's, via the existing `SampleSet::from_shared` (already built for exactly this
  composition, see samples.rs 172–180).
- Per-channel user replacement overwrites individual IDs inside the composed set
  (`Sample::from_audio` for WAV/AIFF input; resample to the engine's rate if needed — the
  engine ignores sample rate today, matching the original; keep that behaviour and note it).
- Hot swap at run time goes through the existing `frame::Engine::set_samples` (already
  real-time safe with `Retired`); a kit change is just another mod change to the engine.
- **Do not** change any DSP path; the drum voices read whatever `SampleSet` the frame holds.

### 5.2 RBS persistence (T3)

- New chunk **`RKIT`** (kit info), written **directly under `RB40`**, after `TRKL`. The rbs
  crate already preserves unknown RB40-level chunks on load/save (lib.rs §1–2), so the engine's
  round-trip keeps it and `orb`/`orb-ui` never lose it.
- Body (little-endian, versioned): `u32 magic 'RKIT'`? No — the chunk tag is the magic. Body =
  `u16 version = 1`, then per machine (`808`, `909`): the kit kind (`0` standard, `1` mod name
  Z-string(256), `2` user folder Z-string(256)), then a table of replaced channels: `u8 machine`,
  `u8 index` (0..23 for the 808, 0..20 for the 909), `ZSTRING(256)` source file name.
  Sample **audio is not embedded** in the RBS (size); the chunk stores the *information* (the
  owner's words: "as informações dos samples trocado") and the app resolves sources from the
  user's sample library folder; missing files fall back to the kit's sample with a status note.
- **Compatibility check (required before release):** open a song with an `RKIT` chunk in the
  original ReBirth 2.01 and confirm it loads (the format spec fixes DEVL/TRKL order but says
  RB40-level order is not fixed; still, the original must be seen to skip it). If the original
  chokes, fall back to `USRI` spare space and record the decision here.
- Loader semantics: an `RKIT` with kind 1 (mod) that cannot be resolved keeps the song's
  default kit and warns; it never fails the song load.

### 5.3 Mods database (T4)

- A local **mods library**: the app already has a mods folder; add `mods.json` next to the
  settings (or in the app data dir) listing every recrypted mod with: file name, display name
  (from the mod's text), which machines it provides (a mod always carries both 808 and 909
  samples; a mod that lacks some IDs fills from the standard kit — the rbm crate does this),
  panel availability, last-used date.
- UI: Options/Mods > **Mods Library…**: pick per machine (808 kit, 909 kit) from the library;
  the pair is the song's `KitAssign`. This is the owner's "um 808 de um mod e um 909 de outro".
- `orb` CLI: `orb song set-kit SONG.rbs --808-mod NAME --909-mod NAME` (and `--standard`) so the
  library is scriptable; `orb info` prints the kit assignment when the chunk is present.

### 5.4 Windows native MIDI (T1)

Goal: **no external program**. midir/WinMM gives real ports; Windows lacks virtual ports, which
is why loopMIDI was suggested. The plan:
1. **Device enumeration UI**: Options > MIDI gains Input/Output pickers listing
   `MidiInputPort::list()`/`MidiOutputPort::list()` live (already exist) — replaces editing the
   TOML by hand; store into `MidiSettings::input_port`/`output_port`.
2. **Hot-plug detection + auto-reconnect**: a re-scan each App tick when no input is open but
   wanted, plus an explicit Refresh; when the chosen port reappears (same name), reopen it.
   Pure WinMM `midiInGetNumDevs` polling is unnecessary — re-asking midir for `ports()` every
   ~2 s when the wanted port is missing is enough and portable.
3. **Self-loopback for instance-to-instance sync (the loopMIDI replacement)**: the standalone
   needs no external loopback driver to sync two Rebirth instances on one machine — route the
   master clock bytes to the app's own input (an in-process loopback behind `send_clock`) or,
   better, keep using the virtual ports where they exist (macOS/Linux) and document that
   two-instance sync on Windows uses the in-process loopback. A full WinMM driver is out of
   scope; a loopback *inside the app* is not.
4. Optional later: raw WinMM backend (`midiIn*`/`midiOut*` via `windows-sys`) if midir blocks a
   need; keep midir as the default (it is already integrated and CI-clean).

### 5.5 IPA skin (T5)

- An `.ipa` is a zip with `Payload/<App>.app/`. The tool (`orb skin` subcommand, or
  `tools/ipa_skin.py` — prefer Rust in `orb` for reuse of the image code):
  1. unzip, walk `Payload/*.app`, collect every `.png` (and `.car` asset catalogs are skipped —
     log them);
  2. iOS PNGs are often CgBI-crushed (fourcc `CgBI`): detect and de-crush (inflate-raw swap
     BGRA/RGBA premultiplied) or fall back to `pngcheck`-style error;
  3. convert to the mod panel format the Classic theme consumes (see `docs/rbm.md` panel
     sections — mods carry panel pictures; the theme draws them as they are);
  4. assemble a "skin pack": a folder layout the app can load as a theme (or a minimal `.rbm`
     via `orb mod pack`), selectable like Classic/Modern.
- The Classic/Modern switch already proves a second theme can coexist (m-8 milestone); the IPA
  theme becomes a third entry when the art is present. Until the owner supplies the IPA, ship
  the tool + tests with a synthetic IPA (a zip with known PNGs) and document the invocation.

### 5.6 Installers per version (T6)

Upstream `release.yml` already produces, on a `v*` tag: NSIS `.exe` installers (Windows x64 +
ARM64), AppImages (Linux x86_64 + ARM64), DMGs (macOS both) and the VST3 packages. The fork's
`standalone.yml` adds the continuous standalone. T6 = verify those workflows run on this fork
(secret-free), rebrand installer texts to "Reason 338" where visible, and cut `v2026.12*` releases.
If a target cannot build on the fork's runners, keep the standalone-only release and record why.

### 5.7 VST3 host (T10)

Reason 338 as a VST3 host (the full plan in `memory/vst3-plano.md`):

- New crate `orb-vst3-host` (not in `orb-plugin`, the plugin side, and not in `orb-engine`,
  pure DSP). It depends on `vst3-host` 0.11.2 over `vst3` 0.3.0 (already in the tree as a
  dev-dependency of `orb-plugin`); plan B is a hand-rolled host over `vst3` 0.3.0 following
  vibez/sonix/DAW-Fontelle. The crate exposes a generic `HostedVsti`: load, list parameters,
  send MIDI, process 64 frames at 44.1 kHz, save/load state, latency, embedded editor.
- Routing: pattern editor notes → `Command::ModuleMidi` → the slot's SPSC queue → per
  64-frame block an `IEventList` (NoteOn/NoteOff + sampleOffset) → `IAudioProcessor::process`
  → the module's channel → dedicated FX rack (if any) → Master rack → export. No dedicated
  rack: module → Master directly.
- Persistence: `RACK` v2 + new `RPLG` v1 chunk (per VSTi instance: module id, `.vst3` path,
  class ID, plugin name/version, state blob up to 16 MiB, selected pattern, patterns) +
  `RFXD` v1 (dedicated racks of the fixed machines). A missing plugin opens as an empty
  module ("plugin não encontrado") and the rest of the song plays.
- Out of scope: VST2, AU/AAX/CLAP as host, VST3 effects as inserts, 32-bit bridge,
  out-of-process sandbox in v1 (after Phase 1 is stable). Scan is always out of process
  (`discover_plugins_safe`); the embedded editor was only verified on macOS by `vst3-host` —
  Phase 2 needs its own Windows test with real plugins. Never allocate or lock in `process`;
  the dual-component (JUCE) case is resolved via `getControllerClassId` + factory +
  `IConnectionPoint`.

### 5.8 VST plugin suite (T11)

Reason 338 as a suite of VST3 plugins in one installer (the full plan in
`memory/vst-plugin-suite-plano.md`):

- One installer (NSIS on Windows, `.pkg` on macOS, extending `release.yml` /
  `scripts/package-installer.sh` / `scripts/package-pkg.sh`) with five plugins:
  the full rack plus the separate TB-303, TR-808, TR-909 and 3-M4T1C — each with
  its own VST3 class ID (the rack keeps `EFAB08AF-…-D3D6`; four new UUIDs for the
  separate ones) and all with the Master rack and its effects. One codebase
  (`orb-plugin-single`, one Cargo feature per instrument) builds the four separate
  bundles; future rack instruments join the same way (+1 feature + 1 class ID +
  1 installer entry).
- `.rbs`/`.rbse` loads in the full rack (whole song) and in a separate module (only
  its instrument: patterns, controls, kit/mod, dedicated FX; the rest is ignored on
  load and preserved byte for byte on save — a separate module never rewrites
  another module's `RACK` entries).
- MIDI out of the plugin is by dragging the MIDI clip to the DAW (the `clip.rs` /
  `drag.rs` mechanism of task-203), not by creating tracks: the full rack's button
  generates a type-1 multi-track `.mid` (one track per instrument) and starts the
  OS drag; a separate module's Import button generates its pattern clip and starts
  the drag with one click; dragging an instrument out of the full rack carries two
  files (the `.mid` clip + a one-module `.rbse` with patterns, kit/mod reference
  and the dedicated FX rack), and the separate plugin's Import button loads the
  state file. A VST3 plugin cannot create DAW tracks or instantiate other plugins —
  the Import click after the drop is part of the flow, not a workaround.
- `.rbm` compatibility: one `.rbm` per instrument (the `RKIT`/`RACK` kit refs);
  the mod travels by reference (INFO name + SHA-256, resolved in the plugin's mod
  folder setting) in the module-state file and embedded (base64) in the DAW project
  state, as the plugin already does; a missing mod falls back to the Standard kit
  with a visible warning, never a load failure. The sampler's lane waves depend on
  the open T8 work of persisting the 3-M4T1C state in `.rbs` (plan `Decide` D5).

## 6. Execution order (do it in this order)

Each item lists its acceptance criteria (AC). One commit per task per AGENTS.md rules.

1. **T1a MIDI device pickers in the UI** (orb-ui `midi.rs` + `menu.rs` + `settings.rs`).
   AC: Options > MIDI lists the live input/output ports; choosing one opens it (status shows
   the port name); `None` = virtual on macOS/Linux, error text on Windows (unchanged);
   settings persist; `cargo test --workspace` green; menu tests cover the new items.
2. **T1b hot-plug auto-reconnect** (`MidiRuntime::tick` re-scan when the wanted port is
   missing; Refresh item). AC: with a port chosen and absent, a re-scan runs at most every ~2 s
   and the port opens when it appears; no error-box spam (one note, not one per frame).
3. **T2 sampler core** (orb-engine: `KitAssign` composition + per-channel override; orb-ui:
   a "Sounds..." dialog per machine with per-channel file pickers; orb-cli: `orb song set-kit`).
   AC: a song with 808 from mod A and 909 from mod B plays both; a user WAV replaces one
   channel and is heard; the corpus is untouched (`cargo test -p orb-engine --test corpus_golden`
   EQUAL — the standard path never changes); hot swap during playback does not glitch (uses
   `set_samples`).
4. **T3 RBS RKIT chunk** (rbs: chunk parse/write; engine load; `orb info` shows the kit).
   AC: save with kits → reload gives the same `KitAssign`; the chunk survives a load/save
   round-trip of a chunkless file untouched; **owner verifies the song opens in original
   ReBirth 2.01** (record the result here); missing sources degrade to the standard kit with a
   warning, never a load failure.
5. **T4 mods library** (`mods.json` + library UI + CLI plumbing). AC: the library lists the
   mods folder; per-machine picks persist per song and in settings (last used); the owner's
   mixed-kit scenario works end to end.
6. **T5 IPA tool** (`orb skin ipa-to-theme`, de-CgBI, panel conversion, synthetic-IPA test).
   AC: the synthetic IPA produces a loadable theme; the real skin waits for the owner's IPA.
7. **T6/T7 releases**: rebrand visible installer strings, cut a `v*` release, confirm
   `standalone-latest` updated; record the asset list in the release notes.
8. **T10 VST3 host** (`orb-vst3-host`, `memory/vst3-plano.md` §§5–9). AC per phase: 0 the
   spike passes on Windows + macOS (Dexed/Surge XT render 1 s offline, the realtime path is
   proven, IIDs byte-checked, a dual-component JUCE plugin loads, its editor opens in a test
   egui window); 1 a VSTi plays from the pattern editor and its sound reaches the export,
   `corpus_golden` EQUAL; 2 the editor of 3 real plugins opens/closes in the slot on Windows
   + macOS and the slot follows its size; 3 save/close/open brings the VSTi back with the
   same sound and parameters, a missing plugin opens empty and the rest plays, old songs
   write zero new chunks; 4 automation renders identically in two runs and plugin latency is
   compensated. Depends on the interaction plan's NOW work (menus, collapse, generic slot,
   pattern editor per plugin, dedicated rack, `RACK` v2 + `RPLG`).
9. **T11 VST plugin suite** (`orb-plugin-single`, `memory/vst-plugin-suite-plano.md`
   §§10–11). AC per phase: 0 the spike passes (one separate 808 bundle loads in REAPER,
   plays notes on channel 1, editor opens; feature-gating vs 4 crates decided with
   evidence); 1 the four separate plugins + the full rack side by side with no regressions
   (`corpus_golden` EQUAL, `reaper.rs` green); 2 a separate module loads a full `.rbse`
   and takes only its instrument, the one-click Import draws the MIDI track, saving in a
   separate module leaves the other instruments byte-identical; 3 dragging an instrument
   out of the full rack carries its dedicated FX rack (Import restores it; audio with the
   dedicated rack differs from without); 4 the full-MIDI button produces a type-1 file
   with 5 tracks and dropping it in REAPER creates the tracks; 5 the single installer
   installs all five plugins and the uninstaller removes them; 6 `.rbm` end to end (mod
   present = mod sound, mod missing = Standard + warning). Depends on the interaction
   plan's NOW work (pattern editor per plugin, dedicated rack, `RACK` v2 + `RPLG`) and
   on the plugin's mod-folder setting.

## 7. Deploy discipline

- `main` is always releasable: `standalone.yml` publishes `standalone-latest` on every push.
- A feature lands only with its tests green: `cargo test --workspace`, `cargo clippy
  --all-targets -- -D warnings`, `cargo +nightly fmt --all --check`.
- Engine-touching work: `cargo test -p orb-engine --test corpus_golden` must stay EQUAL.
- Windows-only code (`#[cfg(target_os = "windows")]`) is checked by CI (the Windows job
  compiles the `midi` feature); keep it compiling by keeping it `midir`-based.

## 8. Repository conventions (from AGENTS.md — still in force)

- Commit subjects: `<area>: <what>` ≤ 72 chars; areas `engine,player,cli,ui,tools,tests,docs`.
  No `#N` references in subjects. One commit per task; review fixes amend it.
- Facts about the original go into `docs/` with addresses; follow-ups become backlog tasks.
- Backlog tasks are managed through the `backlog` CLI, never by editing files under `backlog/`.
- Never commit the original's `Rebirth.exe`/`ReBirth.dll`, IDA databases, or the CD image;
  tests that need them skip via `ORB_CD_ISO` etc. (see AGENTS.md "External test inputs").
- American spelling; 100-column Rust (nightly rustfmt).

## 9. Quick commands

```sh
cargo build --release                          # everything (web crates skip: no wasm target needed)
cargo test --workspace                         # the full suite (corpus included)
cargo test -p orb-engine --test corpus_golden  # the bit-exactness gate
cargo clippy --all-targets -- -D warnings
cargo +nightly fmt --all --check
cargo run --release -p orb-cli -- info SONG.rbs
cargo run --release -p orb-cli -- render SONG.rbs -o out.flac
scripts/package-standalone.sh x86_64-pc-windows-msvc   # the standalone archive
```

CI (fork): push to `main` → `standalone.yml` → `standalone-latest` release. A `v*` tag →
`release.yml` (six targets + installer + plugin).
