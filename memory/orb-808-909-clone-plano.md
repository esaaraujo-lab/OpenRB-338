# Clonar a 808 e a 909 do ORB-338X — plano (branch `orb-808-909-clone`, 05/12/2026)

Ordem do Elton (05/12 03:23): clonar os painéis REAIS da TR-808 e da TR-909 do
ORB-338X, arte + layout, mesmo método do clone da 303 (branch `orb-303-clone`,
commits 66de4da arte+layout e 56b00b1 fiação, merge 0d7d8ea). SÓ as fileiras
808 e 909 — não tocar nas 303. Este passo é ARTE + LAYOUT; a fiação dos
controles novos (orb-ui) é o passo seguinte, como foi na 303.

## Fonte (SÓ LEITURA)

`~/workspace/src/ORB-338X` (clone de `lovkov-ops/ORB-338X`, HEAD `a48b117`).
Nunca editar, committar ou criar tarefas lá — o `AGENTS.md` dele rege aquele repo.

## Mapeamento — o que define a 808/909 no ORB

Painel 624×510 (`crates/orb-ui-art/src/layout.rs`), `INSTR_X = 90.0`; tr808 em
`oy = 280`, tr909 em `oy = 395`; mixer3/mixer4 na coluna MIX (x 460–522).
`assets/ui/layout.tsv` (924 linhas): tr808 67 entradas, tr909 69, tr808f/tr909f
(as faces FLIP) 88 cada, mixer3/mixer4 41 cada.

- **808** (`layout.rs:478`): 22 knobs `knob_808_red/white` 13×13, colunas a
  29,5 px (`col808`, centro 20,5+29,5k); 5 `slotN_switch` (vswitch
  `switch_808_1`); `flip` (toggle `flip_off` 17×14, coluna AC, y 30,5);
  `mute1..11`/`solo1..11` (kind `sololed`, `drum808mute/solo_off` 7×7, à
  direita do knob LEVEL: x centro+8, y 8/15); `select_bd` (area `sel_22x14`);
  16 steps `step808_{red,orange,yellow,white}_{on,off}` 17×22, passo 22.
- **909** (`layout.rs:580`): 28 knobs `knob_909` 12×12 em 17 colunas a 21 px
  (centros 15+21i); `flip` (toggle `flip909_off` 17×14, y 55,5, coluna AC);
  `flam` (knob) + `flam_button` (toggle `toggle_flam_off` 15×22); `mute1..11`/
  `solo1..11` (`drum909mute/solo_off` 9×9, lado a lado, centrados no grupo,
  y 14,5); `select_bd`; 16 steps `step909_0..3` 20×22, passo 21.
- **Arte** (`parts.rs`): `bg_tr808`/`bg_tr909` 366×115 (`bg_808`/`bg_909`,
  `flip=true` dá as faces `bg_tr808_flip`/`bg_tr909_flip`); `flip_off/on`
  (tecla creme + LED redondo: cinza off, vermelho on); `flip909_off/on`
  (tecla clara + pílula: escura off, laranja on); `drum808mute/solo` (LED
  redondo 7×7: off branco 0,25 + anel escuro, mute on verde #53d86a, solo on
  âmbar #ffb000); `drum909mute/solo` (LED redondo 9×9, off preto 0,19 + traço,
  on verde/âmbar). FLIP vira o painel: a face FLIP (tr808f/tr909f) mostra KIT +
  PAN + 4 lâmpadas de efeito por som.
- **MIX** (`mixer3/4`): activity (chanled), solo, meter, pan (knob_22), level
  (fader), delay/dist/pcf/comp (knob_small) + labels, eq_hi/mid/lo, variantes
  rvrb/cho/fla/pha e `*_b`, `c` (ccompkey) — mesma estrutura do mixer1/2.

## Mapeamento — o nosso lado hoje (main `0d7d8ea`, com o clone da 303)

