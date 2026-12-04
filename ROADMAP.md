# ROADMAP — Reborn 338 (fork OpenRB-338)

> **Agent brief.** Read this file before doing anything else. It is the single source of truth
> for the fork's goals, its state, and the work still open. It lets a fresh session or a new
> agent continue exactly where the last one stopped — never start from zero.
> Written 2026-12-01 by the owner's session (`esaaraujo-lab`).

---

## 0. Resumo para o dono (PT-BR)

Este fork é o **Reborn 338**: um fork "rebrand" do OpenRB-338 (pingw33n), a reimplementação fiel do
ReBirth RB-338. Até hoje o fork já tem: o motor de áudio bit-a-bit, a UI completa, mods (`.rbm`),
RBS 4.x, o `orb` CLI, o plugin VST3, e **MIDI Clock sync + Standard Mapping no app standalone**
(adicionado no fork em 2026-11-30), com CI que publica builds standalone (Windows x64 + macOS)
a cada push em `main` (release contínuo `standalone-latest`).

O que o dono pediu e ainda está aberto (detalhes na seção 4), na ordem de
execução decidida em 2026-12-03 (seção 6 — reordenada por efetividade:
dependências primeiro, vitórias visíveis cedo, trilhas independentes em
paralelo):
1. **Skin: fechar a base visual** — troca de nomes das skins, 303 na web,
   web exatamente como o mockup aprovado (em andamento).
2. **Flags de build + limpeza do release** — quatro features, CI
   estável/experimental, poda automática dos arquivos antigos.
3. **Fit web/standalone + modo rádio** — o app preenche a tela do celular e
   da janela; o standalone toca `.rbs`/`.rbm` aleatórios sem parar.
4. **Rack: motor** — slot genérico, módulos soando, `RACK` v2 + `RPLG` + `RFXD`.
5. **Rack: UI** — menus, botão +, recolher, editor de pattern por plugin,
   rack dedicado por instrumento.
6. **Host VST3 (T10), fases 1–4** — a Fase 0 (spike) já roda em paralelo.
7. **Suíte de plugins VST (T11)** — cinco plugins, um instalador (paralelo com 6).
8. **Biblioteca de mods (T4) + MIDI nativo no Windows (T1) + completar o
   sampler (T8)** — a infra que faltava, depois do drive atual.
9. **Android** — por último; PWA primeiro, nativo depois.

Arquitetura proposta e ordem de execução: seções 5–7. Convenções do repositório: seção 8.

---

## 1. What this repository is

- `esaaraujo-lab/Reborn-338` (private fork; upstream `pingw33n/OpenRB-338`, public). The fork is
  5 commits ahead of upstream `1bee17b` (2026-11-30): MIDI clock sync + Standard Mapping in the
  standalone app, the rebrand to **Rebirth**, a plugin-test fix, and two CI packaging fixes.
- The user-visible app name is **Reborn 338**; the binary and crate names stay `OpenRB-338` /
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
| `crates/orb-vst3-host` | T10: the VST3 host crate (`HostedVsti` over `vst3-host` 0.11.2); the Phase 0 spike is running in a separate worktree (`OpenRB-338-vst3-host`, branch `vst3-host-spike`) — nothing on main yet. |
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

### 3.1 State as of 2026-12-03 (addendum — what landed since 2026-12-01)

- **Rack Fase 0 pousou** (`feace3a` + `f504d95` + `8ebc71a`): chunks `RKIT`/`RACK`
  no `.rbs`, kits por instância no motor e no player, abrir/salvar com paridade
  no plugin. Os módulos construídos ainda não soam (o loop só renderiza os 4
  canais fixos); músicas antigas byte-idênticas.
- **Renomeação para Reason 338** (`d3cc390` + `6af4603`): nome do produto em
  janela, About, plugin VST3, site e README; nomes técnicos internos não mudam.
