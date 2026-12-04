# Plano de engenharia — Reborn 338

Coordenação da revisão de engenharia (ordem do Elton, 04/12 11:26). Branch `eng-plan`, base `99f0fd4`.
Análises detalhadas dos 7 repos em `memory/eng-analises.md`. Skills da Reborn AI em
`~/workspace/custom-skills/ia-*` e no repo `esaaraujo-lab/reborn-ai-skills`.

## 1. Histórico completo — o que foi feito e validado

Fase = `ROADMAP.md` §6. Cada item: commit + como foi validado. A base de falhas conhecida é
9 (1 `part_textures` + 2 `skin` + 6 `wired`, `cargo test -p orb-ui --no-fail-fast`); nenhum
trabalho pode aumentar essa lista.

### Fase 1 — Skin (declarada terminada em `ba69e3d`, REPROVADA no QC 04/12 08:38)

| Item | Commit | Validação |
|---|---|---|
| Cores do tema nos painéis reais | `cf8acb3` | testes de skin |
| Clássica congelada no painel de `15b3197`, sem sampler | `7bd18f7` | classic 9/9 |
| Wordmark "REBORN 338" nos dois skins | `abec96d` | visual |
| Skin terminada (fit standalone + rádio) | `ba69e3d` | `tall_window.rs` 2/2, rádio (abaixo) |
| Placas do sampler fiéis aos originais | `15b3197` | `orb-ui-art -- gen && -- check` (329 parts × 3 escalas) |

QC 04/12: o app NÃO renderiza como o mockup aprovado (placas modernas ainda com geometria
original, 366 de largura). Redesign em andamento com 1 agente por instrumento (303/808/909/
efeitos, branches `web-*-wide`); clássica com correção de largura (`web-classic-wide`); foco
tela cheia (`web-focus-fullscreen`); paisagem filme (`web-modern-landscape`). `ROADMAP.md`
ainda marcava a Fase 1 "EM ANDAMENTO" — corrigido nesta revisão.

### Fase 2 — Flags de build

| Item | Commit | Validação |
|---|---|---|
| Features `rack-modular`, `skin-nova`, `fx-dedicado`, `vst-host` (todas off = comportamento estável; músicas antigas byte-idênticas) | `4514cb2` | CI: builds estável + experimental; testes com e sem flags com os mesmos 9 falhos |

### Fase 3 — Fit + rádio

| Item | Commit | Validação |
|---|---|---|
| Frente A: fit-to-width da página | `8592e15` | deploy Pages 47245072655 |
| Frente B: painéis crescem (sem gaps), foco por double-tap | `b16b953` | `Layout::stretched` + `grow_rows`; deploy 47268315470 (01:40 -03); `/web/` 200, wasm 18,6 MB |
| Rádio no standalone (índice publicado, download com SHA-256, cache 256 MB LRU, sem repetição imediata) | `ba69e3d` | índice `https://esaaraujo-lab.github.io/Reborn-338/web/index.json` HTTP 200; deploy 47279316911 |

Caveat registrado: o stretch é anisotrópico (knobs ~2× mais altos, elipses); o Elton ainda não
julgou o visual no celular.

### Fase 4 — Rack motor (parcial)

| Item | Commit | Validação |
|---|---|---|
| Chunks RKIT/RACK | `feace3a` | round-trip |
| Kits por instância | `f504d95` | UI + plugin em paridade (`8eb0cc6`, `8ebc71a`) |
| Slot genérico MIDI/áudio (Módulo 5 Passo 4) | `c0ad9da` | engine lib 320 (322 com `vst-host`), Dexed 1.1.1 soando pelo slot, bloco 5,6–6,1 µs médios; `corpus_golden` verde |

Pendente: `RACK` v2 + `RPLG` + `RFXD`, resolução real de kit (T4).

### Fase 5 — Rack UI / Módulo 5 (em andamento; ordem vigente: skin pronta → Módulo 5 sem nova ordem)

| Passo | Commit | Validação |
|---|---|---|
| 1 — layout dinâmico do rack | `b5032a5` | testes de rack |
| 2 — menus + botão `+` | `34096b2` | `rack_menu` 11/11, `rack` 5/5, lib 192 com flag / 189 sem |
| 3 — collapse (barra 24 px, sessão) | `b4f9d32` | `tests/collapse.rs` 6/6 + 2 unit |
| 4 — slot genérico (motor) | `c0ad9da` | ver Fase 4 |
| 5 — rack de FX dedicado por instrumento | em andamento (worktree principal) | — |
| 6 — pattern editor por plugin | pendente | plano `memory/rack-interaction-plano.md` §Passo 6 |
| 7 — banda VSTi na UI + sizing | pendente | — |