- Painel 624×740. Fileiras: transport 0–50, faixa de efeitos 50–165,
  tb303_1 y 165, tb303_2 y 280, tr808 y 395, tr909 y 510, sampler y 625.
  Placas 518 de largura (x 90–608); MIX da 303 (`mix303_1/2`, `bg_mix303`
  70×115) em x 538–608.
- 808 hoje: 67 entradas, knobs a 22 px (x 14+22i), steps 12,6×19 passo 16,
  `mod_view` em (367,2; 399,2), sem flip, sem mute/solo. 909 hoje: 74
  entradas, knobs na tabela `KNOBS_909` (quase as do ORB, ±1 px), steps
  16,4×16,8 passo 21, `flam` + `flam_button` já existem, sem flip, sem
  mute/solo. Knobs, steps, switches, sel e `toggle_flam` JÁ existem no nosso
  `parts.rs` (trabalho anterior, não do ORB).
- `bg_tr808`/`bg_tr909` hoje são os da decisão 14 do clone da 303 (518×115,
  redesenhados em código em `parts.rs:2444/2730`, rótulos como outlines via
  `text()`): 808 preto brilhante, 909 creme original.

## Decisões de adaptação (registradas; Elton > plano)

1. **Placas continuam 518 de largura** (nosso rack; `bg_tr808`/`bg_tr909`
   518×115 em x 90–608), como a 303 clonada. A arte do ORB (366×115) e os
   fundos industriais aprovados (366×115) são REDESENHADOS a 518 no estilo
   deles — nunca esticados. Coordenadas re-derivadas (nosso passo de knobs é
   22 na 808, o da 909 já é o do ORB), tamanhos dos controles mantidos,
   ordem/estrutura do ORB mantida.
2. **Fileiras continuam em y 395 / 510** — tudo na vertical como o nosso rack.
3. **Coluna MIX espelhada**: `mix808`/`mix909` em (538, 395)/(538, 510),
   `bg_mix808`/`bg_mix909` com a mesma arte do `bg_mix303`, estrutura do
   mixer3/4 do ORB (activity/solo/meter/pan/level/delay/dist/pcf/comp/
   eq_hi/mid/lo + variantes + `c`). Os canais são o 3 (808) e o 4 (909).