- **Skin**: faixa de efeitos no topo (`cd057a5`), placas FX do sampler como
  cópias fiéis dos originais (`15b3197`), cores do tema nos painéis reais
  (`cf8acb3`). Logo da fênix na landing (`c72349b`), figura da skin
  horizontal na landing (`517b912`), fit mobile Frente A integrado
  (`8592e15`). Troca de nomes das skins pousou (`7bd18f7`): clássica é o
  painel congelado do `15b3197` (624x625, sem sampler), moderna é a interface
  atual; sampler toca normalmente na clássica, fileira oculta. Serigrafia
  `REBORN 338` no painel nas duas skins (`abec96d`). 303 como o mockup
  `tema-303.webp` (ticks laranja, commit `0eeb9db`). Frente B integrada
  (`b16b953`): fileiras esticam + modo foco. Em andamento: web exatamente
  como o mockup aprovado.
- **Decisões do dono em 2026-12-03** (detalhes em `memory/state.md`): `.rbse`
  é o formato canônico (um só arquivo, `.rbs` válido + chunk extra); mods por
  instância salvos no `.rbs`; rack de efeitos dedicado por instrumento;
  interação do rack por botão direito + botão +; VSTi como módulo do rack com
  pattern editor; host VST3 (T10) e suíte de plugins (T11) planejados e no
  roadmap; flags de build; fit da web/standalone; modo rádio aleatório;
  Android pedido (PWA vs nativo em aberto).
- **T10 Fase 0 (spike do host) CONCLUÍDA e no main** (`7813924`, merge
  `7f2c4a0`): GO para `vst3-host` 0.11.2; crate novo `orb-vst3-host`;
  6/6 testes com o Dexed 1.1.1. Ressalvas no plano: caminho realtime não
  totalmente sem locks; editor embutido não provado; prova em Windows/macOS
  pendente.
- **T2/T3 entregues** pelos kits por instância + `RKIT` (ver §6, "o que ficou
  para depois"); **T5 (ferramenta IPA) superseded** pela decisão de skin de
  03/12.
- **Renomeação para Reborn 338** (`acc0287`, 51 arquivos): nome do produto
  em tudo que o usuário vê; repo renomeado no GitHub
  (`esaaraujo-lab/OpenRB-338` → `esaaraujo-lab/Reborn-338`); "Reborn" é
  palavra genérica, risco de marca menor que "Reason".
- **Ordem do dono (22:35):** assim que a skin terminar — clássico E moderno
  completos e funcionais, verificados — prosseguir para o próximo passo
  (Módulo 5, rack UI) sem esperar nova ordem.

### 3.2 State as of 2026-12-03 (evening) — what is functional and validated in the Web app

Verified live at https://esaaraujo-lab.github.io/Reborn-338/ (HTTP 200)
unless noted:

- **Product name Reborn 338, everywhere** (`acc0287`, 51 files): window
  title, About, plugin VST3, site, README, docs; repo renamed on GitHub;
  the old Pages URL 404s, the new one is live. Live check:
  `<title>Reborn 338: open-source ReBirth RB-338 for macOS, Windows,
  Linux</title>`.
- **Phoenix logo on the landing page** (`c72349b`): header uses
  `icon-fenix.png` + `logo-reborn-338-plate.webp` (the approved plate:
  REBORN silver + 338 amber + phoenix); og + favicon updated. Live check:
  both files referenced in the served HTML; deploy 47235511448 ✓.
- **Horizontal skin on the landing page** (`517b912`): the skin figure
  shows the approved horizontal mockup (`tela-efeitos-topo-full.webp`, top
  FX strip); `og.jpg` regenerated from it. Live check: file referenced in
  the served HTML; deploy 47236201171 ✓ (5m29s).
- **Mobile fit, Frente A — integrated, deploy running** (`8592e15`, from
  `393c7f9` on branch `web-mobile-fit`): the web page fills the whole phone
  screen in portrait (390×844 → panel 390×820, scale 0.625, rows 71.875 pt,
  equal 71.5 pt gaps, wooden rails 820 pt); no horizontal scroll, no
  distortion, no cut controls; landscape unchanged (no spread — the panel
  already fills the height). Gates: fmt ✓, clippy wasm ✓, engine 343 ✓;
  geometric numbers verified by tests (`view_spread_tests`). Deploy
  47245072655 running at the time of writing; visual check on the owner's
  phone still pending. Only wasm32 + modern skin.
- **T10 Phase 0 DONE** (`7813924`, merged `7f2c4a0`): the VST3-host spike
  is green — GO for `vst3-host` 0.11.2; new crate `orb-vst3-host`;
  `cargo test -p orb-vst3-host` 6/6 with Dexed 1.1.1 (0 allocations in 200
  blocks steady-state). Caveats in the plan: realtime path not fully
  lock-free (per-block meter mutex — Phase 1 must measure worst-case
  contention); editor opening not proven (no display in the VM);
  Windows/macOS proof still pending (spike ran on Linux).
- **CI clippy fix** (`1746876`): `clippy::field_reassign_with_default`
  in two rack tests; clippy workspace green; engine + orb-ui targeted
  tests green.
- **Release cleanup**: the rolling release `standalone-latest` had 118
  assets; cleaned by hand to the newest 3 (one per platform). Automatic
  pruning landed with Fase 2 (commit a anotar, 2026-12-04): one asset per
  target and profile (6 files), the release job deleting the older asset of
  every (target, profile) the run uploaded.
- **Fixed on main**: the 6 interaction tests that failed on main
  (`cargo test -p orb-ui --test interaction`, 12 passed / 6 failed) are green
  again: the 5 click/drag tests used coordinates from before the top strip
  (panel 624x625) and the wood rails were split into two 370 px tiles each so
  no texture exceeds egui's 2048 max side at 3x.
- **In progress right now**: Frente B (panel layout for the vertical fill,
  branch `web-panel-fit`, own worktree); skin completion agent (skins
  rename, serigraphy "Reborn 338" in both skins, 303 face like
  `tema-303.webp`, build flags, standalone fit + radio). **Owner's order
  (22:35): as soon as the skin is done — classic AND modern complete and
  functional, verified — proceed to the next step (Module 5, rack UI) with
  no new order needed.**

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
> `memory/vst3-host-pesquisa.md`): Reborn 338 as a VST3 host — third-party `.vst3`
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