### VST3 host — spike da Fase 0 (T10)

| Item | Commit | Validação |
|---|---|---|
| Plano T10 | `16a4f74` | `memory/vst3-plano.md` |
| Spike: crate `orb-vst3-host` (crate `vst3-host` 0.11.2) | `7813924`, merge `7f2c4a0` | `cargo test -p orb-vst3-host` 6/6 com Dexed 1.1.1; 0 alocações em 200 blocos |

Caveats: caminho realtime não totalmente lock-free (mutex de meter por bloco); editor não
provado (sem display na VM); prova Windows/macOS pendente.

### Nome, logo e APK

| Item | Commit | Validação |
|---|---|---|
| Rename Reason → Reborn 338 + repo `esaaraujo-lab/Reborn-338` | `acc0287`, `d3cc390` | Pages 47229074985, 47230565094 |
| Logo fênix na landing | `c72349b` | deploy 47235511448 |
| Logo fênix na tela de carregamento do app | `99f0fd4` | `crates/orb-web/index.html` + `scripts/build-web.sh` |
| APK híbrido v1.0 (WebView do site publicado) | branch `android-hybrid-apk` | badging + URL da WebView; 255 KB, `lab.esaaraujo.reborn338` |
| APK v1.0.1 — tela de fallback WebView | `ec86c16` | apksigner SIGN-OK v2+v3, versionCode 2 |
| APK v1.0.2 — NPE `PhoneWindow.getInsetsController` (`hideSystemBars` antes do `setContentView`) | `141a4a0` | versionCode 3; APK em `android/app/build/outputs/apk/debug/app-debug.apk` |

## 2. Como foi feito

- **Worktrees por frente**: uma branch + worktree por frente (`Reborn-338-<frente>`); Módulo 5
  trabalha no worktree principal e empurra direto para o main (ordem do Elton); as demais
  frentes commitam na branch e o supervisor integra (rebase/merge) e dispara o deploy.
- **Skill de QC** (`~/workspace/custom-skills/qc-reborn-338/SKILL.md`): todo agente roda antes
  de reportar "pronto"; o supervisor roda de novo na integração. 8 itens: fase/ordem do
  roadmap, critérios de aceite com evidência, gates (9 falhos conhecidos, fmt nightly
  pinada, clippy wasm), compatibilidade (músicas antigas byte-idênticas, `.rbs` abre no
  ReBirth comum, `.rbse` = `.rbs` válido + chunk extra, sem dual save), skins (moderna
  salvo ordem em contrário; clássica congelada em `15b3197`), regras de repo (1 commit por
  tarefa, assunto `<area>: <what>` ≤ 72 chars, sem `#N`, agentes nunca empurram para o main
  nem disparam deploys), sem regressões, `Decide:` registrado em `state.md`.
- **Gates**: `scripts/qc.sh --ui`, `cargo +nightly-2026-10-18 fmt --all --check`, clippy wasm,
  engine + orb-ui. O build completo de testes do `orb-ui` é pesado demais para esta VM com
  vários agentes compilando ao mesmo tempo (morto por SIGTERM 2 vezes, ~104 min): testes
  direcionados primeiro, suíte completa uma vez ao fim.
- **Deploy por instrumento** (ordem do Elton 03/12 19:51): cada instrumento finalizado é
  deployado na versão web para testes (Pages após pousar no main). O APK híbrido carrega o
  site publicado ao vivo, então o redesign entra em web e APK com um deploy só.
- **Economia de tokens** (ordem do Elton 04/12 10:00): respostas curtas, ler só o trecho,
  briefs curtos aos agentes, relatório final só com o essencial.
- **Regra de Ouro**: PDF/arquivo da internet passa pelo conversor local
  (`~/workspace/tools/pdf-to-md/convert.py`) antes de ser lido; `convert.py process` morre
  na entrada velha do Plano PDF — usar `convert.py convert <url>` único.
- **Backup no Drive**: toda skill/agente/script novo ou alterado é espelhado na pasta "Muse"
  (`bash ~/workspace/tools/backup-drive/sync_drive.sh`).

## 3. Revisão de engenharia — 7 repos (04/12)

Detalhes em `memory/eng-analises.md`. Veredicto geral: **o motor está fiel; os gaps são
extensões e produto, não bugs de DSP**.

