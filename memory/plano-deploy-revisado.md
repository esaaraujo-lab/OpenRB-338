# Plano de implantação — REVISADO (Reborn 338)

> Revisão somente-leitura, 04/12/2026 ~17:15. Base: main `1d0cfc5` (Module 5
> Passo 5). Branch `plan-deploy-revisao`, worktree
> `~/workspace/src/Reborn-338-plan-review`. Nada aqui altera código, roda
> build/teste, faz deploy ou push.
>
> Ordem do Elton que esta revisão executa (04/12 17:14): **fazer a 303
> exatamente pelo mockup e já deployar; o motor já funciona, é criar a skin;
> os outros instrumentos, a mesma coisa; a modularização entra na sequência.**
>
> Fontes lidas: `ROADMAP.md` (§§0–9), `memory/state.md`, `memory/eng-plano.md`
> (branch `eng-plan`, `2623a90`), `memory/rack-interaction-plano.md` (§§4, 6, 8,
> 10, 11), `memory/vst3-plano.md` (§§5, 10), `memory/vst-plugin-suite-plano.md`
> (via ROADMAP §5.8), `memory/deploy.md`, `memory/qc.md`, `AGENTS.md`, e o
> estado real de todas as branches/worktrees conferido com `git` em 04/12
> ~17:15 (logs, `status`, ahead/behind do main).

## Regras fixas (não re-litigar)

- **Motor já funciona — não mexer no engine à toa.** Skin é arte + fiação de
  UI; o DSP é bit-exato e só muda com ordem expressa e `corpus_golden` verde.
- **Deploy do Pages é manual:** `gh workflow run pages.yml --repo
  esaaraujo-lab/Reborn-338` (nunca automático por push). Último deploy ok:
  run `47389015692` (303 larga, 04/12 17:37 UTC). Cada run leva ~3 min; o
  HTML do Pages tem cache de ~10 min (hard refresh / anônimo para conferir).
- **Cada instrumento deployado é verificado ao vivo no site** (ordem 11:37):
  entrar no site, testar as funções, comparar o layout com o mockup, conferir
  logo e funções, iterar até ficar certo. Sem verificação ao vivo, o item não
  está pronto.
