# Clonar a 303 do ORB-338X — plano (branch `orb-303-clone`, 04/12/2026)

Elton rejeitou o desenho Pillow da 303 ("ficou horrível") e mandou CLONAR a 303
real do ORB-338X e colocar no nosso projeto. Não desenhar nada: portar arte +
layout + fiação de UI do painel REAL do ORB. Este branch substitui o trabalho do
painel da 303 do branch `web-303-mockup-fix` (pausado, não tocar no worktree dele).

## Fonte (SÓ LEITURA)

`~/workspace/src/ORB-338X` (clone de `lovkov-ops/ORB-338X`, HEAD `a48b117`).
Nunca editar, committar ou criar tarefas lá — o `AGENTS.md` dele rege aquele repo.

## Mapeamento — o que define a 303 no ORB

Painel 624×510 (`crates/orb-ui-art/src/layout.rs:19`, `crates/orb-ui/src/layout.rs:4`).
`INSTR_X = 90.0`; fileiras em `oy = 50 + 115*r` — tb303_1 em y 50, tb303_2 em y 165,
tr808 em 280, tr909 em 395. Coluna PATTERN à esquerda (x 16, `bg_pattern`).

- **Arte** (`crates/orb-ui-art/src/parts.rs`, `layout.rs:313-315` `tb303()`):
  `bg_tb303` 366×115 (`parts.rs:1418`, `face()` + rótulos embutidos: WAVEFORM, TUNE,
  CUTOFF, RESO, ENV MOD, DECAY, ACCENT, RATE/SYN/WF/AMT por knob, banda de teclas
  com nomes das notas); `knob_303` (body+pointer), `knob_lfo` (body+pointer, 12×12),
  `lfo_mode_00..11` (4 estados, 23×11), `stepled_off/on/play/sel` (8×8),
  `switch_wave_0/1`, `key_white/black_rest/pressed/scale`,
  `btn_rndm_rest`, `btn_clear_rest`, `btn_pitch_rest`, `btn_flag_rest`,
  `bank_btn_A-D_off/on`. Arquivos SVG em `assets/ui/` (376 arquivos, `layout.tsv` 924 linhas).
- **Layout** (`assets/ui/layout.tsv`): 79 entradas por 303, 158 no total.
  Por 303: `wave` (hswitch), `sub` (knob_lfo), `tune/cutoff/reso/envmod/decay/accent`
  (knob_303 27×27), por parâmetro (cutoff/reso/envmod/decay/accent) `_lfo` + `_amt`
  (lfoknob knob_lfo) + `_lfo_mode` (lfomode), `stepled1..16`, `generate` (trigger
  btn_rndm_rest), `pitch_led/pitch_button/clear`, `key0..key12` + `keyN_led`,
  `down/up/accent/slide` + `_led`, `note_pause` + `note_led`.
  Coluna MIX (`mixer1`, x 460–522): `activity` (chanled), `solo` (toggle),
  `meter`, `pan` (knob_22), `level` (fader), `delay/dist/pcf/comp` (knob_small) +
  labels, `eq_hi/mid/lo` (knob_small), variantes `rvrb/cho/fla/pha` e `*_b`, `c`
  (ccompkey). Total 164 entradas `mixer*`.
- **UI** (`crates/orb-ui/src/`): `app.rs`, `art.rs`, `arranger.rs`, `lfo.rs` (621 linhas),
  `model.rs` (3141), `generate.rs` (862), `rbsx.rs`, `undo.rs`, `behavior.rs` (440),
  `layout.rs` (203), `fonts.rs` (Inter). A lógica GENERATE/LFO mora em `generate.rs` /
  `lfo.rs` — é da outra frente, NÃO é deste branch.

## Mapeamento — o nosso lado hoje (main `ad31989`)

- Painel 624×740 (`crates/orb-ui-art/src/layout.rs:16-17`). Fileiras: transport 0–50,
  faixa de efeitos 50–165, tb303_1 em y 165, tb303_2 em y 280, tr808/tr909/sampler até 740.
- 303 hoje: 106 entradas (`assets/ui/layout.tsv`), `bg_tb303` 518×115 em (90,165) e
  (90,280); 6 knobs `knob_303` 30×30 em y 177 (x 197–477, passo 56); display
  `edit_step` em (568,190); `back/step`, `pitch_led/button`, `clear`, piano
  `key0..key12` + LEDs, `down/up/accent/slide/note`. Coluna PATTERN própria
  (`pattern2`, `pat_btn_*`, x 20–82).