Decisões do dono em 2026-12-03 (detalhes e atas em `memory/state.md`):
- "Um só arquivo `.rbse`, compatível" — o `.rbse` é o formato canônico de
  trabalho (`.rbs` válido + chunk extra com os módulos e os mods por
  instância); "Exportar .rbs padrão" gera um `.rbs` limpo sem o chunk. O fork
  abre `.rbs` (tudo com defaults) e `.rbse` (módulos + mods).
- "Quero também um rack independente de efeitos na horizontal que eu posso
  adicionar um rack para cada instrumento" — rack de efeitos dedicado por
  instrumento (sem Master): instrumento → dedicado (se existir) → Master →
  exportação; sem dedicado, direto ao Master.
- Interação do rack: botão direito no rack abre "Adicionar instrumento" (303,
  808, 909, 3-M4T1C, VSTi) + botão + no fim do rack; botão direito no módulo
  abre duplicar, remover, adicionar rack dedicado, recolher, editor de pattern,
  carregar mod/kit. VSTi ocupa um slot: largura do editor do plugin, altura o
  necessário, recolher na barra do módulo (vale para todos os módulos);
  pattern editor por plugin via botão direito (notas viram MIDI para o plugin).
- Arquitetura aberta a mais instrumentos e mais efeitos; compatível com VST e
  VSTi; MIDI para teclados, periféricos e control surfaces no futuro.
- Skin/tema: o nome do produto é **Reborn 338** (serigrafado no painel na
  build seguinte à da skin); a web entra exatamente como o mockup aprovado
  (faixa no topo, máquinas uma embaixo da outra, cores do tema); o 303 tem a
  cara do 303. **Duas skins, nomes trocados** (19:42, corrigido): a moderna da
  build original vira a **clássica** (mesmo padrão horizontal, sem a fileira do
  sampler); a interface nova vira a **moderna**. A clássica antiga (visual
  original do ReBirth) sai. `?skin=classic` mostra a moderna original sem
  sampler; `?skin=modern` mostra a interface nova. O rack modular funciona
  nas DUAS skins (adicionar instrumento nas duas).