| Repo | Veredicto | Fixes |
|---|---|---|
| gitribs/OpenRB-PCF | DSP fiel (6 hunks, mesma feature). Falta `PatternOverride` (extensão deles) | **Feito neste branch**: port de `PatternOverride` (~60 linhas + 3 testes, sem mudança de som quando desligado). Grande: wrapper de plugin VST3/AU (projeto novo) |
| gitribs/OpenRB-Distort | `dist.rs` byte-idêntico. Mirrors do Studio avançam à metade da taxa original (extensão deliberada) | **Feito neste branch**: 1 linha de doc em `studio/bus.rs` (`mirror`). Grande: plugin Dist standalone; decidir se os mirrors compartilham 1 instância (muda o som, precisa do ouvido do Elton) |
| gitribs/OpenRB-Delay | Zero divergências de DSP; nosso `insert_pattern(track, tick)` é mais completo que o `init_track` deles | Nenhum. Opcional: conferir se a UI expõe o default de Feedback como 80 (ctor) ou 64 |
| Kyoaikun/openrb-338-android | Port nativo JNI, nunca compilado nem verificado; UI só de depuração | Aproveitar na Fase 9: desenho da ponte JNI + AudioTrack 44,1 kHz/2048, abertura de `.rbs` por seletor, CI no GitHub Actions (contorna o Gradle quebrado na VM). Não aproveitar: targetSdk 28, arm64 só, UI de SeekBars |
| pingw33n/nice-plug | Estamos atualizados (0.4.2 / 0.6.0, mesmas do `Cargo.lock`); breaking do 0.4.0 já adotadas | **Feito neste branch**: `Plugin::setup_logger` → `plugin_log::init()` (log desde o carregamento, não só após abrir o editor). Avaliar: `keyboard_focus_workaround`. Grande (decisão): `zstd` no state (one-way, exige migração), export CLAP (reverte decisão do usuário 22/11) |
| gitribs/OpenRB-ModLoader | Carrega mod original em runtime via DAT/ISO; falha graciosa mantém o kit; match exato antes de case-insensitive; stem quando sem INFO | **Feito neste branch**: stem como nome quando sem INFO (`mods.rs:scan`); exato antes de case-insensitive (`find_preferring`). Próxima rodada: falha na UI mantém o kit atual soando (`menu.rs:samples_for`). Grande (decisão): load de mod original via DAT/ISO em runtime — conflita com a regra "orb só carrega mods recryptados" |
| smldms/Acid-Recall (MIDI) | Temos quase tudo (Standard Mapping, clock slave/master, portas via midir); falta MIDI Learn, calibração de clock e porta na UI. `docs/midi.md` §3 estava desatualizado; tasks 184/188 ainda `To Do` no backlog apesar do código existir | **Feito neste branch**: `docs/midi.md` §3 atualizado (menu, settings, LEDs, porta). Próxima rodada: parada ao perder o clock (500 ms), offset IN/delay OUT, porta/canal na UI; depois Quick Mapping (task-188) e Program Synth from Keyboard (task-189). Grande (decisão): MIDI Learn, tocar nota ao vivo (task-194 decide → task-195 implementa) |

Fixes deste branch (1 commit): `PatternOverride` no PCF + 3 testes; `setup_logger` no plugin;
doc do mirror do Distortion; stem + exato-antes-de-case-insensitive nos mods; `docs/midi.md` §3.
Verificação: `cargo test -p orb-engine --lib pcf` → 20 passed, 0 failed (incl. os 3 testes
novos do override); fmt pinada nos 5 arquivos alterados → OK. `cargo test -p orb-cli
--test mods` e `cargo check -p orb-plugin` não terminaram na VM (load 30–50 com vários
agentes compilando ao mesmo tempo + reboot às 16:01) — rodar antes de integrar:
`cargo test -p orb-cli --test mods && cargo check -p orb-plugin &&
cargo +nightly-2026-10-18 fmt --all --check` no branch.

## 4. Próximas rodadas, em ordem

### R1 — MIDI no standalone
Critério de aceite: teclado/controlador alimenta o Standard Mapping pela porta escolhida na
UI; clock slave para em 500 ms sem pulso; offset IN / delay OUT como settings; porta e canal
em Options > MIDI. Depois: Quick Mapping (20 CCs editáveis, task-188) e Program Synth from
Keyboard (task-189). Decisões antes: MIDI Learn (novo mapeamento fora do original) e tocar
nota ao vivo (task-194 → task-195). Base: `docs/midi.md`, `docs/standard_midi_mapping.md`,
`crates/orb-player/src/midi.rs`, `crates/orb-ui/src/midi.rs`.