- `crates/orb-ui/src/controller.rs` conhece os kinds `knob/fader/switch/toggle/radio/
  trigger/grid/hswitch/vswitch` e os não-interativos `area/steps/display/led/meter/
  modview`. NÃO existem `lfoknob`, `lfomode`, `stepled`.
- `crates/orb-ui-art/src/parts.rs` tem `knob_303` (ponteiro `#ff7a1c`) e
  `switch_wave_0/1`, mas NÃO tem `knob_lfo`, `lfo_mode_*`, `stepled_*`,
  `btn_rndm_rest`, `btn_clear_rest`, `btn_pitch_rest`.

## Decisões de adaptação (registradas; Elton > plano)

1. **A placa continua 518 de largura** (nosso rack; `bg_tb303` 518×115 em x 90–608).
   A arte do `bg_tb303` do ORB (366×115) é REDESENHADA a 518 no estilo dele —
   nunca esticada. Coordenadas re-derivadas (nosso passo de knobs é 56), tamanhos
   dos controles mantidos, ordem/estrutura do ORB mantida.
2. **Fileiras continuam em y 165 / 280** — a faixa de efeitos no topo continua.
3. **Coluna PATTERN não muda** (nossa `pat_btn_*`); o clone é o painel da 303, não a coluna.
4. **Sem marca ORB-338X em lugar nenhum.** Nome do instrumento `TB-303` continua
   (é o instrumento, como TR-808/TR-909); nome do app continua Reborn 338.
5. **Sem display por fileira na 303** — o ORB não tem; a coluna MIX ocupa a ponta
   direita. Tempo continua no transport.
6. **Persistência do estado LFO/GENERATE = chunk `RGEN` v1 no `.rbse`**, conforme o
   Decide da frente de funções (branch `orb-338x-features`, `memory/state.md` e
   `memory/orb-338x-features-plano.md` §1.5/§2.5). NÃO criar outro chunk, NUNCA `.rbsx`.
   Ler esse plano antes de definir qualquer estado persistido.
   **REVERTIDA pelo Elton em 22:08** — "nosso sistema deve ser compatível com rbsx
   tambem": o Reborn deve abrir e salvar `.rbsx` além de `.rbs`/`.rbse`. A persistência
   passa a ser da frente de compatibilidade `.rbsx` (agente lançado em 22:08); o clone
   do painel só guarda estado de UI e segue o que aquela frente definir.
7. **Lógica GENERATE/LFO é da outra frente** (`orb-338x-features`). Aqui é o painel:
   os controles existem e guardam estado de UI; o botão RNDM abre o menu GENERATE
   (gancho; se o menu ainda não existe neste branch, deixar o gancho + registrar
   em `state.md`). Não implementar o algoritmo GENERATE nem a modulação LFO aqui.
8. **Coluna MIX**: `pan/level/solo` ligam aos canais do mixer (`model.rs` já tem
   `fader("mixer1.level")` etc.); `delay/dist/pcf/comp` ligam aos parâmetros do
   rack de efeitos dedicado (Passo 5); `eq_hi/mid/lo` ao EQ do canal. Se um
   parâmetro de motor ainda não existir, guardar só o estado de UI e registrar o
   gap em `state.md` — não inventar comportamento de motor.
9. **Kinds novos em `controller.rs`**: `lfoknob` (mini-knob), `lfomode` (botão de
   4 estados), `stepled` (LED de 4 estados off/on/play/sel) — ou mapear para kinds
   existentes; quem implementar decide e registra.
10. **Fonte Inter** conforme a direção da skin; coordenar com a frente da skin e NÃO
    duplicar o carregamento da fonte.
11. **Tudo na vertical (Elton, 04/12 21:42):** a única mudança no clone é o arranjo —
    as fileiras 303 clonadas do ORB empilham na vertical como no nosso rack (uma
    acima da outra, tela de celular, fit-to-width), NÃO no grid largo de desktop do
    ORB. O painel da 303 em si (knobs, piano, EDIT STEP, MIX) fica como no ORB; o
    arranjo é vertical. Na prática: fileiras em y 165/280, largura 518, coluna MIX
    dentro de cada fileira; não replicar o arranjo de desktop do ORB com
    mixer/master ao lado das máquinas.
12. **Painel metálico com redes metálicas (Elton, 04/12 21:55):** o painel da 303
    clonada é metálico com textura de grade/malha metálica (metal escovado + áreas
    de grade perfurada/malha, tipo grelha de alto-falante, discreta e sóbria);
    layout e controles ficam como no ORB. Implementar na arte SVG do painel
    (`bg_tb303`): gradientes metálicos + padrão de malha/furos, mantendo rótulos e
    controles legíveis (a malha não pode competir com o texto nem com os
    controles). Nome continua Reborn 338.