- Flags de build: features `rack-modular`, `skin-nova`, `fx-dedicado`,
  `vst-host` (desligado até o spike da Fase 0 passar); duas builds no CI
  (estável e experimental); limpeza automática dos arquivos antigos no release.
- Web/standalone: o app web preenche a tela do celular (largura + vertical,
  sem distorcer, sem cortar controles); o standalone ganha o mesmo modo de
  preencher a janela; o standalone ganha o **modo rádio aleatório** (toca
  `.rbs`/`.rbm` aleatórios sem parar, com os mods embutidos).
- Android: versão para celular pedida (PWA instalável primeiro, app nativo
  depois — escolha em aberto).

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

### 5.5 IPA skin (T5) — SUPERSEDED em 2026-12-03

A decisão de skin de 03/12 (clássica = moderna original; moderna nova a
partir dos mockups aprovados) substitui a skin do IPA: o pipeline abaixo não
é mais pedido e não entra na ordem de execução (§6, "o que ficou para
depois"). O texto fica como registro do plano antigo.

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
(secret-free), rebrand installer texts to "Reborn 338" where visible, and cut `v2026.12*` releases.
If a target cannot build on the fork's runners, keep the standalone-only release and record why.

### 5.7 VST3 host (T10)

Reborn 338 as a VST3 host (the full plan in `memory/vst3-plano.md`):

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

Reborn 338 as a suite of VST3 plugins in one installer (the full plan in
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

### 5.9 Skins: two skins, names swapped (Dec 2026-12-03)

- **Classic** = the original build's modern skin, renamed, keeping its look
  (the horizontal top strip stays as it is) **minus the 3-M4T1C row**: top strip
  + 303, 303, 808, 909. The old bitmap classic (original ReBirth look,
  `skin::classic`, `classic.tsv`) is deleted. Snapshot rule: the classic's art
  is the modern art as committed in `15b3197` — never the in-progress worktree
  files, which the re-theme is already changing.
- **Modern** = the new interface (top strip, theme colors, mockup design),
  built in the vector panels (`orb-ui-art`) shared by web and standalone.
- The sampler row is only hidden in the classic UI. What happens to sampler
  audio when a song with sampler content opens in the classic is a recorded
  decision (`memory/state.md`; recommended: it plays normally, no row shown —
  a skin is a view, it must not silence the engine).
- The modular rack is app behaviour, skin-independent: the add-instrument
  control (`rack.add` + context menus) exists in BOTH skins' layouts; the
  rack-interaction tests must pass in both skins.

### 5.10 Build flags (Dec 2026-12-03)

- Cargo features, one per new thing: `rack-modular`, `skin-nova`,
  `fx-dedicado`, `vst-host` (off by default until the T10 Phase 0 spike is
  green). With all flags off, the build behaves like the current stable (old
  rack, old skin, no VST host); old songs stay byte-identical either way.
- CI builds two profiles: stable (only what is ready) and experimental (all
  flags on), with distinguishable artifact names. The workflow prunes the
  previous build's assets automatically (the release accumulated 118 files
  and was cleaned by hand on 2026-12-03).
- Each flag is wired when its feature lands; the flags never gate work that is
  already committed (RKIT/RACK, per-instance kits).
- **Done 2026-12-04 (commit a anotar):** the four flags are declared on
  `orb-ui`; `vst-host` already pulls the `orb-vst3-host` crate into the app
  build (the Phase 0 spike is green, GO merged in `7f2c4a0`), the other three
  are declared and unwired until their features land. `ci.yml` has the
  `experimental` job (ubuntu-latest, all flags on); `standalone.yml` builds
  both profiles per push (`-experimental` suffix) and prunes to one asset per
  target and profile. Documented in `docs/building.md` ("Build flags").

### 5.11 Web/standalone fit + radio mode (Dec 2026-12-03)

- The web app scales the panel to the phone screen (fit-to-width, keeping the
  aspect ratio, no distortion, no cut controls) and the rack area occupies the
  whole vertical; height stays free and grows with the modules. The standalone
  gets the same fit mode for its window. Desktop and landscape keep the
  current behaviour.
- **Radio mode** (standalone): plays random songs/mods from the existing
  collection (`.rbs` + `.rbm`, via "Open Random from Collection" / the
  rb-songs/rb-mods index) nonstop, with on/off, next track, and now-playing
  (song title + mod); opening a song manually stops the radio. No immediate
  repeats. Delivered in the 2026-12-04 commit (task-339): the standalone downloads the
  published index once, caches songs/mods next to the settings file (256 MB
  cap), and shares the web's radio behaviour (Options > Radio Mode, the menu
  bar indicator, File > Open Random from Collection).