- **QC skill** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` ao fim de
  cada tarefa (agente roda antes de reportar; integrador roda de novo).
- **Baseline de testes:** `cargo test -p orb-ui --no-fail-fast` tem **9
  falhas pré-existentes** (1 `part_textures` + 2 `skin` + 6 `wired`) — nenhum
  trabalho pode aumentar a lista. CI de testes no main está vermelho por elas;
  ninguém designado para corrigi-las (ver Gaps).
- **VM:** 1,5 CPU, ~6 GB RAM. Um build cargo por vez; a suíte completa do
  `orb-ui` morre por SIGTERM/SIGKILL com a VM carregada — gates com a VM
  quieta, ou `CARGO_BUILD_JOBS=1`. Nunca repetir em loop um comando morto por
  SIGTERM sem mudar nada.
- **Agentes nunca dão push no main nem disparam deploy** — exceto o Módulo 5,
  que trabalha no worktree principal e empurra direto por ordem expressa do
  Elton. A integração das branches de skin é do supervisor/integrador.
- **Referência visual vigente: mockup v2** — `site/img/tema-moderno-*-v2.jpg`
  (completo, 303, efeitos, 808, 909, sampler). Erros da IA nunca copiados:
  rótulos duplicados/embaralhados, "TB-303 2.0 Original Edition" (nunca pode
  aparecer em lugar nenhum), a fileira KIT 12 rotulada "TR-808" na imagem é o
  alvo da **909**.

## Decisão de deploy aplicada nesta revisão (conflito resolvido por recência)

Havia duas ordens de deploy: "deploy por instrumento finalizado" (03/12
19:51) e "UM único deploy da web com tudo junto" (chat principal, 04/12).
A ordem mais recente e mais específica (17:14 — "faz a 303 exatamente e já
deployar") **vence**: deploy após **cada** instrumento pousar no main, um por
vez, com verificação ao vivo. A ordem do deploy único fica registrada como
**substituída** — se o Elton quiser voltar a ela, ele diz; não assumir.

## 0. Pré-requisito imediato — commitar as referências v2 (antes de tudo)

| Item | Estado em 04/12 ~17:15 |
|---|---|
| `site/img/tema-moderno-{completo,303,efeitos,808,909,sampler}-v2.jpg` | Existem **só como arquivos soltos** no worktree principal (não commitados); cópias em `~/workspace/user/files/10004756*.jpg`. Não estão em nenhuma branch. |
| Quem commita | O agente da 303-fix (`web-303-mockup-fix`) tem ordem de copiá-las para a branch dele. **Primeira branch a pousar leva as 6**; depois disso, todo agente usa os arquivos commitados, nunca as cópias soltas. |
| Verificação | `git ls-files site/img/ \| grep v2` mostra 6 arquivos; `git status` limpo de `media-generation-*` (lixo não commitado, ver Gaps). |

Se a 303-fix atrasar, commitar as 6 referências num commit `docs:` separado
no main antes de qualquer outro plate — sem elas, cada agente trabalha com
uma cópia diferente do mockup.

---

## 1. Skins exatas v2 por instrumento + deploy + verificação ao vivo

Ordem de pouso (uma branch por vez, rebase sobre o main atual imediatamente
antes de pousar — ver §3.1 sobre conflitos em `layout.tsv`/`panel.svg`/
`parts.rs`). Cada item: branch pousa no main → deploy do Pages → verificação
ao vivo → só então o próximo começa a integração.

### 1a. TB-303 — em andamento (primeiro)

| | |
|---|---|
| Branch / commit | `web-303-mockup-fix`, worktree `Reborn-338-303-fix`. HEAD = main `1d0cfc5`, **0 commits ainda** (agente lançado 17:06, rodando). |
| Escopo | Placa moderna exata pelo `tema-moderno-303-v2.jpg`: 16 botões verdes de step (sem piano), coluna DOWN / UP / ACCENT / SLIDE, bloco PATTERN (1–8, BANK A–D, SHUFFLE, STEPS 16) embutido à esquerda da fileira, largura total do rack (já no ar). Controles reais: WAVEFORM, TUNE, CUTOFF, RESO, ENV MOD, DECAY, ACCENT. |
| Gate | `orb-ui-art gen && check`, fmt pinado, `cargo check -p orb-ui`, suíte `orb-ui` (VM quieta), QC skill. |
| Deploy | `gh workflow run pages.yml` após o push ao main; aguardar run success (~3 min). |
| Verificar ao vivo | `https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern` (hard refresh): as duas 303 prateadas com botões verdes (não piano), coluna DOWN/UP/ACCENT/SLIDE, pattern embutido, sem vão preto à direita; clicar num step muda o pattern e soa. |

### 1b. TR-808 — pronta, sem certificação

| | |
|---|---|
| Branch / commit | `web-808-wide`, worktree `Reborn-338-808`. HEAD `8cfa0e8` (4 commits à frente do main, 1 atrás — falta o `1d0cfc5`). Commits: `9e68e04` alargar, `6bc2328` regenerar arte, `1629db4` + `8cfa0e8` gates/QC em `state.md`. |
| Estado | `gen`/`check`/fmt verdes, geometria verificada. `cargo test -p orb-ui --lib` morto por SIGTERM após ~2h18 — **QC REPROVADO (incompleto)**. 1 arquivo não commitado: `assets/ui/panel.svg` (arte gerada — regenerar e commitar, não editar à mão). |
| Falta para pousar | Rebase sobre `1d0cfc5`; rodar a suíte `orb-ui` com VM quieta (ou `CARGO_BUILD_JOBS=1`); commitar o `panel.svg` gerado; QC skill. |
| Deploy | Mesmo runbook do 1a. |
| Verificar ao vivo | 808 preta com knobs laranja, fileira larga sem vão preto, "TB-303 2.0 Original Edition" **ausente** em qualquer lugar, steps laranja ciclando, pattern embutido. |

### 1c. Faixa de efeitos (topo) — pronta, gates pendentes

| | |
|---|---|
| Branch / commit | `web-fx-wide`, worktree `Reborn-338-efeitos`. HEAD `ffe1e6d` (1 à frente, 4 atrás do main). |
| Estado | `orb-ui-art check` verde (331 parts × 3 escalas), fmt pinado verde, faixa renderizada e conferida por imagem (títulos âmbar, sem colisão). Suíte `orb-ui`/engine/clippy wasm pendentes (relançada desanexada, log `~/workspace/after-fx.log` — aguardar `EXIT:`). 2 arquivos não commitados: `assets/ui/preview/panel_3x.png`, `parts_3x.png` (previews gerados — regenerar e commitar). |
| Atenção | A faixa moderna segue a ordem do mockup (MASTER à esquerda). A inversão (efeitos junto às máquinas, MASTER à direita) é **só na clássica** — não aplicar aqui. |
| Falta para pousar | Rebase sobre o main atual; gates pendentes (ver log); QC skill. |
| Deploy | Mesmo runbook. |
| Verificar ao vivo | Faixa no topo com MASTER / MIXER CH1–CH4 / PCF / DELAY / DISTORTION, medidores vivos, sem colisão de rótulos. |

### 1d. TR-909 — em andamento

| | |
|---|---|
| Branch / commit | `web-909-wide`, worktree `Reborn-338-909`. HEAD = `a31af68` (base antiga, **4 atrás** do main), **0 commits, 35 arquivos não commitados** (arte em progresso: `bg_tr909.svg`, `layout.tsv`, `panel.svg`, previews). |
| Escopo | Alvo = fileira KIT 12 do `tema-moderno-909-v2.jpg`: painel escuro, display KIT, 16×2 pads âmbar (BASS/SNARE/LOW TOM/MID TOM/HI-HAT/RIM/CLAP/CRASH), TIME/F.BACK/MIX à direita, pattern embutido. **Todos os controles originais mapeados** (lista do manual Roland; tabela de mapeamento no `state.md` da branch). A 909 não tem delay — os knobs TIME/F.BACK/MIX da imagem são o alvo visual da fileira, não um delay da 909. |
| Falta para pousar | Terminar a arte, commitar, rebase sobre o main atual (**conflito esperado** em `layout.tsv`/`panel.svg` com o `39c7554` — resolver na integração, não na branch), gates + QC skill. |
| Deploy | Mesmo runbook. |
| Verificar ao vivo | 909 escura com pads âmbar, KIT 12, todos os knobs presentes e operando, pattern embutido. |

### 1e. Sampler 3-M4T1C com FX embutido — em andamento (frente do chat principal)

| | |
|---|---|
| Branch / commit | `web-sampler-load`, worktree `Reborn-338-sampler-load`. HEAD = `99f0fd4` (base antiga, 3 atrás do main), **0 commits, 7 arquivos não commitados** (`bg_ondamoler.svg`, `panel.svg`, previews, `parts.rs`, `skin/svg.rs`). |
| Escopo | Painel moderno exato pelo `tema-moderno-sampler-v2.jpg`: **PCF embutido à esquerda (FREQ/Q/AMT), DELAY embutido à direita (TIME/F.BACK/MIX)**, waveform verde no centro, REC/PLAY/LOOP/TRIM, GAIN/START/END/FILTER. Patterns embutidos na fileira, como nas demais máquinas. |
| Atenção | Não confundir com o agente `sampler-formats` (só formatos de sample, engine — ver §3.2). O painel é **desta** frente; não abrir segunda frente de painel no side chat. |
| Falta para pousar | Terminar, commitar, rebase (**conflito esperado** em `panel.svg`/`parts.rs`), gates + QC skill. |
| Deploy | Mesmo runbook. |
| Verificar ao vivo | Sampler com waveform verde, PCF e Delay dentro do painel (não na faixa), LOAD abre um WAV e soa, slices 8/16/32/64. |

### 1f. Logo grudado no app — pronto, sem certificação

| | |
|---|---|
| Branch / commit | `web-front`, worktree `Reborn-338-web-front`. HEAD `2cf45ce` (2 à frente, 3 atrás do main), limpo. |
| Estado | Placa da fênix pintada no retângulo do logo do transporte (egui, nas duas skins; `logo_anim.rs` + asset `assets/logo-reborn-338-phoenix.png` 600×200). fmt ok. `cargo check -p orb-ui` morto por SIGTERM; teste do logo morto por SIGTERM 2×; build wasm nunca rodou — **QC REPROVADO (incompleto)**. |
| Falta para pousar | Rebase; certificar na integração: `cargo test -p orb-ui --lib logo_anim` + teste de pintura (`--test skin`/`wired`) + `scripts/build-web.sh` + conferência ao vivo de que a placa aparece na fileira do transporte. |
| Deploy | Mesmo runbook (pode ir junto com o deploy do instrumento seguinte, sem deploy próprio se pousar no mesmo dia). |
| Verificar ao vivo | Placa da fênix visível dentro do app (não só na tela de carregamento de ~4 s), nas duas skins. |

### 1g. Clássica (largura + modularização + inversão + paisagem) — em andamento

| | |
|---|---|
| Branch / commit | `web-classic-wide`, worktree `Reborn-338-classic`. HEAD = `a31af68` (4 atrás do main), **0 commits, 106 arquivos não commitados** em `assets/ui-classic/`. |
| Escopo | Largura total sem vãos + opção modular visível + paisagem em tela cheia ("estilo vídeo filme") + **inversão do topo SÓ na clássica** (efeitos junto às máquinas, MASTER à direita). A clássica fica congelada no visual de `15b3197` fora esses 4 pontos; sem fileira do sampler (áudio do sampler toca, fileira oculta). |
| Falta para pousar | Terminar, commitar, rebase, gates + QC skill. Pousa **depois** das placas modernas (1a–1e), porque a integração das placas muda os mesmos geradores. |
| Deploy | Mesmo runbook. |
| Verificar ao vivo | `?skin=classic`: painel largo sem vãos, inversão do topo, paisagem preenche a tela toda (defeito das 09:34 resolvido). |

### 1h. Paisagem moderna + foco em tela cheia — em andamento

| | |
|---|---|
| Branch / commit | Paisagem: `web-modern-landscape`, worktree `Reborn-338-modern-landscape`. HEAD = `a31af68` (4 atrás), **0 commits, 6 arquivos não commitados** (`app.rs`, `skin/mod.rs`, `skin/svg.rs`, `web.rs`, `state.md`, `tests/landscape.rs` novo). Foco: `web-focus-fullscreen`, worktree `Reborn-338-focus`. HEAD `133a726` (1 à frente, 4 atrás), limpo, **sem relatório final do agente**. |
| Escopo | Paisagem (modo paisagem: um módulo por vez preenche a tela toda, rolar mostra o próximo — vale nas duas skins) e foco (dois toques abrem SÓ o instrumento em tela cheia, sem rolar; sair com dois toques ou ‹ Back). Não misturar os dois modos. |
| Falta para pousar | Paisagem: terminar, commitar, rebase, gates + QC. Foco: cobrar o relatório final do agente; rebase; gates + QC. |
| Deploy | Mesmo runbook. |
| Verificar ao vivo | No celular: girar preenche a tela (paisagem); dois toques abrem só o instrumento (foco). |

---

## 2. Modularização — Módulo 5, passos 6–9 (depois das skins)

Pré-condição: fases 1a–1e deployadas e verificadas ao vivo. Passos 1–5 já
estão no main (`b5032a5`, `34096b2`, `b4f9d32`, `c0ad9da`, `1d0cfc5`).
Ordem do Elton: sem nova ordem entre os passos. Trabalho no worktree
principal, push direto ao main (ordem expressa). **Gate pendente do Passo 5:**
re-rodar a suíte `orb-ui` com a VM quieta ou `CARGO_BUILD_JOBS=1` antes do
Passo 6 (log `~/workspace/.gates-passo5/e7-ui.log` — SIGKILL/OOM, não falha
de teste).

| Passo | O quê (plano `memory/rack-interaction-plano.md`) | Aceite |
|---|---|---|
| 6 — pattern editor por plugin | `plugin_editor.rs` (`PluginNote`/`PluginPattern`/`PluginEditor`), `App.plugin_patterns`, emissão por passo → `Command::ModuleMidi`, persistência `RPLG` + round-trip. **Ponto de entrada da Reborn AI** (o gerador escreve patterns aqui). | Aceitações 5 e 6 do plano §9; patterns de plugin fazem round-trip no `.rbse`. |
| 7 — banda VSTi + slot sizing | `VstiSlot` mock (largura/altura configuráveis), kind `vsti` na tabela gerada, `ScrollArea` horizontal na banda, limite 592 px; habilitar sampler e VSTi no menu Add (hoje desabilitados). | Mock prova limite/rolagem/collapse; Add mostra sampler e VSTi. |
| 8 — (host VST3) | Não é passo do Módulo 5 — é a Fase 6 (T10), ver §4. O plano chama o spike de "Passo 8"; o spike já está feito (`7f2c4a0`). | — |
| 9 — entrega | fmt pinado + clippy + `cargo test --workspace`; commit único por task; `memory/state.md` + espelho no Drive; colar §7 em `memory/t9-rack.md` + ROADMAP. | Gates verdes salvo as 9 conhecidas; `state.md` atualizado. |

Dependências do Passo 6 que já existem: slot genérico (Passo 4), menus
(Passo 2), collapse (Passo 3), rack dedicado (Passo 5). Nada do Passo 6 toca
em `assets/ui/*` de placa — por isso ele pode começar assim que as skins
pousarem, sem rebase de arte.

**Gap conhecido do Passo 5 (não esquecer):** a ação "Exportar.rbs padrão"
não existe no código (só citada em ROADMAP e `state.md`). Decidir o dono:
entra no Passo 9 ou vira task pequena antes da Fase 6. Sem ela, o `.rbse`
não tem a saída limpa prometida.

---

## 3. Integrações pendentes com gates (fila única de integração)

Tudo abaixo já existe em branch e só precisa de gate + rebase + merge. A
ordem da fila é a ordem de pouso; **uma branch por vez** (nunca duas
integrações em paralelo — os conflitos se resolvem uma vez, pelo integrador).

| # | Item | Branch / commit | Gate que falta | Verificação |
|---|---|---|---|---|
| 3.1 | Rádio: bug do loop + filtro de estilo | `web-radio-fix` / `392fef0` (1 à frente, 3 atrás), limpo | `cargo check -p orb-ui` (morto 2× por SIGTERM; 3ª travou com load 47), `cargo check -p orb-ui --target wasm32-unknown-unknown`, `cargo test -p orb-engine --lib loop_wrap`, `cargo test -p orb-ui --lib collection:: radio::`, fmt pinado. `target/` da worktree está quente (866 MB) — a nova tentativa retoma no crate `orb-ui`. | Ao vivo: rádio avança de música com a tela apagada (o bug); Options > Radio Style filtra (Techno etc.); catálogo `tools/rbs-catalog-by-style.json` (6.496 músicas, 4.594 radio-ok — filtro aproximado por BPM, não autoridade de gênero). |
| 3.2 | Sampler: formatos (FLAC/OGG/AIFF-C) | `sampler-formats` / `72c4c99` (1 à frente, **7 atrás** do main), limpo | Rebase longo (7 commits) + gates da branch + QC. Escopo é só engine/formatos — não tocar no painel (é da 1e). | `orb` carrega FLAC/OGG/AIFF-C no sampler; REX continua fora (proprietário — não fingir). |
| 3.3 | Eng-plan (revisão + 5 fixes + AI skills) | `eng-plan` / `2623a90` (1 à frente, 3 atrás), limpo | **Só falta `cargo check -p orb-plugin`** (morto 2× por SIGTERM). `cargo test -p orb-cli --test mods` 7/7 passou (log salvo, após restart). fmt pinado ok nos 5 arquivos. | Após o merge: `memory/eng-plano.md` no main; PCF `PatternOverride` sem mudança de som desligado; `docs/midi.md` §3 atualizado. |
| 3.4 | Clássica / paisagem / foco | Ver 1g/1h | Gates de cada branch + relatório final do foco. | Ver 1g/1h. |
| 3.5 | Logo grudado | Ver 1f | Certificação listada em 1f. | Ver 1f. |

### 3.1 Por que uma branch por vez (o risco concreto)

O merge `39c7554` (303 larga, já no main) tocou `assets/ui/layout.tsv`
(188 linhas), `parts.rs`, `layout.rs`, `svg.rs`, `panel.svg` + previews —
**exatamente** os arquivos que 909 (`layout.tsv`, `panel.svg`), paisagem
(`skin/*`, `app.rs`), sampler-load (`panel.svg`, `parts.rs`) e 808
(`panel.svg`) estão alterando sem commitar. Rebase de qualquer uma delas
sobre o main atual **vai** conflitar. Regra: o integrador rebasa e resolve
uma branch, roda os gates, faz o merge, faz o deploy — e só então começa a
próxima. Nenhum agente resolve conflito de outro agente.

---

## 4. T10 — Host VST3, fases 1–4 (depois do Módulo 5)

Base: `memory/vst3-plano.md` §§5, 10. Fase 0 (spike) verde e no main
(`7813924`, merge `7f2c4a0`; crate `orb-vst3-host`; 6/6 com Dexed 1.1.1;
0 alocações em 200 blocos). Crate já entra na build com a flag `vst-host`.

| Fase | O quê | Aceite | Dono / nota |
|---|---|---|---|
| 1 — módulo VSTi no rack | Slot genérico (Passo 4) + pattern editor (Passo 6) + menus + collapse + dedicado. Notas → `Command::ModuleMidi` → fila SPSC → `IEventList` → process → canal → dedicado → Master → exportação. | VSTi toca a partir do pattern editor; som chega à exportação; `corpus_golden` EQUAL. Medir a contenção do mutex de meter por bloco (ressalva do spike). | Depende do Módulo 5 completo. |
| 2 — editor embutido no slot | `IPlugView` ligado ao slot com sizing do Passo 7. | Editor de 3 plugins reais abre/fecha no slot no **Windows** + macOS; slot acompanha o tamanho. Editor nunca provado (VM sem display) — teste no Windows é obrigatório. | — |
| 3 — persistência no `.rbse` | `RACK` v2 + `RPLG` v1 (caminho + class ID + blob de estado, teto 16 MiB) + `RFXD`. | Salvar/fechar/abrir traz o VSTi de volta com o mesmo som; plugin faltando abre vazio e o resto toca; músicas antigas não escrevem chunks novos. | — |
| 4 — automação + latência | Parâmetros por bloco; compensação de latência. | Automação renderiza igual em duas corridas; latência compensada. | — |

Decisões abertas (não travar o resto): isolamento de processo v1
(recomendação: não, in-process — Decide do Elton); editor no Windows.

---

## 5. T11 — Suíte de plugins VST (depois do Módulo 5; paralela com T10)

Base: `memory/vst-plugin-suite-plano.md` (ROADMAP §5.8). **A release de
plugin (`release.yml`) espera a suíte pronta — NÃO disparar antes.**

| Fase | O quê | Aceite |
|---|---|---|
| 0 — spike | Um 808 separado carrega no REAPER, toca e abre o editor. | Pode antecipar em paralelo com a Fase 4 (barato, independente). |
| 1 — quatro separados + rack | Full rack (class ID `EFAB08AF-…-D3D6`) + 303/808/909/3-M4T1C (4 UUIDs novos), cada um com rack Master de FX. | Lado a lado sem regressões. |
| 2 — `.rbse` nos separados | Separado carrega `.rbse` inteiro e assume só seu instrumento; resto preservado byte a byte no save (teste S-4); Import de um clique desenha a trilha MIDI. **Depende da persistência do 3-M4T1C (Módulo 5); se atrasar, o sampler separado entra sem waves persistidas (Decide D5).** | — |
| 3 — arrastar instrumento | Arrastar leva o rack dedicado colado (`.mid` + `.rbse` de um módulo). | — |
| 4 — MIDI completo | Botão gera `.mid` tipo 1 com 5 trilhas; soltar no REAPER cria as trilhas. | — |
| 5 — instalador único | NSIS + `.pkg`, instala os 5, desinstalador remove. | — |
| 6 — `.rbm` de ponta a ponta | Mod picker aceita qualquer `.rbm` válido (D8: INFO + SHA-256); mod faltando = Standard + aviso, nunca falha de load. | — |

Honestidade técnica (não prometer o impossível): um plugin VST3 **não cria
faixas na DAW** — o mecanismo é arrastar o clip MIDI + arquivo de estado de
um módulo + botão Import. O Master não viaja no drag.

---

## 6. Android (Fase 9 — depois das skins, por último na fila de produto)

| Item | Estado |
|---|---|
| Híbrido v1.0.2 | Branch `android-hybrid-apk`, HEAD `141a4a0` (5 à frente, 4 atrás), limpo. Corrige o NPE `PhoneWindow.getInsetsController` (`hideSystemBars` antes do `setContentView`). APK em `android/app/build/outputs/apk/debug/app-debug.apk`, versionCode 3. **Elton ainda não respondeu se funciona.** |
| Regra | O APK híbrido carrega o site publicado ao vivo — cada deploy do Pages (§1) atualiza web e APK juntos. **Nunca embutir cópia congelada do app no APK na v1.** |
| Falta | Resposta do Elton sobre a v1.0.2 (se ainda fechar, a tela de fallback mostra a causa — perguntar o que diz). Rebase da branch sobre o main atual quando for integrar. |
| Nativo (depois) | Base no desenho da ponte JNI do Kyoaikun/openrb-338-android (nunca compilado nem verificado — aproveitar só o desenho + AudioTrack 44,1 kHz/2048 + abertura de `.rbs` + CI no GitHub Actions, que contorna o Gradle quebrado na VM). Critério: APK nativo/offline, targetSdk 33+, arm64 + x86_64, UI completa. O híbrido continua até o nativo estar pronto. |

---

## 7. Reborn AI (Fase 10 — depois do Módulo 5 Passo 6)

Base: `memory/eng-plano.md` §5 + skills `ia-*` no repo
`esaaraujo-lab/reborn-ai-skills` (commit `9e76e2c`).

| Item | Estado |
|---|---|
| Motor (Fase 1) | Agente rodando, branch `ai-engine`, worktree `Reborn-338-ai-engine`. HEAD = `99f0fd4` (3 atrás do main), **0 commits, 11 arquivos não commitados** (`crates/orb-engine/src/ai.rs` novo, `crates/orb-ui/src/ai_screen.rs` novo, `tests/ai_screen.rs`, `tools/ai_engine.py`, `site/img/ai-screen-mockup.jpg`). |
| Escopo | Offline-first (gerador local; API free sem login só opcional). Gera **música completa** (patterns 303 + arranjo), não pattern avulso. **Standalone + web — o VST não tem IA.** Ponto de entrada: pattern editor do Módulo 5 Passo 6. |
| Ordem de construção | 1. Motor local Rust (GENERATE/ALTER/SHIFT + escalas + Markov + arranjo) → 2. integração no pattern editor do standalone → 3. mesma integração na web/wasm → 4. `.exe` + motor Python silencioso + skills via jsDelivr com cache offline → 5. MP3 → MIDI → remix. |
| Falta / risco | A branch está 3 commits atrás e toca `app.rs`/`menu.rs` — vai conflitar com as integrações de skin; rebase só depois que as skins pousarem. Não integrar antes do Passo 6 existir (não há onde o gerador escrever). |

---

## 8. FALHAS / GAPS — tudo que falta, está duplicado, sem dono ou sem verificação

### G-1. Duas frentes no mesmo prato (skins) — RISCO ALTO
Existe uma frente de skins no **chat principal** (303s/808/909 + deploy
único) e a frente deste side chat (303-fix, 808, 909, FX, clássica, paisagem,
foco) — e o sampler-load (chat principal) mexe nos mesmos arquivos
(`assets/ui/layout.tsv`, `panel.svg`, `parts.rs`, `skin/svg.rs`) que as
branches daqui. Nenhuma das duas frentes vê o trabalho da outra até o merge.
**O que fazer (unificação):**
1. **Uma fila única de integração: esta revisão (§§1–3).** Nenhuma branch de
   skin pousa fora dela; a frente do chat principal entra na fila com os
   mesmos gates (não é uma fila paralela).
2. **Um integrador por vez, uma branch por vez** (§3.1): rebase → gates →
   merge → deploy → verificação ao vivo → próxima.
3. **Refs v2 commitadas uma vez** (§0) — depois disso, nenhuma frente usa
   cópia solta do mockup.
4. **Deploy por instrumento** (decisão 17:14) — o deploy único com tudo junto
   está substituído; quem dispara o Pages é só o integrador.
5. **Congelar `assets/ui/*` enquanto uma placa está sendo integrada** — as
   branches de comportamento (paisagem, foco) pousam depois das placas.
6. **Sampler: uma frente só** — o painel é do `web-sampler-load` (chat
   principal); o side chat não abre segundo agente de painel. Formatos é do
   `sampler-formats` (engine, sem painel).
7. **Verificar com o chat principal antes da 303-fix terminar:** se a frente
   de lá está fazendo a mesma 303, fechar uma das duas — duas 303s no mesmo
   merge é retrabalho certo. (Este revisor não tem visão do chat principal;
   a confirmação é do supervisor.)

### G-2. Referências v2 fora do git
As 6 imagens v2 só existem soltas no worktree principal + em
`~/workspace/user/files/`. Se o worktree for limpo, somem. **Ação:** §0 —
committar na primeira branch a pousar.

### G-3. Lixo não commitado em `site/img/` (nunca commitar)
Dezenas de `media-generation-*` (variantes de logo rejeitadas, .webp + .json)
no `git status` do main. **Ação:** não commitar; limpar no fim da Fase 1
(`git clean` só nesses nomes, com lista antes).

### G-4. Gates mortos pela VM — 6 branches paradas no mesmo lugar
808, FX, logo grudado, rádio, eng-plan (`orb-plugin` check) e Passo 5: todos
têm código pronto e gate morto por SIGTERM/SIGKILL/OOM. **Ação:** janela de
VM quieta (um build por vez, `CARGO_BUILD_JOBS=1` na suíte do `orb-ui`) e
re-rodar os gates listados em §§1–3 antes de qualquer merge. Nenhum merge
sem o gate correspondente — "pronto mas não certificado" não pousa.

### G-5. CI vermelho no main — 9 falhas sem dono
`cargo test -p orb-ui --no-fail-fast`: 9 falhas pré-existentes; CI de testes
vermelho. **Ação:** designar um dono (task pequena, fora da fila de skins —
não travar os deploys por ela, mas não deixar sem dono: ela mascara
regressões reais).

### G-6. "Exportar.rbs padrão" não existe
A ação está decidida (ROADMAP §4, `.rbse` canônico) mas não há código.
**Ação:** dono = Passo 9 do Módulo 5 ou task pequena antes da Fase 6.

### G-7. Foco sem relatório final
Branch `web-focus-fullscreen` tem commit `133a726` e nenhum relatório do
agente. **Ação:** cobrar o relatório (o que mudou, commit, como verificar)
antes de integrar; sem ele, o item não entra na fila.

### G-8. APK v1.0.2 sem retorno do Elton
Enviado 04/12 12:08; sem resposta se funciona. **Ação:** perguntar; se
ainda fechar, ler a causa na tela de fallback.

### G-9. Rádio offline sem decisão
O rádio baixa o índice publicado a cada ligar; sem rede, avisa que a coleção
não está disponível. Embutir/pré-baixar o índice é decisão aberta do Elton.
**Ação:** não implementar sem a decisão; registrar quando ele responder.

### G-10. Decisões abertas sem dono (não travam o resto)
- Upstream PR #8 (instrumento VST3, 26.842 adições): portar ou só comparar?
- Trazer GENERATE + LFO do ORB-338X?
- T10: isolamento de processo v1 (recomendação: não); teto 16 MiB no blob
  (adotado).
- T11 D1–D7 (D8 decidido).
- MIDI Learn / tocar nota ao vivo (task-194 decide → task-195 implementa).
- `zstd` no state do plugin (one-way); export CLAP (reverte decisão 22/11).
- Load de mod original via DAT/ISO em runtime (conflita com "só mods
  recryptados").
**Ação:** manter a lista em `memory/eng-plano.md` §6; nenhuma delas entra na
fila sem decisão do Elton.

### G-11. ROADMAP.md desatualizado (documentação, não código)
Fase 1 ainda se lia "EM ANDAMENTO" quando já estava em redesenho; Fase 3
marcada "CONCLUÍDA" quando o bug do rádio apareceu depois; §3.2 para em
03/12. **Ação:** atualizar ROADMAP §6 no commit de entrega de cada fase
(quem integra atualiza o status da fase que pousou — uma linha, sem
reescrever o plano).

### G-12. T8 (sampler) — restos abertos
Páginas de barra do sampler além de uma, mixer5 meter, persistência do
estado do 3-M4T1C no `.rbs` (a Decide D5 da suíte depende dela) e o smoke
test do Elton no standalone Windows. **Ação:** a persistência entra com o
Passo 6 (`RPLG`); o resto vai para a Fase 8 (infra) salvo ordem contrária.

### G-13. AI engine sobre base antiga
Branch `ai-engine` baseada em `99f0fd4` (3 atrás), tocando `app.rs` e
`menu.rs`. **Ação:** não integrar antes do Passo 6; rebase só depois das
skins (§7).

### G-14. `sampler-formats` 7 commits atrás do main
Rebase longo pendente; quanto mais o main andar (skins + Módulo 5), maior o
risco de conflito. **Ação:** rebasar e integrar logo após a 1b (é engine,
não toca em placa — conflito improvável, mas o atraso acumula).

---

## 9. Runbook de deploy por instrumento (o integrador executa)

1. Branch rebaseda sobre o main atual, gates verdes (salvo as 9 conhecidas),
   QC skill rodada, `memory/state.md` atualizado na branch.
2. Merge/push ao main (Módulo 5: push direto; skins: merge pelo integrador).
3. `gh workflow run pages.yml --repo esaaraujo-lab/Reborn-338` e aguardar o
   run ficar `success` (~3 min; último run ok: `47389015692`).
4. Abrir `https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern` (e
   `?skin=classic` quando for o caso) com hard refresh — cache de ~10 min.
   Conferir o item da tabela de verificação (§1) e o som.
5. Se o Elton reprovar no celular, o item volta para a branch (não se
   "conserta no main").
6. Espelhar skills/agentes/scripts novos no Drive (`sync_drive.sh`) — regra
   permanente.

## 10. Resumo da sequência (para colar no `state.md` ao integrar)

1. §0 refs v2 commitadas → 1a 303 → deploy → 1b 808 → deploy → 1c FX →
   deploy → 1d 909 → deploy → 1e sampler → deploy → 1f logo → 1g clássica →
   1h paisagem/foco → 2. Módulo 5 passos 6–9 (gate do Passo 5 antes do 6) →
   3. rádio, sampler-formats, eng-plan → 4. T10 fases 1–4 → 5. T11 suíte →
   6. Android (v1.0.2 primeiro, nativo depois) → 7. Reborn AI (após Passo 6).
   Regra de ouro: **motor pronto, skin exata, um instrumento por vez, deploy
   com verificação ao vivo; modularização só depois das skins.**