13. **Fundo do painel APROVADO (Elton, 04/12 22:05):** o fundo da 303 clonada é o
    arquivo aprovado `~/workspace/your_files/fundo-painel-303.svg` (SVG único,
    366×115, viewBox 366×115) + preview `fundo-painel-303.jpg` + script
    reprodutível `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py` — no
    lugar do `bg_tb303` do ORB. Metal escovado (gradiente
    #e3e5e9→#c9cbd1→#b3b6bc→#c6c9ce + sheen) + micro-malha na face (pattern mesh
    6×6) + painel de grade perfurada no meio (pattern meshBold 10×10) + rótulos
    em Inter (33 `<text>`). O bloco PATTERN (bg_pattern 70×115) e a coluna MIX
    (bg_mixer) continuam como SVGs separados — este fundo é só o painel. Knobs,
    botões, LEDs e teclas continuam sendo peças separadas por cima dele.
    Atenção: (1) a placa é 518 de largura, o SVG é 366 — adaptar via o script
    reprodutível para 518 (regenerar com os parâmetros de largura, não esticar o
    SVG); (2) os rótulos estão como `<text>` em Inter — converter para caminhos
    se o build exigir (o ORB faz assim); (3) DEFEITO no preview: o rótulo "EDIT
    STEP" colide com o 4º grupo "RATE SYN WF AMT" — corrigir a posição dele na
    portagem (acima do bloco de LEDs EDIT STEP, sem sobrepor os rótulos do LFO).