## 6. Execution order (do it in this order)

Reordenado em 2026-12-03 por ordem do dono ("reorganizar o plano para maior
efetividade"), substituindo a ordem antiga (T1 → T11). Princípios: dependências
primeiro (nada começa antes do que o desbloqueia); vitórias visíveis cedo (o
que o dono vê na tela); trilhas independentes em paralelo; cada fase com
critério de entrada e de saída testável; nenhuma fase trava as outras sem
motivo. Cada fase lista entrada, trabalho e saída (critérios de aceite). Um
commit por tarefa, pelas regras do AGENTS.md. "Paralelo" = trilhas
independentes que podem rodar ao mesmo tempo em worktrees/agentes diferentes;
na prática, hoje o agente da skin carrega as Fases 1–3 numa fila serial — a
ordem dentro da fila dele passa a ser: skin (Fase 1, com o 303) → flags
(Fase 2) → fit + rádio (Fase 3).

Histórico completo do que foi feito e validado (cada item com commit e validação), como foi
feito (worktrees, QC, gates, deploy por instrumento) e as próximas rodadas em ordem:
`memory/eng-plano.md` (revisão de engenharia, 04/12).

### Fase 1 — Skin: fechar a base visual (TERMINADA em `ba69e3d`, REPROVADA no QC 04/12 — redesign em andamento)

- **Entrada:** main em `cf8acb3` (faixa no topo + placas do sampler + cores do
  tema pousaram).
- **Trabalho:** troca de nomes das skins (clássica = moderna original sem a
  fileira do sampler; moderna = interface nova; clássica antiga de bitmaps
  sai; decisão do áudio do sampler na clássica registrada em
  `memory/state.md`); design do 303 na web igual ao mockup; web exatamente
  como o mockup aprovado (layout, ordem, cores, estilo; sem os erros da IA).
  Inclui o Passo 1 do plano de interação — layout dinâmico (tabela gerada em
  runtime + cursor de Y) — que é o Passo 1 da skin: fazê-lo aqui desbloqueia
  a Fase 5.
- **Saída:** o app web renderiza igual ao mockup aprovado; as duas skins
  selecionáveis (`?skin=classic` / `?skin=modern`, menu View); a clássica
  sem fileira do sampler e com o comportamento do áudio do sampler
  registrado; `layout()` parametrizado (módulos + collapsed + racks
  dedicados); corpus verde.
- **Motivo:** é o que o dono vê na tela; já está em andamento (não se reordena
  trabalho em voo); e o layout dinâmico é o pré-requisito comum da interação
  do rack.
- **Estado em 04/12:** terminada em `ba69e3d` (fit + rádio), mas REPROVADA no QC 04/12
  08:38 — o app não renderiza como o mockup aprovado (placas modernas ainda com geometria
  original, 366 de largura). Redesign em andamento com 1 agente por instrumento (303/808/
  909/efeitos, branches `web-*-wide`); clássica com correção de largura (`web-classic-wide`);
  foco tela cheia (`web-focus-fullscreen`); paisagem filme (`web-modern-landscape`). O Módulo
  5 começou mesmo assim (ordem do dono 03/12 22:51: prosseguir até finalizar o projeto
  principal); a Fase 1 só é dada como pronta quando o redesign passar no QC.

### Fase 2 — Flags de build + limpeza do release (PARALELO com 1) — CONCLUÍDA 2026-12-04

- **Entrada:** nenhuma (só o main).
- **Trabalho:** Cargo features `rack-modular`, `skin-nova`, `fx-dedicado`,
  `vst-host` (desligado por padrão até o spike da Fase 0 da T10 passar); CI
  com duas builds (estável: só o pronto; experimental: todas ligadas); poda
  automática dos arquivos antigos no release (só a última build por
  plataforma/perfil).
- **Saída:** um push gera as duas builds; o release não acumula arquivos
  antigos; cada feature tem sua flag, ligada quando sua fase pousa.
- **Motivo:** pequeno, independente, e estanca o sangramento (o release
  acumulou 118 arquivos e foi limpo à mão em 03/12). A ligação de cada flag à
  sua feature pousa com a feature — as flags não travam nada.
- **Entregue (commit a anotar, 2026-12-04):** flags declaradas em `orb-ui`
  (`vst-host` já liga o crate `orb-vst3-host`); job `experimental` no
  `ci.yml`; `standalone.yml` gera estável + experimental por push e poda para
  um asset por target e perfil; doc em `docs/building.md` ("Build flags").
  Gates: fmt ok, clippy wasm ok, engine ok, ui RED só pelos 9 pré-existentes
  (idênticos com e sem as flags).

### Fase 3 — Fit web/standalone + modo rádio (CONCLUÍDA 04/12)

- **Entrada:** nenhuma para o rádio; para o fit, a Fase 1 pode estar em
  andamento (o fit escala qualquer painel; o resultado final se confere com
  a Fase 1 pronta).
- **Trabalho:** web preenche a tela do celular (largura + vertical, sem
  distorcer, sem cortar controles); standalone com o mesmo modo de preencher
  a janela; modo rádio aleatório no standalone (toca `.rbs`/`.rbm` aleatórios
  sem parar, com ligar/desligar, próxima, mostra o que toca).
- **Saída:** `/web/` no celular em pé ocupa a tela inteira; a janela do
  standalone faz o mesmo; o rádio toca a coleção sem parar.
- **Motivo:** é a segunda coisa que o dono vê (o print do celular com as
  faixas pretas); o rádio é independente (usa a coleção que já existe). A
  decisão Android (PWA vs nativo) sai DEPOIS desta fase — o fit é a fundação
  da PWA.
- **Estado em 03/12 à noite:** Frente A (escala da página) integrada em
  `8592e15`, deploy no ar em andamento, checagem visual no celular do dono
  pendente. Frente B (layout dos painéis) em andamento, branch
  `web-panel-fit`. Fit do standalone + modo rádio ainda na fila do agente
  da skin.
- **Estado em 04/12:** CONCLUÍDA no commit de 04/12 (task-339). O fit do standalone
  já existia no caminho compartilhado (`App::show` + `Layout::stretched`,
  Frente B) e foi verificado por teste (`tests/tall_window.rs`: a janela alta
  estica a moderna e não estica a clássica, pelos cliques nas áreas
  esticadas); o rádio do standalone baixa o índice publicado e toca a
  coleção sem parar. A skin está terminada: o próximo passo é o Módulo 5
  (rack modular UI), por ordem do dono (03/12 22:35 e 22:51).
### Fase 4 — Rack: motor (PARALELO com 1–3)

- **Entrada:** T9.1 Fase 0 pousou (`feace3a`/`f504d95`/`8ebc71a`).
- **Trabalho:** slot genérico (`ModuleSlot`, fila SPSC de MIDI,
  `block_taps`); módulos construídos soando (canais por slot no motor,
  transporte e bancos de pattern por slot); chunks `RACK` v2 + `RPLG` +
  `RFXD`; resolução de kit por instância (com o resolvedor no-op até a T4
  existir — a biblioteca de mods não trava esta fase).
- **Saída:** um segundo 808 toca seus próprios patterns no seu canal;
  `.rbse` faz round-trip de módulos + mods por instância + racks dedicados;
  música antiga byte-idêntica; corpus verde.
- **Motivo:** é o motor que a UI da Fase 5 e as Fases 6–7 usam; não toca em
  arquivo de UI, por isso pode rodar em paralelo com 1–3. Foi dividida da UI
  justamente para não esperar a skin.

### Fase 5 — Rack: UI (depois de 1 e 4)

- **Entrada:** Fase 1 pronta (layout dinâmico) + Fase 4 pronta (slot +
  chunks).
- **Trabalho:** menus de botão direito + botão + (303, 808, 909, 3-M4T1C,
  VSTi — o VSTi aparece no menu só quando a Fase 0 da T10 passar,
  desabilitado ou escondido até lá; decidir no Passo 0); recolher (barra de
  24 px); editor de pattern por plugin; rack dedicado por instrumento
  (roteamento instrumento → dedicado → Master); persistência do estado do
  3-M4T1C no `.rbs` (T8; o Decide D5 da suíte depende dela).
- **Saída:** adicionar instrumento funciona nas DUAS skins (os testes de
  adicionar instrumento passam na clássica e na moderna); recolher encolhe
  para a barra; editor de pattern por plugin abre pelo botão direito; 808
  com rack dedicado processa por ele e depois pelo Master, sem dedicado vai
  direto ao Master; a exportação passa sempre pelo Master.
- **Motivo:** a UI precisa do layout dinâmico (Fase 1) e do motor (Fase 4);
  fazer antes seria refazer. É a fase que desbloqueia T10 e T11.

### Fase 6 — Host VST3 T10, fases 1–4 (depois de 5)

- **Entrada:** Fase 0 (spike) verde — já rodando em paralelo desde 03/12,
  sem dependência — + Fase 5 pronta.
- **Trabalho:** fases 1–4 do plano (`memory/vst3-plano.md`): 1 módulo VSTi no
  rack; 2 editor embutido no slot (teste próprio no Windows); 3 persistência
  no `.rbse`; 4 automação + latência.
- **Saída:** os critérios de aceite por fase do plano (§5.7): 1 o VSTi toca a
  partir do pattern editor e o som chega à exportação, `corpus_golden`
  EQUAL; 2 o editor de 3 plugins reais abre/fecha no slot no Windows +
  macOS e o slot acompanha o tamanho; 3 salvar/fechar/abrir traz o VSTi de
  volta com o mesmo som e parâmetros, plugin faltando abre vazio e o resto
  toca, músicas antigas não escrevem chunks novos; 4 automação renderiza
  igual em duas corridas e a latência é compensada.
- **Motivo:** precisa do slot genérico, do pattern editor, dos menus, do
  recolher e do rack dedicado — tudo da Fase 5.

### Fase 7 — Suíte de plugins T11 (depois de 5; PARALELO com 6)

- **Entrada:** Fase 5 pronta + setting de pasta de mods no plugin. O host
  T10 NÃO é pré-requisito. O spike da Fase 0 da suíte pode antecipar em
  paralelo com a Fase 4 (é barato e independente).
- **Trabalho:** fases 0–7 do plano (`memory/vst-plugin-suite-plano.md`).
- **Saída:** os critérios de aceite por fase do plano (§5.8): 0 um 808
  separado carrega no REAPER, toca e abre o editor; 1 os quatro separados +
  o rack completo lado a lado sem regressões; 2 o separado carrega um `.rbse`
  inteiro e assume só seu instrumento, o Import de um clique desenha a
  trilha MIDI, salvar no separado deixa os outros instrumentos
  byte-idênticos; 3 arrastar o instrumento leva o rack dedicado colado; 4 o
  botão do MIDI completo gera um arquivo tipo 1 com 5 trilhas e soltar no
  REAPER cria as trilhas; 5 o instalador único instala os cinco plugins e o
  desinstalador remove; 6 `.rbm` de ponta a ponta (mod presente = som do mod,
  mod faltando = Standard + aviso). A Fase 2 da suíte (sampler separado)
  espera a persistência do 3-M4T1C da Fase 5; se ela atrasar, o sampler
  separado entra sem waves persistidas (Decide D5).
- **Motivo:** depende do mesmo "AGORA" da Fase 5 que a T10, mas não da T10 —
  por isso corre em paralelo com a Fase 6, não depois dela.

### Fase 8 — Infra que faltava: biblioteca de mods (T4) + MIDI nativo no Windows (T1) + completar o sampler (T8)

- **Entrada:** nenhuma (independente); a T4 completa a resolução de kits da
  Fase 4.
- **Trabalho:** `mods.json` + UI da biblioteca + CLI; pickers de dispositivos
  MIDI na UI + hot-plug/reconexão (sem programa externo no Windows);
  páginas de barra do sampler além de uma, mixer5 meter, resto do T8.
- **Saída:** os critérios antigos de T1/T4; kit por instância resolvido de
  verdade no player (o resolvedor no-op da Fase 4 sai); o cenário de kit
  misto do dono (808 de um mod, 909 de outro) funciona de ponta a ponta.
- **Motivo:** nada disso bloqueia as Fases 1–7, e nada do drive atual do dono
  depende delas — por isso vão depois, sem serem esquecidas. T1 foi pedido
  em 01/12 e continua válido; só não está no caminho visível agora.

### Fase 9 — Android (híbrido ENTREGUE 04/12; nativo POR ÚLTIMO)

- **Entrada:** Fase 3 pronta (o fit é a fundação) + a escolha do dono (04/12 08:37: APK
  híbrido — app web dentro de uma WebView nativa, instalável por sideload).
- **Trabalho:** APK híbrido (feito: v1.0.2, `141a4a0`, versionCode 3 — WebView do site
  publicado ao vivo, tela de fallback, build sem Gradle); app nativo depois (ponte JNI,
  base no desenho do Kyoaikun/openrb-338-android — ver `memory/eng-plano.md` §3).
- **Saída:** APK híbrido instalável no celular; depois, app nativo offline (abre `.rbs`
  local, targetSdk 33+, arm64 + x86_64, build via CI no GitHub Actions).
- **Motivo:** o híbrido já entrega o app no celular; o nativo é o trabalho mais longo e
  o de menor retorno imediato. O modo foco tem que existir no APK (ordem do dono 04/12).

### Fase 10 — Reborn AI: motor de geração de patterns e música completa (após 5; standalone + web, VST fora)

- **Entrada:** Passo 6 do Módulo 5 (pattern editor por plugin) pronto.
- **Trabalho:** gerador local offline-first (Markov, ritmos euclidianos, escalas,
  GENERATE/ALTER/SHIFT) + arranjo de faixa completa; integração no editor (standalone,
  depois web); `.exe` de IA + motor Python silencioso; skills no GitHub via jsDelivr com
  cache local; MP3 → MIDI → remix.
- **Saída:** botão Gerar no editor (standalone e web) produzindo pattern + arranjo válidos
  sem rede e sem chave; skill nova baixada via jsDelivr e usada offline depois.
- **Motivo:** é o que o dono pediu em 04/12 11:39 ("vamos criar a Reborn AI"). O VST não
  tem IA — o fluxo dele é um clique exportando o MIDI para a faixa da DAW (fluxo C, T11).
  Plano completo e skills: `memory/eng-plano.md` §5 e `~/workspace/custom-skills/ia-*`.

### O que ficou para depois (e por quê)

- **T5 ferramenta IPA: SUPERSEDED** — a decisão de skin de 03/12 (clássica =
  moderna original; moderna nova a partir dos mockups) substitui a skin do
  IPA; o pipeline de IPA não é mais pedido. O plano antigo não é apagado, só
  marcado como substituído.
- **T2/T3 (sampler core, RKIT): ENTREGUES** em 03/12 (kits por instância +
  chunks `RKIT`/`RACK`, `feace3a`/`f504d95`/`8ebc71a`).
- **T6/T7 releases: disciplina permanente (§7), não fase.**
- **Extras Reason 1.0 (T9.4: slice-to-steps, páginas estilo Redrum, segundo
  synth):** depois da Fase 7, quando o rack modular estiver completo.

## 7. Deploy discipline

- `main` is always releasable: `standalone.yml` publishes `standalone-latest` on every push.
- Deploy por instrumento (regra do dono, 2026-12-03): cada novo instrumento
  finalizado é deployado na versão web para testes (deploy do Pages após o
  instrumento pousar no main).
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