### R2 — Fixes dos efeitos
Critério de aceite: PCF com sequenciador próprio (usa o `PatternOverride` deste branch);
decisão do Elton sobre os mirrors do Distortion (1 instância compartilhada vs 1 por lado) com
teste de ouvido; plugins standalone de PCF/Dist/Delay só se o Elton quiser o produto (cada um:
wrapper estéreo + FIFO 64 + resampler + bypass). Nada aqui muda o som das músicas existentes
sem ordem dele.

### R3 — Android (Fase 9)
Critério de aceite: APK nativo/offline com a ponte JNI do Kyoaikun como base (buffer reusado,
sem `vec!` por chamada), UI completa (não SeekBars), abre `.rbs` local, targetSdk 33+,
arm64 + x86_64; build via CI no GitHub Actions. O híbrido atual continua até o nativo estar
pronto. Modo foco tem que existir no APK (ordem do Elton 04/12 22:48).

### R4 — Suíte VST (Fase 7 / T11, após o Módulo 5)
Critério de aceite: um instalador, 5 plugins (rack completo + 303/808/909/3-M4T1C), cada um com
rack Master de FX; `.rbs` carrega no rack completo e nos separados (filtrado, resto preservado
byte a byte no save, teste S-4); mod picker aceita qualquer `.rbm` válido (D8, INFO + SHA-256);
fluxo C confirmado (abaixo). Plano: `memory/vst-plugin-suite-plano.md`. A release de plugin
espera a suíte pronta — não disparar `release.yml` antes.

### R5 — Reborn AI (motor de patterns — seção 5)
Critério de aceite: gerar pattern + música completa (arranjo) no editor, offline-first,
standalone + web. VST sem IA.

### R6 — Infra (Fase 8)
T4 biblioteca de mods (resolução real de kit), T1 Windows MIDI (confirmar o escopo — o
identificador não existe no repo), T8 conclusão do sampler. Depois da R5.

## 5. Reborn AI — motor de IA para patterns

### Desenho (decisões do Elton 04/12 11:39–11:51)
- **Offline-first**: gerador local (Python e/ou Rust nativo, sem API: Markov, ritmos
  euclidianos, escalas, GENERATE/ALTER/SHIFT como no ORB-338X) como base. API free sem login
  só como opcional online (ex.: Pollinations texto, sem chave) para sugestões. Nada que exija
  login ou chave obrigatória. O VST NÃO pode depender de rede — **o VST nem precisa de IA**
  (decisão 11:39): o motor é só standalone + web.
- **Música completa, não só pattern avulso** (11:41): patterns da 303 (e dos outros) +
  alternância deles (ordem, variação, fill, arranjo da faixa). O motor gera a faixa inteira.
- **Ponto de entrada**: Passo 6 do Módulo 5 — pattern editor por plugin
  (`memory/rack-interaction-plano.md` Passo 6: `plugin_editor.rs`, `PluginNote`/
  `PluginPattern`, `App.plugin_patterns`, chunk `RPLG`). O gerador escreve patterns nesse
  editor; o arranjo vira sequência de patterns na song.
- **Fluxo do VST (sem IA, confirmado)**: faixa completa carregada no plugin → UM CLIQUE
  exporta o MIDI → vai para a faixa MIDI da DAW e toca. É o fluxo C do plano T11
  (`memory/vst-plugin-suite-plano.md` §6.3): botão full-MIDI gera `.mid` tipo 1 + drag do
  clip; o plugin não cria a faixa sozinho, a DAW recebe o clip. O Master não viaja no drag.
- **Referência**: Meggy está no repo `esaaraujo-lab/gdi_server` (`gdi-meggy.js`, ApiService,
  builds desktop/native, plano de evolução).

### Arquitetura (11:47)
- **Skills no GitHub + jsDelivr**: repo `esaaraujo-lab/reborn-ai-skills` (público, commit
  `9e76e2c`), servido via `https://cdn.jsdelivr.net/gh/esaaraujo-lab/reborn-ai-skills@main/...`.
  A IA embarcada busca online, carrega **sob demanda** e mantém **cache local offline**.
- **Motor silencioso (Python)**: processo em segundo plano, sem UI, que **cria e busca
  skills** (gera `SKILL.md` novas, busca no repo, atualiza o cache).
- **Motor em `.exe`**: executável completo de IA (empacotado, ex.: PyInstaller), que o Reborn
  **carrega e abre** como processo filho, igual ao motor de áudio. Cria **prompts** com base
  no estilo, no BPM e nos artistas daquele estilo; os prompts alimentam o gerador local
  (e as APIs opcionais, se ligadas).