14. **Mais três fundos aprovados (Elton, 04/12 22:11) — os quatro juntos são o
    conjunto:** arquivos em `~/workspace/your_files/` (SVG + preview JPG de
    cada) + script reprodutível
    `~/workspace/tools/reborn-rack-pillow/fundos_808_909_moderno.py`:
    (1) `fundo-painel-808.svg` (366×115) — 808 em PRETO METÁLICO BRILHANTE
    (preto brilhante com gloss forte, rótulos claros #e9edf2, nomes creme
    #f7f1c2); usa no lugar do `bg_tr808.svg` do ORB. (2)
    `fundo-painel-909.svg` (366×115) — 909 com as CORES ORIGINAIS (creme
    #dcd9d0, laranja #f08a24, texto escuro #1b1c1e, grade metálica à direita);
    usa no lugar do `bg_tr909.svg` do ORB. (3) `fundo-painel-moderno.svg`
    (624×740) — fundo do painel de instrumentos modernos, compatível com as
    cores do ORB (azul-marinho #1d2127, faixa teal #3b8a8f com REBORN 338, linha
    laranja #f08a24, faixas de grade metálica onde assentam as fileiras); é o
    fundo do rack/painel moderno (já está em 624×740, tamanho cheio). Rótulos
    como `<text>` em Inter — converter para caminhos se o build exigir. Knobs,
    botões e teclas continuam peças separadas por cima. Os 808/909 (366×115)
    adaptam para 518 via o script (não esticar), como o da 303. Conferir na
    portagem (não inventar, adaptar via o script ou registrar o gap): (a) o
    fundo da 909 traz 12 colunas de instrumentos no padrão do ORB (AC BD SD LT
    MT HT RS CP CH OH CC RC) — conferir contra o layout da nossa 909 (a nossa
    tem 11, com HC e CR/RD) e adaptar os rótulos via o script se preciso; (b)
    as 4 faixas de grade do fundo moderno — conferir se alinham com as posições
    das nossas fileiras e adaptar via o script se preciso.
    **Reversão (Elton, 04/12 22:08, NÃO é desta frente):** a decisão 6
    (persistência só via RGEN, nunca .rbsx) foi REVERTIDA — o sistema também
    será compatível com .rbsx; isso é da frente de funções, não se define
    persistência aqui.
11. **Arranjo TODO NA VERTICAL (Elton, 21:42).** A única mudança no clone: as fileiras
    303 clonadas do ORB empilham na vertical como no nosso rack (uma acima da outra,
    tela de celular, fit-to-width), não no grid largo de desktop do ORB. O painel da
    303 em si (knobs, piano, EDIT STEP, MIX) fica como no ORB; só o arranjo é vertical.
12. **Painel METÁLICO COM REDES METÁLICAS (Elton, 21:55).** Layout e controles ficam
    como no ORB, mas a superfície do painel ganha acabamento metálico com textura de
    grade/malha (metal escovado + áreas de grade perfurada/malha, tipo grelha de
    alto-falante, discreta e sóbria). Implementar na arte SVG do painel (gradientes
    metálicos + padrão de malha/furos no `bg_tb303`), mantendo rótulos e controles
    legíveis; conferir o preview.
13. **Fundo do painel APROVADO (Elton, 22:05).** Usar
    `~/workspace/your_files/fundo-painel-303.svg` (366×115, como o `bg_tb303` do ORB)
    como o fundo da 303 clonada, no lugar do `bg_tb303.svg` do ORB. Metal escovado +
    micro-malha na face + painel de grade perfurada no meio + rótulos em Inter
    (33 `<text>`); script reprodutível em
    `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py`, preview em
    `fundo-painel-303.jpg`. Adaptar para a placa de 518 via o script (não esticar).
    Rótulos `<text>` → caminhos se o build exigir (o ORB faz assim). Bloco PATTERN
    (`bg_pattern` 70×115) e coluna MIX (`bg_mixer`) continuam SVGs separados.
    Knobs, botões, LEDs e teclas continuam peças separadas por cima. DEFEITO visto
    no preview: o rótulo "EDIT STEP" colide com o 4º grupo "RATE SYN WF AMT" —
    corrigir a posição na portagem.
14. **Fundos 808/909/moderno APROVADOS (Elton, 22:11).** Os quatro fundos juntos são o
    conjunto do clone (303 já enviado antes). `~/workspace/your_files/` (SVG + JPG
    cada) + script `~/workspace/tools/reborn-rack-pillow/fundos_808_909_moderno.py`:
    (1) `fundo-painel-808.svg` (366×115) — 808 PRETO METÁLICO BRILHANTE (gloss forte,
    rótulos #e9edf2, nomes creme #f7f1c2), no lugar do `bg_tr808.svg` do ORB;
    (2) `fundo-painel-909.svg` (366×115) — 909 CORES ORIGINAIS (creme #dcd9d0,
    laranja #f08a24, texto #1b1c1e, grade metálica à direita), no lugar do
    `bg_tr909.svg` do ORB; (3) `fundo-painel-moderno.svg` (624×740) — fundo do
    painel moderno (azul-marinho #1d2127, faixa teal #3b8a8f com REBORN 338, linha
    laranja #f08a24, faixas de grade onde assentam as fileiras). 808/909 adaptam
    para 518 via o script (não esticar); moderno já está em tamanho cheio. Rótulos
    `<text>` Inter → caminhos se o build exigir. Conferir na portagem: (a) o fundo
    da 909 traz 12 colunas no padrão do ORB (CP, CC, RC) contra as 11 da nossa 909
    (HC, CR/RD) — adaptar os rótulos via o script se preciso; (b) as 4 faixas de
    grade do fundo moderno contra as posições das nossas fileiras.

## Divisão do trabalho

- **Worker 1 — arte + layout:** portar as partes (`knob_lfo`, `lfo_mode_*`,
  `stepled_*`, `btn_rndm/clear/pitch/flag`, `key_*_pressed/scale`, redesenhar
  `bg_tb303` a 518 no estilo ORB, comparar e alinhar `knob_303`/`switch_wave_*`);
  reescrever `tb303()` em `crates/orb-ui-art/src/layout.rs` com as 79 entradas
  por 303 + coluna MIX; rodar `cargo run -p orb-ui-art -- gen` + `check`;
  commit + push do branch.
- **Worker 2 — fiação de UI:** kinds novos em `controller.rs`/`behavior.rs`; ligar
  controles ao `model.rs` (LFO, EDIT STEP, RNDM, piano, MIX); persistência via
  `RGEN` (alinhada com a frente de funções); gates direcionados + QC.
- **Gates:** `orb-ui-art gen` + `check`; `cargo check -p orb-ui-art -p orb-ui`;
  `cargo test -p orb-ui --lib` (direcionado); `cargo +nightly-2026-10-18 fmt --all --check`;
  clippy wasm. Linha de base: 9 falhas pré-existentes (1 `part_textures` + 2 `skin` +
  6 `wired`) — não pode crescer. VM: `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`,
  sem builds em paralelo. Skill de QC (`~/workspace/custom-skills/qc-reborn-338/SKILL.md`)
  antes de reportar.

## Estado

- 04/12 21:25 — worktree `~/workspace/src/Reborn-338-orb-303-clone`, branch
  `orb-303-clone`, base `ad31989`. Mapeamento feito (este arquivo). Worker 1 a lançar.