4. **Fundos industriais aprovados** (Elton, 05/12 03:23): `bg_tr808` e
   `bg_tr909` passam a ser os fundos de
   `~/workspace/your_files/fundo-painel-808-industrial.svg` e
   `fundo-painel-909-industrial.svg` (gunmetal escuro + grade perfurada +
   rebites + laranja hard techno; script
   `~/workspace/tools/reborn-rack-pillow/fundos_industriais.py`), redesenhados
   a 518 em código, rótulos como outlines (zero `<text>`, `text()` já
   converte). Os SVGs aprovados em `your_files/` NÃO são reescritos (são o
   registro aprovado). Desvios do script corrigidos na portagem (os rótulos
   dele têm erros: 909 com LEVEL/TUNE trocados na linha de y 46 e DECAY/TONE
   aproximados em y 73; 808 com PARAM2[10]=DECAY e PARAM3[9]/[10] vazios —
   os nossos rótulos atuais, tirados de `KNOBS_808`/`KNOBS_909`, estão
   certos e são mantidos). Esquema de rótulos mantido (nomes nos chips/
   pills, param acima de cada fileira de knobs); a 909 vira gunmetal, então
   a tinta dos rótulos passa a clara (#d7d9dc) e a grade da direita passa a
   escura (#1b1d1f); "STEP SEQUENCER" da 808 passa a laranja; rebites nos
   cantos + meio (8/510/259, 8/107), como o script.
5. **FLIP: só o botão neste passo.** O botão `flip`/`flip909` (arte + entrada
   no layout) entra agora; as faces FLIP (`tr808f`/`tr909f`: KIT + PAN + 4
   lâmpadas de efeito por som, 88 entradas cada) e a troca de face são
   trabalho seguinte (fiação + faces), como o RNDM da 303, que entrou como
   gancho. Registrar o gap em `state.md`.
6. **Mute/solo re-derivados**: 808 — à direita do knob LEVEL, x centro+8,
   y 8/15, 7×7 (fórmula do ORB; no nosso passo de 22 a folga é 0,5 px);
   909 — par 9+9 centrado no grupo, y 14,5 (fórmula do ORB). Partes novas
   `drum808mute/solo_off/on`, `drum909mute/solo_off/on` desenhadas com
   `led_round` (mute "G" verde, solo "Y" âmbar; off apagado), com bleed 3
   (o halo do LED on passa da caixa). `flip_off/on` (17×14, tecla creme +
   LED redondo cinza/vermelho) e `flip909_off/on` (17×14, tecla clara +
   pílula escura/laranja) desenhados com os helpers `rect`/`circle`.
7. **`rack.add` muda de casa.** O botão `+` mora em (551, 551), na margem
   direita livre da fileira da 909 — margem que a `mix909` ocupa. Nova casa:
   a margem direita livre da fileira da 808 (456–538), em (481, 436),
   centrado (32×32; 481 = 456+(82−32)/2, 436 = 395+41). `rack_layout::build`
   passa a usar `row_tops[2]+41` sem módulos e `row_tops[2]−4` com a 808
   colapsada; teste `the_add_button_follows_the_last_band` atualizado.
   Sem isso o preview mostraria o `+` sobre o fader da MIX da 909.
8. **Fiação fora deste passo** (como na 303): kind novo `sololed`, o alias
   `mix808`/`mix909` → canais 3/4, `flip`/`mute`/`solo` no modelo e
   `row_of_section` para `mix808`/`mix909` ficam para o passo de fiação.
   Bandas extras de 808/909 (`clone_section`) também não ganham MIX aqui —
   igual às 303 extras, que não ganham `mix303`.
9. **Sem marca ORB-338X em lugar nenhum.** Nomes dos instrumentos `TR-808`/
   `TR-909` continuam; nome do app continua Reborn 338.
10. **Só a moderna muda**; a clássica fica congelada.

## Passos

1. `rack.add` → (481, 436) + `build()` + teste. Commit + push.
2. Arte: `flip*`, `drum*` novos; `bg_tr808`/`bg_tr909` industriais a 518;
   `bg_mix808`/`bg_mix909`; gradientes em `svg.rs` se preciso. `gen` +
   `check` 0 problemas. Commit + push.
3. Layout: `flip` + `mute/solo` nas fileiras; `mix808()`/`mix909()`;
   `gen` + `check` + preview conferido. Commit + push.
4. `state.md` + este plano. Commit + push.
5. Faces FLIP: `bg_tr808_flip`/`bg_tr909_flip` + lamps `flip808/909lamp` +
   `sel_22x14`; `tr808f()`/`tr909f()` no layout (KIT + 11 PAN + 44 lamps);
   `compose` pula as faces (o painel demo mostra FLIP off). Commit + push.
6. Fiação: kind `sololed`, `mix808`/`mix909` → canais 3/4, `flip`/`mute`/
   `solo` no modelo, `row_of_section`, `Frame.hidden` por `Ctl`, fundo
   FLIP no `paint`. Commit + push.
7. Persistência: `GenState` ganha `flip`/`drum_solo`/`drum_mute`/`pan`/
   `lamps` (formato de linha do ORB); `is_gen_key` + `gen_state()`/
   `set_gen_state()`. Commit + push.
8. `state.md` + este plano. Commit + push.

## Verificação

`cargo run -p orb-ui-art -- gen` + `check` (0 problemas), `cargo check
-p orb-ui-art -p orb-ui`, `cargo test -p orb-ui-art`, `fmt` nightly
pinado, preview `panel_1x.png` conferido (fileiras 808/909 industriais,
alinhadas com a 303, MIX à direita, sem `+` sobreposto). QC
`qc-reborn-338` no fim; baseline de falhas pré-existentes: 9 (1
`part_textures` + 2 `skin` + 6 `wired`).