- **MP3 → MIDI → remix**: transcrição local (onsets + pitch) → mapeia para 303/808/909 →
  ALTER/SHIFT geram patterns novos inspirados no original (não cópia) → aplica no Reborn.

### Pacote de conhecimento (11:43) — skills em `~/workspace/custom-skills/`
- `ia-patterns` (motor), `ia-pattern-standalone`, `ia-pattern-web` (VST fora, por decisão).
- `ia-apis-opcionais` (APIs free por chave do usuário, desligado por padrão, chaves no cofre).
- `ia-mcps` (motor como servidor MCP + GitHub/arquivos/memória como cliente).
- `ia-estilos` (8 estilos: acid, house, tech house, techno, trance, drum & bass, electro, hard).
- `ia-303-completa` (síntese, sequenciador, notação musical).
- `ia-manual-rebirth` (manual oficial ReBirth 2.0.1, 1998 — convertido pela Regra de Ouro).
- `ia-tb303-roland` (TB-303 Software Bass Line, Roland Cloud, 2019 — convertido).
- `ia-arquitetura` (GitHub/jsDelivr/cache, motor Python, `.exe`), `ia-mp3-midi`.
- `ia-master` (MEGA SKILL): liga as sub-skills por link direto e por **slug** ao banco de
  conhecimento. `index.json` resolve 42 slugs (`estilo:acid-house`, `instrumento:tb-303`,
  `manual:rebirth-rb338`, `synth:minimoog`, `skill:ia-patterns`, `sample:*` reservado...).
  Receita de timbre novo = instrumento + estilo + receita de synth + motor.
- `ia-synth-analog-mono` (Minimoog, SH-101, MS-20, Odyssey), `ia-synth-analog-poly`
  (Juno-106, Prophet-5, Jupiter-8), `ia-synth-digital` (DX7, wavetable), `ia-synth-303`
  (classic, deep, hard, Roland Cloud) — cada receita mapeia o timbre original para os knobs
  da 303 (waveform, cutoff, reso, env mod, decay, accent, slide) + FX.

### Ordem de construção (frentes: standalone, web — VST fora)
1. Motor local Rust (`ia-patterns`): GENERATE/ALTER/SHIFT + escalas + Markov + arranjo.
   Aceite: gera pattern válido + arranjo completo sem rede, sem chave.
2. Integração no pattern editor do standalone (`ia-pattern-standalone`). Aceite: botão
   Gerar no editor, undo, pattern editável.
3. Mesma integração na web/wasm (`ia-pattern-web`). Aceite: mesma saída do standalone.
4. `.exe` + motor Python silencioso + repo de skills com cache. Aceite: skill nova baixada
   via jsDelivr e usada offline depois.
5. MP3 → MIDI → remix. Aceite: MP3 local vira patterns no Reborn, inspirado, não copiado.

## 6. Decisões abertas (para o Elton, não bloquear o resto)

- Passo-0 do rack (7 pontos em `memory/rack-interaction-plano.md` §10; Decide 6 aplicado).
- T10: isolamento de processo v1 (recomendação: não, in-process); teto de 16 MiB no blob
  (adotado nos hooks).
- T11 D1–D7 (D8 decidido: mod picker aceita qualquer `.rbm` válido).
- Load de mod original em runtime via DAT/ISO (ModLoader) — conflita com a regra vigente.
- `zstd` no state do plugin (one-way); export CLAP (reverte decisão 22/11).
- MIDI Learn; tocar nota ao vivo (task-194 decide → task-195 implementa).
- Rádio offline (embutir/pré-baixar o índice ou não).
- Portar o PR #8 do upstream (instrumento VST3, 26.842 adições) ou só comparar?
- Trazer GENERATE + LFO do ORB-338X para o Reborn?
- `keyboard_focus_workaround` no editor egui (avaliar com teste de digitação).

## 7. Vermelho conhecido (não é deste branch)

- 9 falhas pré-existentes em `cargo test -p orb-ui --no-fail-fast` (1 `part_textures` + 2
  `skin` + 6 `wired`); CI de testes no main está vermelho por elas. Ninguém designado
  para corrigi-las ainda.
- `qc.sh` para no primeiro alvo com falha — o quadro completo exige `--no-fail-fast`.
- Clippy wasm em `-p orb-ui` não roda nesta VM (falta `clang` para `ogg_next_sys`); o
  binário desktop não compila para wasm32. `actionlint`/`shellcheck` não existem na VM.
