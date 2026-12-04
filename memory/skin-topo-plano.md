# Plano — skin do topo + faixa de efeitos horizontal (OpenRB-338)

Data: 2026-12-03. Estado: **plano, nada implementado**. Branch main, HEAD `3905ab1`.
Regra deste plano: ler código apenas; nenhum `cargo` foi rodado aqui (um
`cargo test -p orb-ui` já roda na sessão-pai; 1,5 CPU compartilhada, builds
concorrentes são proibidos). Nenhum arquivo-fonte foi editado; só este plano.

## Decisões fechadas (não re-litigar)

- Skin APROVADA (Elton, 03/12/2026 17:58, "Rack em cima, na horizontal"):
  faixa horizontal de efeitos no topo, máquinas uma abaixo da outra.
  A skin REAL é refeita em vetor em `orb-ui-art` (SVGs + layout, regenerar com
  `cargo run -p orb-ui-art -- gen && -- check`), NUNCA extraída dos mockups.
- Posição anterior (efeitos na coluna da direita, 17:53) e arranjo horizontal
  de máquinas lado a lado (17:43) estão SUPERSEDEIDOS; o que muda é SÓ o tema
  (cores) + a faixa do topo. Layout e função de cada controle não mudam.
- Altura livre: a altura do painel cresce conforme necessário; NUNCA encolher
  ou cortar controles. O tema Classic (bitmaps originais do mod) NÃO muda.
- Mockups em `site/img/` (todos gerados, nunca capturas reais, nunca usar como
  screenshots): `tela-efeitos-topo-full.webp` (referência da tela cheia),
  `tema-efeitos-topo.webp` (a faixa sozinha, seis painéis separados),
  `tema-303.webp`, `tema-808.webp`, `tema-909.webp`,
  `tela-tema-m4t1c.webp` (sampler), `tema-efeitos.webp` (coluna vertical
  ANTIGA — superseded para posição, ainda referência de cor).
- Erros da IA nos mockups que NÃO vão para a tela real: 2ª 303 embaralhada
  (rótulos de bateria, display "82"); 909 virando 2ª 808 ("TR-808", "KIT 12");
  DISTORTION+COMPRESSOR fundidos num painel só (THRESHOLD/RATIO + GAIN
  REDUCTION dentro de DISTORTION) — a faixa real tem SEIS painéis separados;
  fileira de hardware da 303 (knob TEMPO, jacks DC IN / SYNC / CV-GATE /
  AUDIO OUT), marca "Roland" e knob TEMPO da 808; grade 3x16 e 9 faders da
  909; mixer de 8 canais (real: 4 canais + sampler = 5 strips); PCF com
  faders E knobs para os mesmos parâmetros (real: 4 faders + mode switch);
  delay com TIME/DAMP/MIX (real: pan/feedback + triplet); SYNC/TAP, DISTORTION
  TONE, título "EFX-338". Rótulos e controles reais seguem o layout ReBirth;
  mockups são alvo de cor/botão/estilo apenas.
- **Adendo 18:01 (Elton, decisão fechada, §10):** rack de efeitos DEDICADO
  por instrumento (horizontal, sem Master, saída para o Master). §10 é
  adendo a este plano; não muda §§1–9, mas muda o futuro do `layout()` (altura
  dinâmica) — ler §10 antes de desenhar as APIs do §8.

## Correções aos "fatos atuais" do briefing (verificado no código/TSV)

- Painel 624x625 confirmado (`crates/orb-ui-art/src/layout.rs:20-21`,
  `crates/orb-ui/src/layout.rs:8-9`).
- Coluna de efeitos x=526, 82 de largura, confirmada: master y50 h98
  (50..148), PCF y148 h111 (148..259), DELAY y259 h93 (259..352), DIST y352
  h65 (352..417), COMP y417 h93 (417..510). Sampler y510..625 confirmado.
- Pattern sections 70x115 em x=16, y=50+115r, confirmado.
- `bg_ondamoler` é **358 de largura em x=98** (não 366 em x=90 — o 366x115
  em 90 era o plano T10, superseded; o comentário em
  `crates/orb-ui-art/src/layout.rs:591-593` ainda diz 366 e está errado).
- Madeira x=0..16 e x=608..624, altura 625, confirmada; mas o `clipPath` do
  grão da madeira em `crates/orb-ui-art/src/parts.rs:925` ainda tem altura
  **510** (stale desde antes da fileira do sampler) — o grão da madeira já
  não cobre os últimos 115 px hoje; corrigir para a nova altura (§6).
- `s3m_delay` atual é **82 de largura em x=16** (não 70) — o 70 é a proposta
  da Task 2, não o estado atual. `s3m_pcf` 82x55 em (526,510), confirmado.
- `layout_has_every_control` espera 423 controles — confirmado no TSV
  commitado (508 linhas; 85 de geometria; 423 controles). O `wave` do sampler
  (`ondamoler.wave`) CONTA como controle (`is_control` só exclui os 10
  `GEOMETRY_KINDS` de `crates/orb-ui/src/skin/table.rs:13-22`).
- Switches: 10, confirmado (1 `switch` + 2 `hswitch` + 7 `vswitch`).
- `assets/ui/README.md` está stale (diz painel 624x510, madeira 16x510,
  tabela de backgrounds com as origens antigas) — atualizar no commit da skin.
- Comentários stale a corrigir junto: `layout.rs:1059` ("624 x 510"),
  `layout.rs:591-593` (366x115), `crates/orb-ui/src/app.rs:8` e
  `crates/orb-ui/src/skin/mod.rs:36` ("624:625"), `backdrop.rs:31`
  ("624 x 510"), `interaction.rs:2` ("624 x 510"), `main.rs:26`.

---

## 1. Onde a geometria do painel é definida

### 1.1 `crates/orb-ui-art/src/layout.rs` — a fonte da verdade

- `PANEL_W` / `PANEL_H` (`layout.rs:20-21`): `624.0` / `625.0`. Tudo o mais
  deriva daqui (via `layout.tsv`, ver §1.3).
- `layout(parts)` (`layout.rs:208`): constrói `Layout` (backgrounds,
  sections, ctls, overlays, foregrounds) com um `Builder` que carrega
  `(ox, oy)` = origem da seção e soma as coordenadas locais de cada controle
  (`Builder::push`, `layout.rs:99-115`: `x = ox + x_local`). Ou seja: mover
  uma seção = mudar UM par `(ox, oy)` na chamada `b.section(...)`; mover um
  controle dentro da seção = mudar suas coordenadas locais na função da
  seção. As funções por seção: `transport` (231), `pattern` (258),
  `tb303` (278), `tr808` (381), `tr909` (415), `ondamoler` (589),
  `mixer` (650), `master` (668), `effects` (693, inclui `s3m_*`).
- Origens atuais (em `layout()`): transport `(16,0)`; pattern r
  `(16, 50+115r)`; tb303_1 `(90,50)`, tb303_2 `(90,165)`; tr808 `(90,280)`;
  tr909 `(90,395)`; ondamoler `(98,510)`; mixer c `(456, 50+115c)`;
  master `(526,50)`; pcf `(526,148)`; delay `(526,259)`; dist `(526,352)`;
  comp `(526,417)`; s3m_pcf `(526,510)`; s3m_delay `(16,510)`; wood
  `(0,0)` / `(608,0)`.
- `ROW_AREA` (`layout.rs:203`): `(16.0, 50.0, 510.0, 115.0)` — área de
  clique de foco da fileira r: x 16..526, y 50+115r, 115 de altura.
- `knob_span(section)` (`layout.rs:165-173`): 303 → 62, 808 → 36, 909 e
  ondamoler → 41, resto → 64; vai para o `layout.tsv` como `span=` dos knobs.
- `HEADER_METER_MAP` (`layout.rs:176`): `[0,1,1,1,2,2,2,3,3,4,4]`, parâmetro
  `map=` dos header meters.
- `STRIP_808` / `STRIP_909` (`layout.rs:194-195`), `STEP_X0_808` /
  `STEP_Y_808` (374-375), `STEP_X0_909` / `STEP_Y_909` (408-409),
  `STEP_X0_S3M` / `STEP_DX_S3M` / `STEP_Y_S3M` (437-441), `FLAM_909` (410),
  `MOD_NAME` / `MOD_VIEW_808` / `MOD_PICTURE` / `LEGEND_808` /
  `UPPER_CHIP_808` — constantes de geometria interna das seções; não mudam
  com a faixa do topo (só as origens das seções mudam), EXCETO as que
  embutem a origem da seção (ver §1.3).
- `tsv(parts, l)` (`layout.rs:807`): emite o `layout.tsv`. Contém
  **origens hardcoded** que hoje duplicam `layout()`: `(o8, o9) =
  ((90,280), (90,395))` (`layout.rs:922`); `ondamoler.focus` em
  `(98,510)` (`:901`); `ondamoler.row` em `(ax, ay+ah*4)` (`:908-913`);
  `ondamoler.wave` em `(104,530,148,54)` (`:914-920`); as `row` areas em
  `(ax, ay+ah*r)` (`:880-890`). A ordem de desenho dos backgrounds está em
  `order` (`layout.rs:842-866`): wood, transport, logo, por fileira
  pattern/instrumento/mixer, ondamoler, mixer5, master, pcf, delay, dist,
  comp, s3m_pcf, s3m_delay. **A faixa do topo precisa entrar nessa ordem**
  (strip antes das fileiras) e os `bg` novos precisam estar na lista, senão
  `tsv()` dá panic ("no section ...").
- `compose(parts, l)` (`layout.rs:1059`): o painel inteiro como um SVG
  (estado demo). É o que `orb-ui-art check` renderiza em
  `assets/ui/preview/panel_{1,2,3}x.png` — o "screenshot real" para o Elton
  (§8.4).

### 1.2 `crates/orb-ui/src/layout.rs` — o lado do app

- `PANEL_W` / `PANEL_H` (`layout.rs:8-9`): duplicam os consts da art
  (624 / 625). **Os dois precisam mudar juntos** (o teste
  `backgrounds_match_the_art_generator` compara gerador x TSV, mas nada
  compara os dois `PANEL_H` entre si — é convenção, não teste).
- `LAYOUT_TSV` (`layout.rs:21`): `include_str!("../../../assets/ui/layout.tsv")`
  — a tabela commitada. `controls()` filtra por `is_control`.
- `TR808_ORIGIN` / `TR909_ORIGIN` (`layout.rs:33-34`): `(90,280)` /
  `(90,395)` — consts usadas pelos testes; com a faixa, viram `(90,395)` /
  `(90,510)` no caso-base (e ver §10: com racks dedicados deixam de poder
  ser consts).
- `MIN_WINDOW_W/H` (`layout.rs:17-18`): 536 / 485 — independem da altura do
  painel (o maior caso são os editores de padrão, 461 de altura + margem).
  NÃO mudam com a faixa.
- `DIALOG_MARGIN` (`layout.rs:12`): 12.

### 1.3 Como `layout.tsv` é gerado e como as coordenadas mapeiam

- Gerador: `cargo run -p orb-ui-art -- gen` (`crates/orb-ui-art/src/main.rs:28-46`)
  escreve `assets/ui/*.svg` + `panel.svg` + `layout.tsv` a partir de
  `orb_ui_art::generate()` (`crates/orb-ui-art/src/lib.rs:20-31`:
  `parts::all_parts()` + `layout::layout()` + `layout::tsv()` + `compose()`).
  `gen` também REMOVE SVGs órfãos. **Nunca editar `layout.tsv` ou SVGs à
  mão** — o teste `committed_assets_match_the_generator`
  (`crates/orb-ui-art/tests/art.rs:14`) falha se o commitado divergir do
  gerador.
- Uma linha do TSV: `id section kind part x y w h [params]`. `x/y` são
  painel-absolutos = origem da seção + local. `w/h` vêm do tamanho da parte
  (`Builder::size`, `layout.rs:94-98`) — para knobs, de `KNOBS[design]`
  (`parts.rs:33-68`); para displays, `w` dado + `h=16` (`layout.rs:130-145`:
  células de 9x16 centralizadas); para faders, track 15x54 + `handle=11`.
- `params`: `span=` (knobs), `handle=` (faders), `map=` (header meters),
  `on=/off=` (GR LEDs, lane pads, step keys do sampler), `row=` (row areas),
  `glass=/picture=/name=/font=/ink=` (mod view), `plugin=bg_transport_plugin`
  (transport), `cells=` (strips/selects), `slot=/lit=/litsel=` (marks).
- O app lê a tabela em `skin::table::parse` e monta `skin::Layout`
  (`crates/orb-ui/src/skin/mod.rs:57-82`): `size` vem da linha `panel`;
  `controls` = linhas cujo kind não está em `GEOMETRY_KINDS`; `rows` =
  linhas `row`; `strips`/`selects`/`logo` idem. O `View::fit_size`
  (`app.rs:54-68`) escala o painel para a janela a partir de `layout.size`
  — ou seja, a altura NOVA flui sozinha para o app DESDE QUE a linha
  `panel` do TSV diga 740 (ela é gerada de `PANEL_W/PANEL_H` da art,
  `layout.rs:816`).
- Pontos que leem `PANEL_W/H` diretamente (não via tabela) e precisam
  acompanhar: `app.rs:49` (`View::fit`), `main.rs:111` (tamanho inicial da
  janela `[PANEL_W, PANEL_H]`), `embed.rs:250,272-275` (`window_height`,
  `corner_size`), `orb-plugin/src/editor.rs:54-55` (tamanho inicial do
  editor), `theme.rs` (janela de teste `PANEL_W x PANEL_H+MENU_H`).
  Todos usam os consts — mudam sozinhos quando os consts mudam, EXCETO os
  testes com números literais (§7).

### 1.4 Rows / alturas de fileira

- A unidade vertical é a fileira de **115 px**: `pattern()` e `tb303()` usam
  `oy = 50 + 115*r`; `mixer()` usa `50 + 115*c`; `ROW_AREA` tem `h=115`.
  O painel atual é `50 (transport) + 5×115 = 625`.
- A faixa do topo é desenhada como **mais uma banda de 115** (§4): o painel
  novo é `50 + 115 (strip) + 5×115 = 740`. Não há "altura de fileira"
  configurável em outro lugar: é o literal `115.0` espalhado por
  `layout.rs` (pattern/tb303/mixer/ROW_AREA/tsv) e `parts.rs` (bg heights
  115, `focus_*` 4x115). A implementação deve trocar o `50` base das
  fileiras por `165` (= 50+115) em todos esses pontos — ver a lista no §8.2.

---

## 2. Onde as cores vivem

### 2.1 `crates/orb-ui-art/src/svg.rs` — paleta e defs compartilhados

- `pal` (`svg.rs:14-21`): SÓ cores do ícone/contact sheet —
  `SLATE_DARK #2c3542`, `RED #e2413b`, `ORANGE #f08a24`, `YELLOW #f2c531`,
  `WHITE #fbfbf8`. **Não é a paleta do painel.** Não confundir: recolorir o
  painel não é trocar `pal`.
- `defs()` (`svg.rs:236-...)`: TODOS os gradientes/filtros compartilhados,
  com os ids do mockup task-179. Os que a skin vai tocar:
  - Headers: `gHdrPat` (vermelho `#c23148/#a82439/#8a1a2c`),
    `gHdrMix` (oliva `#b8b055/#a39b41/#878033`), `gHdrFx` (azul
    `#3d62b8/#2c4b9c/#213a80`), `gSheen`.
  - 303: `g303top` (prata `#f6f6f6/#e3e4e5/#cfd0d2`), `g303bezel`,
    `g303Wall`, `g303Edge`, `gKeyW` (tecla branca), `gKeyB` (tecla preta).
  - 808: `g808` (oliva escuro `#4a473d/#3a372f`), `g808kR/O/Y/W` (teclas
    coloridas), `g808RedF`, `g808WhiteF`, `g808Collar`.
  - 909: `g909` (pálido `#efeee9/#dddbd3`), `g909hdr` (cinza
    `#5b5c5c/#3c3d3d`), `g909Wall`, `g909Top`.
  - Cinza: `gSilver`, `gPill`, `gPillFlatLit`, `gCap`, `gCapLit`, `gTrans`,
    `gFader`, `gSlot`, `gGrayCollar`, `gGrayTop`, `gSlideD`, `gLever`.
  - LEDs/halos: `ledR/ledRoff`, `ledG/ledGoff`, `ledY/ledYoff`,
    `haloR/haloG/haloY/haloO`.
  - Madeira: `gWood` (`#5a3b2e/#8a5d47/#7a503c/#4e3227`), `woodD`, `woodL`.
  - Grão: `grD`, `grL`, `blotD`, `blotL`, `marble`, `pgrD`, `pgrL`
    (tiles 64x64, `GRAIN_TILE`).
- `defs_for(body)` (`svg.rs:612-...)`: cada parte carrega só os defs que
  usa (`url(#id)`). Mudar um gradiente muda TODAS as partes que o usam —
  ver §2.3 sobre o que é compartilhado.

### 2.2 `crates/orb-ui-art/src/parts.rs` — as funções `bg_*`

- `GRAY` (`parts.rs:90`): `#5f7079` — o cinza das placas (transport,
  pattern, mixer, master, efeitos via `gray_plate`, `parts.rs:911-917`).
  `SEAM` (`parts.rs:92`): `#14181b` — o fundo do painel
  (`layout.rs:1059-1062`, `compose` pinta o rect base) e a borda de 1 px
  das placas (`plate()`, `parts.rs:199-203`).
- `plate_edges` (`parts.rs:205-...`), `grain()` (`parts.rs:237-...`),
  `header()` (`parts.rs:856-...`), `display_frame` / `arrows_frame`
  (`parts.rs:285-294`), `led_round` (`parts.rs:265-...`),
  `knob_ticks` / `knob_shadow` / `knob_body` (`parts.rs:296-...`),
  `gray_knob_cap` (`parts.rs:510-...`), `fader()` (`parts.rs:530-...`),
  `pill()` (`parts.rs:580-...`), `keycap()` (`parts.rs:651-...`),
  `slide_v` (`parts.rs:690-...`), `lever` (`parts.rs:740-...`),
  `onoff` (`parts.rs:776-...`), `meter4` (`parts.rs:818-...`),
  `knob_scale` (`parts.rs:904-...`) — primitivas compartilhadas; mudar uma
  muda todos os usos.
- Backgrounds por seção (tamanho atual → novo, §4/§5):
  - `wood()` (`parts.rs:919-...`): `wood_left/right` 16x625 (→ 16x740);
    `clipPath` de altura 510 stale (§6.6).
  - `transport_bg()` (`parts.rs:960-...`): `bg_transport` 592x50 (+
    `bg_transport_plugin` idem); rótulos `LIGHT #c9d3d8`.
  - `pattern_bg()` (`parts.rs:1508-...`): `bg_pattern_1..4` 70x115, header
    `gHdrPat` "PATTERN"; focus bars `focus_on/off` 4x115 (vermelho `#ff3b30`
    / `#4a1512`); `pat_btn_*` / `bank_btn_*` via `keycap()`; `power_pat`
    (frame `#3a0d14`); `toggle_shuffle_*`.
  - `tb303_bg()` (`parts.rs:1665-...`): `bg_tb303` 366x115 — topo prata
    `g303top` 45 px + bezel + placa de teclas; tinta `INK_303 #1b1c1e`;
    `KNOB_X_303 = [72,105,138,171,204,237]` (`parts.rs:1655`).
  - `tr808_bg()` (`parts.rs:1975-...`): `bg_tr808` 366x115 — `g808` +
    `GRAIN_808`; rótulos `LAB_808 #d8d3b6`; chips `CREAM #efe9c6`
    (`chip808`, `parts.rs:1880-...`).
  - `tr909_bg()` (`parts.rs:2259-...`): `bg_tr909` 366x115 — `g909` +
    `GRAIN_909` (marble); tinta `INK_909 #3a3a37`; chips `g909hdr` com
    rótulo laranja `#f0732a`.
  - `ondamoler_bg()` (`parts.rs:2530-...`): `bg_ondamoler` 358x115 —
    `g909` + `GRAIN_909` (hoje: a mesma linguagem da 909); header
    `g909hdr` "3-M4T1C"; wave screen escura com linha central laranja
    `#f0732a` (→ verde no tema novo, §6.4).
  - `mixer_bg()` (`parts.rs:2669-...`): `bg_mixer_1..5` 70x115 —
    `gray_plate` + header `gHdrMix` "MIX"; `mixsw_on/off` (24x11, pill +
    LED amarelo); `meter_14x14_*`; `power_mix` (frame `#4f4a1a`).
  - `master_bg()` (`parts.rs:2719-...`): `bg_master` 82x98 — `gray_plate` +
    header `gHdrMix` "MASTER"; `meter_15x56_*` (10 segmentos).
  - `fx_bg()` (`parts.rs:2774-...`): `bg_pcf` 82x111, `bg_delay` 82x93,
    `bg_dist` 82x65, `bg_comp` 82x93, `bg_s3m_pcf` / `bg_s3m_delay`
    82x55 — todos `gray_plate` + `fx_header()` (`gHdrFx`); `switch_fx_*`
    9x18 (`slide_v`); `gr_led_*` 7x7 (`GR_COLORS`, `parts.rs:2874`:
    3 verdes, 3 âmbar, 3 vermelhos); `power_fx` (frame `#14244f`).
  - `digits()` (`parts.rs:2939-...`): `seg_0..9, seg_blank` 9x16 —
    apagado `#4a0f0c`, aceso `#ff5545` com glow `#ff3020` (**vermelho
    hoje; o tema quer ÂMBAR, §6.5**).
  - `foregrounds()` (`parts.rs:2032-...`): `fg_tr808` (upper labels) e
    `fg_pcf` (captions FREQ/Q/AMT/DEC) — `FG_TR808 (78,44,107,10)`,
    `FG_PCF (4,103,76,7)` (`parts.rs:2029-2030`).
  - `knobs()` (`parts.rs:364-...`) + `knob_body()` (`parts.rs:439-...`):
    um `*_body` + `*_pointer` por design; `knob_909s()` (`parts.rs:400-...`)
    é sprite (65 frames PNG da skin 909 da comunidade,
    `assets/ui/skins/909/knobS.png`).

### 2.3 Compartilhado x por-painel (onde recolorir não vaza)

| Parte | Escopo | Recolorir afeta |
|---|---|---|
| `knob_303` / `knob_808_red` / `knob_808_white` / `knob_909` / `knob_gray` / `knob_909s` | por máquina / por grupo | só o dono. 303 preto: só `knob_303_body/pointer`. 808: `knob_808_*`. 909: `knob_909`. Cinza (shuffle, mixer, efeitos): `knob_gray` — **compartilhado entre mixer e efeitos**; se o efeito quiser knob laranja e o mixer cinza, precisa novo design. |
| `bg_tb303` / `bg_tr808` / `bg_tr909` / `bg_ondamoler` | por máquina (303 reutilizado nas 2) | só o dono. Recolorir a 303 não toca a 808. |
| `bg_pattern_1..4` | um por fileira, mesmo desenho | todas as fileiras juntas (é o mesmo `fn`, loop r). |
| `bg_mixer_1..5` | um por canal, mesmo desenho | todos os canais juntos. |
| `bg_master`, `bg_pcf`, `bg_delay`, `bg_dist`, `bg_comp` | por seção | só a seção. |
| `fader_track` / `fader_handle` | **compartilhado**: mixer, master, PCF | TODOS os faders juntos. Fader âmbar na 909 exigiria parte nova (o mockup da 909 mostra faders verticais com LEDs âmbar — hoje não há fader na 909; se um dia houver, parte nova). |
| `seg_*` (dígitos) | **compartilhado**: transport, pattern steps, PCF, delay, sampler bar | TODOS os displays juntos. ÂMBAR global = mudar `digits()` (+ `display_frame`, face `#1c0505`). É o comportamento desejado (mockups: todos os displays âmbar). |
| `ledR/ledG/ledY` + halos | compartilhado via `led_round` | todas as cores de LED já existem; o tema usa as existentes (âmbar/verde). |
| `keycap` (`pat_btn_*`, `bank_btn_*`, `toggle_shuffle_*`) | **compartilhado**: pattern sections | todas as fileiras. Os "botões verdes" da 303 no mockup NÃO são estas teclas: são os flag buttons (`btn_flag_*`, pill prateada) e as teclas do teclado — ver decisão em §6.1. |
| `step808_*` / `step909_*` | por máquina | só o dono. 808 vermelho→laranja→amarelo→verde e 909 âmbar são recolores locais. |
| `switch_fx_*` | PCF mode + delay triplet (+ s3m, Task 2) | os três juntos. |
| `gHdrPat` / `gHdrMix` / `gHdrFx` | por família de header | `gHdrMix` é usado pelo mixer E pelo master (`mixer_bg` e `master_bg`) — para o master ter cor própria, criar `gHdrMaster`. `gHdrPat` é só pattern. `gHdrFx` é só efeitos. |
| `gWood`, `woodD/L` | madeira | as duas bochechas (mesma parte, `ox` 0/608). |
| `desk_tile` / `backdrop.rs` | fundo da janela | o desk ao redor do painel (não é o painel). |

### 2.4 Por que o Classic não é tocado

> **Desatualizado pela troca de nomes das skins (item 1 da fila da skin):** o Classic
> deixou de ser a skin de bitmaps do ReBirth original e virou o painel congelado do
> commit `15b3197` (624x625, SEM a fileira do sampler), em SVG (`skin::svg::classic`,
> tabela `assets/ui/classic.tsv`, arte em `assets/ui-classic/`); `skin/classic.rs` e
> `skin/bitmaps.rs` foram apagados. A geometria clássica agora é a moderna deslocada
> (faixa do topo incluída): pcf.mode em (315,71), fileiras em 165+115r, faders do PCF
> 54 de altura. Os testes de `tests/classic.rs` foram reescritos para essa geometria
> (o grid é de botões discretos 14.6x14.6, não a vista 68x40 do original; a caixa AC
> da 909 não é hit de seleção). O que segue abaixo é o plano original, mantido como
> registro.

- O Classic é outra skin inteira: `crates/orb-ui/src/skin/classic.rs`
  (`ClassicSkin`, tabela `assets/ui/classic.tsv`, 624x510, bitmaps do kit
  em `skin/bitmaps.rs`, `H = 510`). O controller é o mesmo, mas a tabela e
  a arte são outras. Nada em `orb-ui-art` (SVG moderno) alimenta o Classic.
- Consequência prática: **nenhum teste de `tests/classic.rs` muda de
  expectativa de posição** (a geometria clássica continua a original:
  pcf.mode em (575,169) etc.). O único teste clássico sensível a este
  trabalho é `the_classic_skin_has_the_modern_controls`
  (`classic.rs:676`): ele compara SÓ `(id, kind)` — a faixa do topo não
  muda ids nem kinds, então continua verde. Se um dia um controle mudar de
  id, esse teste é o primeiro a avisar.
- O Classic NÃO tem a fileira do sampler nem as placas s3m (filtradas em
  `classic.rs:686-693`); também não terá a faixa do topo — o Classic é o
  ReBirth original, por definição sem as adições do fork.

---

## 3. Inventário da geometria atual (verificado no TSV commitado)

Painel 624x625. Madeira 0..16 e 608..624, altura 625. Transport 592x50 em
(16,0); logo (474,1) 134x48.

### 3.1 Fileiras (todas 115 de altura, máquinas 366 de largura em x=90)

| Fileira r | y | pattern (x16, 70) | máquina (x90, 366) | mixer (x456, 70) |
|---|---|---|---|---|
| 0 | 50 | pattern1 | tb303_1 | mixer1 |
| 1 | 165 | pattern2 | tb303_2 | mixer2 |
| 2 | 280 | pattern3 | tr808 | mixer3 |
| 3 | 395 | pattern4 | tr909 | mixer4 |
| 4 (sampler) | 510 | — (s3m_delay em x16) | ondamoler (x98, 358) | mixer5 |

- Focus bars: (86, 50+115r, 4, 115); sampler (98, 510, 4, 115).
- Row areas (`row`): (16, 50+115r, 510, 115); sampler (16, 510, 510, 115).
- `ondamoler.wave`: (104, 530, 148, 54) — a tela de onda que o app pinta.
- Pattern section (local): on (5,4) 13x13.6; 8 pattern keys 14.6² em
  `KEY_X=[11.6,27.2,42.8,58.4]`, `KEY_Y=[30.9,46.5]`; bank keys em
  `BANK_Y=72.9`; shuffle (4.5,94.7) 15²; steps display (36,95) 19x16;
  arrows (56,94) 11x9.
- tb303 (local, bg 366x115): wave switch (24.65,18.5) 16x12; 6 knobs 30²
  em `KNOB_X_303=[72,105,138,171,204,237]`, y=12; edit_step display
  (330,25) 19x16; back (328,62); step (324.6,90); teclas brancas
  (52+21i, 89) 9x16; pretas (bx-4.2, 62.6) 8.4x15.4;
  `BLACK_303=[(67,1),(88,3),(130,6),(151,8),(172,10)]`; flags
  (224+25i, 89) + note_pause (294,58); pitch (19.5,73.6); clear (18,96).
- tr808 (local): 22 knobs 13² (`KNOBS_808`, `layout.rs:340-363`) em 3
  fileiras (y 9/31/54); 5 slot switches 11x17 em (81..169, 55); mod view
  (277.2,4.2) 84.4x106; legend chips (11.6+22i, 72.6) 17.8x9.2; step keys
  12.6x19 em (16+16i, 90.2); strip (14,90,256,20).
- tr909 (local): 28 knobs 12² (`KNOBS_909`, `parts.rs:2228-2257`) em
  y 28/54/76; flam button (7.6,92.6) 14.8²; chips no topo (y 4.6);
  step keys 16.4x16.8 em (29+21i, 85.4); strip (26,85,336,18).
- ondamoler (local, bg 358x115): lane pads 16.4x16.8 em (64+18i, 0.6);
  load (207.5,4) 17x10; bar display (296,3) 19x16 + arrows (316,2);
  wave screen (6,20,148,54) pintada em (104,530) absoluto; mode radios
  (162, 27/39.5/52/64.5); chop radios (252, idem); 8 knobs 12² em
  (6+22i, 82); reverse (190,80.6), warp (222,80.6) 14.8²; 16 step keys
  16.4x16.8 em (6+18.6i, 95.5).

### 3.2 Mixer (cada canal 70x115, local)

mute (3,4) 17x14; meter (51,4) 14x14; pan knob gray (10,25) 18x19;
fader level (10,59) 15x54; delay knob gray (42,79) 18x19; dist (42,19),
pcf (42,37), comp (42,55) — `mixsw` 24x11. 8 controles por canal × 5.
Níveis demo dos meters: `[2,2,3,1,2]` (mixer1..5).

### 3.3 Master + efeitos (coluna x=526, 82 de largura)

| Seção | bg (absoluto) | Controles (local → absoluto) |
|---|---|---|
| master | (526,50) 82x98 | meter_l (16,24)→(542,74) 15x56; meter_r (51,24)→(577,74); fader (33,25)→(559,75) 15x54; comp radio (42,81)→(568,131) 24x11. 4 controles. |
| pcf | (526,148) 82x111 | on (3,2.5)→(529,150.5) 16x16; meter (63,3)→(589,151) 14x14; pattern display (10,23)→(536,171) 18x16; arrows (29,22)→(555,170/179) 11x9; mode vswitch (49,21)→(575,169) 9x18; faders freq/q/amt/dec (4+19i, 50)→(530/549/568/587, 198) 15x54. fg_pcf captions (4,103)→(530,251) 76x7. 10 controles. |
| delay | (526,259) 82x93 | on (3,3)→(529,262) 16x16; meter (63,3.5)→(589,262.5); steps display (9,23)→(535,282) 19x16; arrows (29,22)→(555,281/290); triplet (49,22)→(575,281) 9x18; pan knob (12,58)→(538,317) 18x19; feedback (53,58)→(579,317). 8 controles. |
| dist | (526,352) 82x65 | on (3,3)→(529,355); meter (63,3.5)→(589,355.5); amount (12,28)→(538,380) 18x19; shape (53,28)→(579,380). 4 controles. |
| comp | (526,417) 82x93 | on (3,3)→(529,420); meter (63,3.5)→(589,420.5); gr1..9 (8+7i, 26.5)→(534..590, 443.5) 7x7; ratio (12,57)→(538,474); threshold (53,57)→(579,474). 13 controles. |
| s3m_pcf | (526,510) 82x55 | on (3,2.5)→(529,512.5); meter (63,3)→(589,513); pattern (10,13)→(536,523); arrows (29,12)→(555,522/531); knobs freq/q/amt/dec `knob_909s` 19² em (2.5+19.5i, 36)→(528.5/548/567.5/587, 546). 9 controles. |
| s3m_delay | (16,510) 82x55 | on (3,2.5)→(19,512.5); meter (63,3)→(79,513); steps (10,13)→(26,523); arrows (29,12)→(45,522/531); knobs pan/feedback/level/damp 19² em (2.5+19.5i, 36)→(18.5/38/57.5/77, 546). 9 controles. |

Contagens por seção (controles): tb303 50+50, tr909 46, tr808 45,
ondamoler 47, transport 20, pattern 17×4, comp 13, pcf 10, s3m 9+9,
mixer 8×5, delay 8, master 4, dist 4. Total 423.

---

## 4. Geometria proposta da faixa do topo (SEIS seções)

### 4.1 A prova de largura — por que o "só mover" NÃO cabe

Largura interna do painel: 624 − 2×16 (madeira) = **592 px** (x 16..608).

Mover tudo no tamanho atual: master 82 + mixer 5×70=350 + pcf 82 + delay
82 + dist 82 + comp 82 = **760 > 592**. Não cabe por 168 px.
Só com 4 canais de mixer (mixer5 fica na fileira do sampler, §4.2):
82 + 280 + 82×4 = **690 > 592**. Não cabe por 98 px.

Conclusão (medida, não opinião): **a faixa exige reflow interno do MASTER
e do MIXER**; PCF/Delay/Dist/Comp podem manter os 82 px atuais. Nenhum
controle encolhe — o que muda é o ARRANJO dentro de master/mixer (e os
`bg_*` correspondentes). Se o Elton quiser os 5 canais de mixer na faixa,
ver a alternativa em §4.4 (falta 22 px, exige apertar os efeitos ou
alargar o painel).

### 4.2 Proposta primária (4 canais de mixer na faixa; mixer5 fica)

- Faixa: **y 50..165 (altura 115)**, x 16..608. Altura 115 = uma banda de
  fileira: todos os conteúdos verticais cabem sem reflow vertical (o mais
  alto hoje é o PCF, 111).
- Ordem, esquerda → direita: MASTER, MIXER (mixer1..4), PCF, DELAY, DIST,
  COMPRESSOR.
- Larguras: master **66** (reflow §4.3) + mixer 4×**44** = 176 (reflow
  §4.3) + pcf 82 + delay 82 + dist 82 + comp 82 = **570**. Sobra 22 px:
  5 gaps de 4 px entre seções (20) + 2 px de margem direita. Total:
  16 + 570 + 20 + 2 = 608. ✓ Painel continua 624 de largura.
- Posições-x das seções (origens):
  master (16,50); mixer1 (86,50); mixer2 (130,50); mixer3 (174,50);
  mixer4 (218,50); pcf (266,50); delay (352,50); dist (438,50);
  comp (524,50). Fim do comp: 524+82=606; madeira em 608.
- Por que mixer5 fica: o mockup `tema-efeitos-topo.webp` mostra CH1–CH4;
  a fileira do sampler tem lugar (sua placa tem só 358 px; mixer5 ocupa
  456..526, entre `bg_ondamoler` e `s3m_pcf`); e 5 canais não cabem sem
  apertar os efeitos (§4.4). Assimetria assumida e registrada: canais 1–4
  na faixa, canal 5 na fileira do sampler. **Decisão para o Elton
  confirmar** (alternativa §4.4).
- Alturas dos `bg_*` na faixa: TODOS passam a **115** de altura
  (`bg_master` 98→115, `bg_pcf` 111→115, `bg_delay` 93→115,
  `bg_dist` 65→115, `bg_comp` 93→115, `bg_mixer_*` 115 — já é 115).
  Os conteúdos mantêm seus Y locais atuais (top-aligned); o espaço extra
  embaixo é placa (não seam escuro). Única exceção: DIST, cujos knobs
  sobem de y28 para **y48** (centraliza no 115; títulos junto) — senão
  ficam 56 px de placa vazia embaixo. Detalhe de implementação, não de
  contagem.
- `bg_*` novos/alterados: `bg_master` (novo desenho 66x115),
  `bg_mixer_1..4` (novo desenho 44x115, §4.3), `bg_pcf`/`bg_delay`/
  `bg_dist`/`bg_comp` (mesma largura 82, altura 115, redesenhar rótulos e
  frames para a nova altura; os `gray_plate()` internos levam a origem
  nova). Os nomes das partes NÃO mudam (o `gen` reescreve os SVGs).

### 4.3 Reflows internos (tamanho de controle INTACTO)

**MASTER, 66x115** (hoje 82x98). Conteúdo: 2× `meter_15x56` (15x56),
1 fader (15x54), 1 radio `mixsw` (24x11). Layout local proposto:
- header "MASTER" (bg, `gHdrMix` ou novo `gHdrMaster`, §6.3).
- meter_l (5,24); fader (26,25); meter_r (46,24). [5+15=20; 26+15=41;
  46+15=61; margens 5.]
- comp radio (21,92) 24x11; rótulo "COMP" no bg.
- As escalas laterais "Clip/-6/-12/-24/-36" (`master_bg`, hoje em x14.4
  end / x67.6 start) NÃO cabem em 66 px — **somem do bg** (são rótulos
  impressos, não controles; registrar na revisão visual). Alternativa:
  escala mínima "0/-12/-24" vertical à esquerda do meter_l, a critério
  do implementador — não é controle, não muda contagem.
- Verificação: fader y25..79 ✓; meters y24..80 ✓; radio y92..103 ✓
  (tudo < 115). Nenhum overlap de hit area.

**MIXER — um canal, 44x115** (hoje 70x115). Conteúdo por canal: mute
17x14, meter 14x14, pan knob 18x19, delay knob 18x19, fader 15x54,
dist/pcf/comp `mixsw` 24x11 ×3. Layout local proposto (idêntico nos 4
canais, só o `bg` muda o rótulo CH1..CH4):
- mute (2,4); meter (28,4). [2+17=19; 28+14=42; margem 2.]
- pan knob (2,24); delay knob (24,24). [2+18=20; 24+18=42.]
- fader level (2,50) — y50..104.
- dist (19,50); pcf (19,68); comp (19,86) — 24x11 cada. [19+24=43.]
- Rótulos PAN/DELAY/DIST/PCF/COMP/CHn no bg (a critério do implementador:
  acima de cada switch; o fader ocupa x2..17, os switches x19..43).
- Verificação: pan/delay y24..43; fader y50..104 ✓; switches y50..97 ✓.
  Overlap SÓ de bleed: o handle do fader (bleed 4.5) alcança x−2.5..21.5
  e cruza a borda dos switches em x19 — sombra, não hit area (já ocorre
  hoje com pitch 19 < 24 de bleed). Knob bleed 3: pan y21..46, sem cruzar
  mute/meter (terminam y18). ✓
- O `bg` de cada canal é um novo desenho 44x115 (mesmo nome
  `bg_mixer_1..4`, novo conteúdo: header pequeno "CH1".."CH4" em vez do
  "MIX" 64 px de hoje; o título "MIXER" da seção vive no header do
  primeiro canal ou como rótulo no gap — detalhe de bg, a critério do
  implementador). **Os ids dos controles NÃO mudam** (`mixer1.mute` etc.
  continuam `mixer1.*` — as seções continuam `mixer1..4`, só as origens
  e os `bg` mudam). Isso é obrigatório: ids alimentam modelo, MIDI,
  save e os testes `wired`/`switch_values`.

**PCF / DELAY / DIST / COMP — sem reflow interno** (82 px, locais
idênticos aos atuais, §3.3). Só muda a origem da seção e a altura do bg
(→115). O `fg_pcf` continua em local (4,103) — agora dentro de um bg de
115 (y103..110 ✓).

### 4.4 Alternativa: 5 canais de mixer na faixa (NÃO recomendada)

- 66 + 5×44 + 82×4 = **614 > 592** por **22 px**.
- Para caber, apertar os efeitos sem encolher controles: PCF 82→76
  (pitch dos faders 19→17.5; faders em x4,21.5,39,56.5, fim 71.5 — o
  bleed já se sobrepõe hoje, ok) e delay/dist/comp 82→78 (knobs
  x12/53→x10/50, fim 68). Total: 66+220+76+78×3 = 590 ≤ 592.
  Custo: 4 seções com geometria "apertada" diferente da vertical
  original, e a fileira do sampler fica com um buraco de 70 px em
  x456..526 (onde era mixer5) — ou `bg_ondamoler` alarga (arte apenas,
  sem mover controles; deixa placa vazia).
- OU alargar o painel para 646+ (muda o aspecto "que toda skin mantém",
  `layout.rs:8`, `View::fit`, `MIN_WINDOW_W`, tamanho do editor do
  plugin, e todos os testes com 624 literal). **Não recomendado.**
- Decisão: Elton confirma 4 canais (primária) ou 5 (alternativa).
  Sem essa confirmação, implementar a primária.

### 4.5 Novas posições das fileiras e novo `PANEL_H`

- Transport fica em y0..50. Faixa y50..165. Fileiras descem **+115**:
  - r0 (pattern1/tb303_1): y **165** (era 50).
  - r1 (pattern2/tb303_2): y **280** (era 165).
  - r2 (pattern3/tr808): y **395** (era 280).
  - r3 (pattern4/tr909): y **510** (era 395).
  - r4 (sampler): y **625** (era 510).
- `PANEL_H`: **740** (= 50 + 115 + 5×115). `PANEL_W` continua 624.
- `ROW_AREA` vira `(16, 165, 510, 115)`; focus bars `(86, 165+115r)` e
  sampler `(98, 625)`; `tr808` origem `(90,395)`; `tr909` `(90,510)`;
  `ondamoler` `(98,625)`; `mixer5` `(456,625)`; `s3m_pcf` `(526,625)`;
  `s3m_delay` `(16,625)` (antes da Task 2; ver §5).
- `TR808_ORIGIN`/`TR909_ORIGIN` (`orb-ui/src/layout.rs:33-34`) viram
  `(90,395)` / `(90,510)`.
- Madeira: 16x740 (e o clipPath do grão, 510 → 740, §6.6).

---

## 5. Fileira do sampler depois do deslocamento + Task 2

### 5.1 A fileira deslocada (antes da Task 2)

Origem da seção `(98,625)`, bg 358x115, `ondamoler.wave` em
`(104,645,148,54)`, focus bar `(98,625,4,115)`, row area `(16,625,510,115)`.
Todos os controles internos mantêm os locais atuais (§3.1): lane pads
y625.6.., load (305.5,629), bar (394,628), mode/chop (260/350, 652+),
knobs y707, step keys y720.5. `mixer5` em (456,625) com os mesmos locais.
Verificação de encaixe: bg_ondamoler 98+358=456 = início de mixer5 ✓;
mixer5 456+70=526 = início de s3m_pcf ✓; s3m_pcf 526+82=608 = madeira ✓;
s3m_delay 16..98 (82 larg.) encosta em bg_ondamoler (98) ✓. A fileira
continua cabendo exatamente como hoje, só 115 px abaixo.

### 5.2 Task 2 — geometria final (deslocada +115)

A Task 2 já está decidida e dobra para dentro deste trabalho. Geometria
absoluta final (seção + local):

**s3m_pcf — cópia fiel do PCF original, 82x111 em (526,625)** (o bg
`bg_s3m_pcf` vira 82x111; hoje é 82x55):
- on (529,627.5) 16x16; meter (589,628) 14x14.
- pattern display (536,648) 18x16; arrows (555,647) e (555,656) 11x9.
- mode vswitch NOVO (575,646) 9x18 (local (49,21), igual ao PCF master).
- faders freq/q/amt/dec (530/549/568/587, 675) 15x54 (local (4+19i, 50)).
  Fim dos faders y729; placa termina y736 (625+111); sobram 4 px de seam
  até o fim da fileira (740) — igual ao PCF master na faixa (111 em 115).
- Captions FREQ/Q/AMT/DEC: precisam de um SEGUNDO `fg_pcf` — o
  `layout.foregrounds` hoje só tem um (master, `layout.rs:749-752`).
  O implementador adiciona o segundo push (mesma parte, origem s3m);
  o `tsv()` emite as duas linhas `fg` (o teste
  `backgrounds_match_the_art_generator` compara `fg` com
  `l.foregrounds` — passa se o gerador e o TSV concordarem).
- Controles: 10 (on, meter, pattern, up, down, mode, 4 faders).

**s3m_delay — 70x115 em (16,625)** (o bg `bg_s3m_delay` vira 70x115;
hoje é 82x55; alinha com as pattern sections, termina em 86):
- on (19,627.5) 16x16; meter (79,628) 14x14.
- steps display (25,648) 19x16; arrows (45,647) e (45,656) 11x9.
- triplet vswitch NOVO (65,647) 9x18 (local (49,22), igual ao delay master).
- knobs pan (22,693) e feedback (54,693), 18x19 (`knob_gray`, não
  `knob_909s` — a Task 2 não fixa o design; o delay master usa
  `knob_gray`, então usar o mesmo mantém a família; registrar a escolha).
  [22+18=40; 54+18=72 ≤ 86 ✓; bleed 3 → 75 ✓; y693+19=712 ≤ 740 ✓.]
- O display (9,23), arrows (29,22), triplet (49,22) locais são os da
  proposta do briefing; o "triplet sign/note" do bg desloca ~5 px à
  esquerda junto (bg novo 70 px).
- Controles: 8 (on, meter, steps, up, down, triplet, pan, feedback).
- Gap: a placa termina em x86 e `bg_ondamoler` começa em x98 — 12 px de
  seam entre elas (hoje são adjacentes, 82+98). Aceito pelo briefing.
- Controles removidos: level e damp (knobs). **Não somem do engine.**

### 5.3 Task 2 — o que o código exige (além da geometria)

- **Engine** (`crates/orb-engine/src/studio/bus.rs:56-73`):
  `OwnDelaySettings` ganha `triplet: bool` (serde `#[serde(default)]`
  já está no struct — campo novo carrega `false` em projetos antigos).
  Comprimento do passo: `frames_per_step * 4/3` quando triplet (o delay
  do engine já conhece triplets: `crates/orb-engine/src/delay.rs:19,49`,
  modo 0 = triplet, `4*T/100`). Aplicar o fator em
  `OwnDelay::process` (`s3m_fx.rs:109-...`, onde `len =
  frames_per_step * steps`). Nenhum outro DSP muda.
- **`OwnDelay` level/damp continuam usados** (o briefing diz "keep at
  defaults level 0.8, damp 0.3"). ATENÇÃO — divergência medida:
  - o default do ENGINE (`#[derive(Default)]`, tudo zero) é level 0.0,
    damp 0.0; `sanitize()` (`bus.rs:99-113`) só usa 0.8/0.3 quando o
    valor é NÃO-finito (0.0 finito fica 0.0);
  - o default REAL hoje vive no modelo: `model.rs:481-482` dá
    `s3m_delay.level = 700` (**0.7, não 0.8**) e `damp = 300` (0.3 ✓).
  - Ou seja: "level 0.8" do briefing **conflita com o 0.7 atual**.
    O implementador deve fixar UM valor no `app.rs` (ao remover as
    leituras dos knobs, escrever os literais) e registrar a escolha:
    0.8 (briefing, muda o som atual de quem usava o knob em 0.7) ou
    0.7 (preserva o som atual). Não decidir aqui; é um `Decide` para o
    Elton se ele quiser o 0.8. Recomendação: 0.7 (não mudar som audível
    numa task de UI), salvo ordem contrária.
- **`app.rs` `sampler_settings` (`app.rs:776-791`)**: trocar
  `p.knob("s3m_pcf.freq/q/amt/dec")` por leituras de FADER
  (`p.fader(...)` / `stored_fader`, `model.rs:686-696`), ler
  `p.switch_position("s3m_pcf.mode")` → `own_pcf.mode`, ler
  `p.switch_position("s3m_delay.triplet")` → `own_delay.triplet`,
  e escrever `level`/`damp` como literais (decisão acima). O comentário
  em `app.rs:774` ("the original effects plates drive the row") está
  stale — atualizar. `own_pcf.pattern` continua `p.s3m_pcf_pattern`.
- **`model.rs` `Panel::new` (`model.rs:469-510`)**: o ramo `fader`
  (`:488-495`) dá 750 para mixer/master e 500 para o resto — NÃO há
  braço `s3m_pcf`. Adicionar o braço explícito com os defaults da
  Task 2: freq 0, q 550, amt 1000, dec 300 (0..1000, como os knobs
  atuais `:476-479`). Sem ele, os 4 faders nascem em 500 (errado:
  freq 500 ≠ 0, amt 500 ≠ 1000).
- **`model.rs` `set_fader` (`model.rs:715-...`)**: hoje só tem o braço
  `mixer5.level` (emite Studio Edit); o braço genérico emite
  `set_event` (protocolo da música — errado para FX do sampler).
  Adicionar o braço `s3m_pcf.*` (emitir `StudioUiEvent::Edit`, como o
  braço `set_knob` de s3m em `:666-672`). E remover os braços de knob
  `s3m_pcf.*` / `s3m_delay.level|damp` de `Panel::new` e de `set_knob`
  (os knobs deixam de existir; `knobs` sem entrada → `knob()` retorna
  0 — o `app.rs` não pode mais lê-los).
- **`model.rs` `set_switch` / switches**: os dois vswitches novos
  (`s3m_pcf.mode`, `s3m_delay.triplet`) entram no mapa `switches`
  automaticamente pelo loop de `Panel::new` (`:503-506`, kind
  `vswitch` → 0, exceto tr808 → 1). Mas `behavior::switch_position`
  (`behavior.rs:113-119`) tem o caso especial SÓ para `"pcf.mode"`
  (`v == 1`); para `s3m_pcf.mode` o genérico (`v != 0`) dá o mesmo
  resultado para 0/1 — porém o teste `every_switch_value_draws...`
  (`model.rs:2063-...`) exige `part_name` existente para TODO byte
  0..=255: para `s3m_pcf.mode` o `want` genérico é `u8::from(v != 0)`,
  e a parte é `switch_fx_0/1` — OK. Para `s3m_delay.triplet`, idem.
  Nenhuma mudança em `behavior.rs` é necessária; se o Elton quiser a
  semântica exata do PCF master (só 1 = BP), estender o `if` para
  `s3m_pcf.mode` — registrar como detalhe.
- **Contagens (Task 2)**: controles 423 → **423** (s3m_pcf 9→10,
  s3m_delay 9→8; knobs −2 (level/damp) e −4 (pcf knobs→faders) em
  contagem de kind, faders +4, vswitches +2; total líquido 0).
  Switches 10 → **12**. O teste `layout_has_every_control` NÃO muda
  o 423; o teste de switches (`model.rs:2070`) muda 10 → 12.

---

## 6. Plano de aplicação de cores por painel

Alvos (de `memory/state.md`, seção Skin — medidos nos mockups; os
mockups são referência de cor, não de geometria):

### 6.1 TB-303 — prata, botões verdes, display âmbar, knobs pretos, títulos laranja

- `bg_tb303` (`parts.rs:1665`): manter a estrutura (topo prata 45 px +
  placa de teclas); trocar o gradiente `g303top` se o prata precisar ser
  mais escovado; títulos (TUNE/CUTOFF/RESO/ENV.MOD/DECAY/ACCENT,
  WAVEFORM, EDIT/STEP) de `INK_303 #1b1c1e` para **laranja**
  (o mockup usa títulos laranja sobre prata — verificar contraste: laranja
  `#f0732a`-like sobre `#e3e4e5` tem contraste baixo; o mockup usa laranja
  escuro; o implementador escolhe o tom que passe no olho do Elton e
  registra o hex).
- Knobs: `knob_303_body` — hoje alumínio usinado (`g303Wall`, topo
  `#d9dbde` com setores). Virar **preto** (corpo preto + ponteiro laranja
  ou branco; o mockup mostra knobs pretos com marcador laranja). Só
  `knob_303_*` muda — a 808/909 não são tocadas. O ponteiro
  (`knob_303_pointer`, `parts.rs:364-...`) hoje é `#151617` (quase
  invisível sobre preto) — trocar para laranja.
  **Feito no item 3 da fila da skin:** os ticks ao redor dos knobs
  também são laranja (`#ff7a1c`, o mesmo do ponteiro — o mockup mostra
  os 11 ticks laranja; antes eram `#26282a`, quase pretos). O escovado
  do prata foi tentado e revertido: o filtro `brush` do desk só produz
  riscos BRANCOS (a matriz zera o RGB), invisíveis sobre a prata
  quase branca — para escovar a prata seria preciso um filtro novo de
  riscos escuros. A placa fica prata lisa.
  **Só a skin moderna:** a clássica fica congelada no 15b3197 (knobs
  de alumínio, títulos pretos) — a exceção do congelamento é só o
  wordmark (item 2).
- "Botões verdes": **decisão a registrar antes de pintar.** Os botões
  verdes do mockup são os 16 botões quadrados da fileira de passos da
  303. No layout real, esses 16 são: os flag buttons (`btn_flag_*`,
  pill prateada, 9x16) + note_pause/back/step (pills) — NÃO são as
  `keycap` das pattern sections (essas são de TODAS as fileiras e são
  brancas com lit vermelho). Proposta: criar variantes verdes de
  `btn_flag` (ex.: `btn_flag_green_rest/pressed`, ou um parâmetro de
  cor no `pill()`) SÓ para a 303, deixando `keycap` intacta. Se o
  Elton quiser as pattern keys verdes também, é mudança compartilhada
  (todas as fileiras) — perguntar, não assumir. Os LEDs da 303
  (`led_303*`, vermelhos hoje, `parts.rs:1785-...`) ficam vermelhos
  (o mockup não pede trocar).
  **Resolvido no item 3 da fila da skin:** os DOWN/UP/ACCENT/SLIDE
  verdes (feitos no `cf8acb3`) SÃO os "passos verdes" do mockup no
  layout real — são os botões de edição de passos. As teclas ficam
  piano branco/preto e os LEDs vermelhos: no 303 de verdade os passos
  são as teclas e os LEDs são vermelhos; os 16 botões quadrados verdes
  do mockup são invenção da IA (o 303 real não tem esses botões), e
  virar as teclas em botões verdes exigiria trocar o layout — fora do
  escopo da skin. Se o Elton quiser os LEDs verdes, é outra decisão.
- Display `edit_step`: dígitos `seg_*` viram âmbar globalmente (§6.5);
  o frame `display_frame` já é escuro — manter.
- O que NÃO muda: teclas brancas/pretas (`gKeyW`/`gKeyB`), layout,
  `switch_wave_*`.

### 6.2 TR-808 — painel preto, botões laranja/vermelho, display BPM âmbar

- `bg_tr808` (`parts.rs:1975`): trocar `g808` (oliva `#4a473d/#3a372f`)
  por **preto** (`#1a1a1a`-like, com o mesmo `GRAIN_808`); rótulos
  `LAB_808 #d8d3b6` mantêm (creme sobre preto lê bem); chips `CREAM`
  mantêm.
- Knobs `knob_808_red/white`: manter as cores (o mockup mostra knobs
  pequenos laranja/vermelho/branco por instrumento — já é o desenho
  atual); se o Elton quiser TODOS laranja, é só `knob_808_white_body`.
- Step keys `step808_*`: já são vermelho/laranja/amarelo/branco
  (`g808kR/O/Y/W`) — **já estão no alvo**; só conferir o tom contra o
  mockup (o vermelho atual é `#e8372b`-like; o mockup é mais laranja no
  2º grupo — ajuste fino, não redesign).
- "Display 120 BPM âmbar": a 808 NÃO tem display BPM no layout real
  (o "120 BPM" do mockup é invenção — o tempo vive no transport).
  NÃO adicionar display. O âmbar entra nos LEDs/step keys.
- `switch_808_*`, `sel808_*`, `mod_view`: manter (o mod view é a janela
  do kit; não recolorir).

### 6.3 TR-909 — cinza escuro, pads âmbar, display KIT âmbar, knobs escuros

- `bg_tr909` (`parts.rs:2259`): trocar `g909` (pálido
  `#efeee9/#dddbd3`) por **cinza escuro texturizado** (`#3a3a38`-like +
  `GRAIN_909` marble, que já existe); tinta `INK_909 #3a3a37` → clara
  (`#e8e6e0`-like) — TODOS os rótulos da 909 usam `INK_909` (labels dos
  knobs, nomes, FLAM, números dos steps); trocar o const propaga.
  Chips `g909hdr` (cinza `#5b5c5c`) mantêm ou escurecem um tom; rótulo
  laranja `#f0732a` dos chips mantém.
- Knobs `knob_909`: corpo `g909Wall/g909Top` (cinza médio) → **mais
  escuro** com ponteiro laranja (o ponteiro já é `#ff7a1c` —
  `parts.rs:364-...` — manter). Faders: a 909 NÃO tem faders no layout
  real (os 9 faders do mockup são invenção) — não adicionar.
- Step keys `step909_*`: o estado 0 (apagado) hoje é prata (`gSilver`)
  com barra `#6a1d16`; os estados 1/2/3 são laranja/vermelho/verde.
  "Pads âmbar": o estado aceso principal (valor 2, vermelho hoje)
  poderia virar âmbar — **decisão**: o mockup mostra pads âmbar
  acesos. Proposta: valor 2 → âmbar (`#ff9a3a`, hoje é o valor 1);
  re-mapear 1/2/3 para âmbar/vermelho/verde exige tocar
  `tr909_controls` + o modelo (o valor do step é dado do engine, não
  cor livre) — NÃO re-mapear valores; em vez disso, se o Elton quiser
  pads âmbar, trocar a COR do valor 2 para âmbar e documentar (o valor
  1 continua laranja claro). É mudança só de arte, sem tocar o modelo.
  Registrar a escolha na revisão visual.
- "Display KIT âmbar": a 909 NÃO tem display KIT no layout real (o
  "KIT: 909 STANDARD" do mockup é invenção). NÃO adicionar. O âmbar
  entra nos chips/LEDs.
- `sel909_*` / `led909_*`: manter (o lit já é `#ff9a3c`/`#ffb061`).

### 6.4 Sampler 3-M4T1C — escuro + onda verde

- `bg_ondamoler` (`parts.rs:2530`): hoje usa `g909` (pálido) — trocar
  para **escuro** (o mockup `tela-tema-m4t1c.webp`: painel escuro).
  Como a 909 também vai para cinza escuro, o sampler pode reutilizar
  o MESMO gradiente escuro novo da 909 ou um próprio (ex.: `#232326`
  com `GRAIN_909`); tinta `INK_909` → clara (o sampler usa `INK_909`
  nos rótulos). A linha central laranja `#f0732a` da wave screen →
  **verde** (a onda pintada pelo app: verificar onde a cor da onda
  vive — o app pinta a envelope na tela; se a cor estiver hardcoded
  no app (`skin/svg.rs` wave paint), trocar lá; se vier do bg, trocar
  no bg. O implementador verifica e registra).
- Header "3-M4T1C" (`g909hdr`) mantém; lane pads (`step909_*`
  reutilizados) mantêm; knobs `knob_909` (os mesmos da 909 — se a 909
  escurecer os knobs, o sampler herda; aceito: mockup mostra knobs
  escuros no sampler também).
- REC/PLAY/LOOP/TRIM do mockup: NÃO existem no layout real (o sampler
  tem LOAD, MODE, CHOP, REV, WARP) — não adicionar.

### 6.5 Faixa do topo + displays âmbar (global) + madeira/fundo

- Faixa: painéis **escuros** (o mockup `tema-efeitos-topo.webp`: preto
  texturizado com títulos laranja). `gray_plate` (GRAY `#5f7079`) →
  novo cinza-escuro SÓ para os `bg_*` da faixa (criar um `plate()` com
  fill próprio ou um const `GRAY_FX`; NÃO trocar `GRAY` global — ele
  alimenta transport/pattern/mixer). Títulos "MASTER/MIXER/PCF/DELAY/
  DIST/COMP" em laranja (o `header()` hoje pinta o título em
  `#f7f7f2` sobre o gradiente; para a faixa, o gradiente `gHdrFx`
  (azul) → **escuro com título laranja** — ou seja: novo gradiente
  `gHdrFxDark` + título laranja, ou manter `gHdrFx` azul e só trocar a
  cor do título. Proposta: criar `gHdrFxDark` (o azul atual é do tema
  task-179; o mockup da faixa é preto/laranja). Registrar os hexes.
  `gHdrMix` é compartilhado mixer+master (§2.3): se o master da faixa
  quiser header próprio, criar `gHdrMaster` (não tocar `gHdrMix`).
- Displays âmbar (GLOBAL): `digits()` (`parts.rs:2939-...`): lit
  `#ff5545` + glow `#ff3020` → **âmbar** (ex.: lit `#ffb02e`, glow
  `#ff8a1c`, apagado `#4a2f0c` — tons a calibrar contra o mockup;
  o transport (tempo/bar/loop), pattern steps, PCF pattern, delay
  steps e sampler bar TODOS viram âmbar juntos — é o alvo dos
  mockups). `display_frame` (face `#1c0505`) mantém (fundo escuro
  avermelhado lê bem com âmbar; se ficar estranho, trocar para
  `#1c1005`).
- LEDs: `ledR/ledG/ledY` + halos já existem — a faixa usa verde/âmbar
  (power lamps, meters) como hoje. `meter4` (headers) mantém as cores
  (vermelho/âmbar/verde por segmento). GR LEDs mantém `GR_COLORS`.
- Madeira: `gWood` mantém (o mockup mostra madeira quente — o gradiente
  atual já é quente); só corrigir o clipPath 510→740 (§6.6).
  Fundo: `SEAM #14181b` mantém (fundo escuro); desk (`desk_tile` +
  `backdrop.rs`) NÃO muda (não é o painel).
- Transport/pattern: NÃO mudam de cor nesta task (o briefing não pede;
  o transport continua cinza `GRAY`, pattern continua header vermelho
  `gHdrPat`). Se o Elton pedir depois, é outra task.

### 6.6 Verificação visual (obrigatória, não opcional)

1. `cargo run -p orb-ui-art -- gen && -- check`
   (`main.rs:28-69`): regenera tudo; `check` renderiza cada parte em
   1x/2x/3x e escreve `assets/ui/preview/panel_{1,2,3}x.png` +
   `preview/parts_{1,2,3}x.png`. Zero problemas, senão o commit não
   vai.
2. Renderizar o painel composto: `orb_ui_art::generate()` + `render()`
   → PNG (o `/tmp/artview` da round 5 — **foi apagado no recycle do
   sandbox; reconstruir** a partir de `memory/state.md`, entrada
   Round 5: um binário/exemplo que chama `generate`, pega
   `panel.svg`, renderiza com `orb_ui_art::render` e salva o PNG;
   idem `/tmp/artdiff` para regenerar `assets/ui` a partir do gerador).
   Guardar o helper reconstruído em `~/workspace/tools/` (não em
   `/tmp`, que é apagado no recycle — lição do `AGENTS.md`: nada que
   acumule ou precise persistir vai para `/tmp`).
3. Comparar o PNG contra os mockups, painel por painel (checklist):
   cor do painel (303 prata / 808 preto / 909 cinza escuro / sampler
   escuro / faixa escura); displays âmbar (todos); step/pad colors
   (808 R/O/Y/W, 909 âmbar, 303 flags verdes); knobs (303 pretos,
   808 pequenos, 909 escuros, faixa laranja/preto); nenhum controle
   movido/encolhido (comparar o TSV novo com o antigo por `id`:
   todo controle fora da faixa e fora de s3m_* deve ter o MESMO
   `(x, y)` +115 em y e o MESMO `(w, h)`; todo controle da faixa deve
   ter o MESMO `(w, h)` e só `(x, y)` novos).
4. Checagem mecânica de overlaps (a que achou o LOAD pill em 200→207.5
   na round 5): intersectar todos os rects de controles do TSV novo;
   qualquer interseção nova é bug até prova em contrário (bleed NÃO
   conta — só o rect).
5. O "screenshot para o Elton" é o `preview/panel_1x.png` renderizado
   (estado demo), NUNCA um mockup. Se ele pedir a tela viva, o app tem
   `--screenshot` (`app.rs: Shot`, `main.rs`) — secundário.

---

## 7. Testes que afirmam posições/contagens (atualizar)

Regra geral: testes que clicam **por id** (`h.click("delay.on")`,
`Harness::center(id)`) são imunes à mudança — o centro vem da tabela.
Testes com **coordenadas literais** ou **contagens literais** precisam de
novos valores (listados). Testes com **origens literais** precisam do
+115.

### 7.1 `crates/orb-ui/src/layout.rs` (lib, testes inline)

| Teste | Expectativa atual | Nova |
|---|---|---|
| `layout_has_every_control` (`:96-111`) | 423; `transport.play` em (112,21,32,25) | **423** (a faixa move, não adiciona; Task 2 líquida 0 — ver §5.3). `transport.play` igual (transport não move). |
| `backgrounds_match_the_art_generator` (`:114-...`) | focus bars `(86, 50+115r)` e `(98,510)`; `tr808.bg` = `TR808_ORIGIN`, `tr909.bg` = `TR909_ORIGIN` | focus bars `(86, 165+115r)` e `(98,625)`; origens novas (§4.5). A comparação gerador×TSV é automática — o que muda são os literais do teste. |
| `the_rows_focus_areas` (`:125-...`) | `at(100,60)=0`, `at(100,164.9)=0`, `at(100,165)=1`, `at(100,509)=3`, `at(100,510)=4`, `at(100,624.9)=4`, `at(100,625)=None`; `size=(624,625)` | Somar 115 a TODO y: `at(100,175)=0`, `at(100,279.9)=0`, `at(100,280)=1`, `at(100,624)=3`, `at(100,625)=4`, `at(100,739.9)=4`, `at(100,740)=None`; `size=(624,740)`. Os `at(10,60)=None`, `at(525.9,60)=Some(0)`, `at(526,60)=None` viram y=175 (o x não muda). |
| `the_logo` (`:144-...`) | logo (474,1,134,48) | Igual (transport não move). |
| `the_selection_marks_match_the_art` (`:155-...`) | usa `TR808_ORIGIN`/`TR909_ORIGIN` | Igual via consts atualizadas (§4.5). |

### 7.2 `crates/orb-ui/src/model.rs` (lib, testes inline)

| Teste | Atual | Novo |
|---|---|---|
| `every_switch_value_draws_an_existing_part_by_the_engine_rule` (`:2063-...`) | `switches.len() == 10` | **12** (Task 2: +`s3m_pcf.mode`, +`s3m_delay.triplet`). A faixa do topo não adiciona switches. (Ver §5.3 sobre `switch_fx_*` e o caso `pcf.mode` em `behavior.rs:113-119`.) |
| Demais testes do modelo | valores de knobs/faders por id | Imunes (por id), EXCETO qualquer teste que afirme o default de `s3m_pcf.*` como knob — com a Task 2 viram faders (defaults 0/550/1000/300, §5.3). Rodar e ver. |

### 7.3 `crates/orb-ui/src/embed.rs` (lib, testes inline) — números literais 625

`the_corner_scales_the_panel_and_keeps_the_menu_bar` (`embed.rs:755-...`,
`MENU_H=22`, `MARGIN_X=16`, `g=32`, `m=22`). Novos valores (H=740):

| Asserção | Atual | Nova |
|---|---|---|
| `window_height(624+g)` | `625+m` (=647) | **`740+m`** (=762) |
| `corner_size((624+g, 625+m))` | `(624+g, 625+m)` | **`(624+g, 740+m)`** |
| `corner_size((1248+g, 600))` | `(1248+g, 1250+m)` | **`(1248+g, 1480+m)`** (k=2; 1248×740/624=1480 exato) |
| `corner_size((700, 1042))` | `(1050, 1042)` | **`(892, 1042)`** (k=max(668/624, 1020/740)=1.3784; w=round(624×1.3784)+32=892; h=round(860×740/624)+22=1042) |
| `corner_size((10,10))` | `(312+g, 313+m)` | **`(312+g, 370+m)`** (k=0.5; 312×740/624=370 exato) |
| `window_height(700)` | `((700-g)×625/624).round()+m` (=691) | **`((700-g)×740/624).round()+m`** (=814) |
| `window_height(1248)` | `1240.0` | **`1464.0`** (round(1216×740/624)=1442, +22) |
| comentário "round(1216 x 625 / 624) + 22" | — | "round(1216 x 740 / 624) + 22" |

### 7.4 Testes de integração (`crates/orb-ui/tests/`)

| Arquivo / teste | Sensível a | Ação |
|---|---|---|
| `interaction.rs` — `view_keeps_the_aspect_ratio_and_letterboxes` (`:544-...`) | literais 625 / 312.5 | `wide`: Rect(1248, **740**), scale 1.0, origin (312,0). `tall`: Rect(312,600), scale 0.5, origin.y = (600−370)/2 = **115** (era 144). Comentário "624 x 625" → "624 x 740". O resto do arquivo clica por id (`center(id)`) — imune. O doc do arquivo ("624 x 510") está stale desde 625 — corrigir. |
| `interaction.rs` — `space_toggles_play_and_arrows_move_the_focus` (`:423-...`) | focus 4 = sampler | Imune (ainda 5 fileiras, `controller.rs:165 rem_euclid(5)`). |
| `keyboard.rs` — `up_and_down_move_the_focus_and_wrap` (`:194-...`) | focus 4 wrap | Imune (5 fileiras). |
| `wired.rs` — cliques em `delay.*`, `pcf.*`, `comp.*`, `master.*` (`:323-338, 528-556, 1060-...`) | ids | Imunes (por id). **Pré-existente**: `wired.rs:1180` (loop_end 4×BAR vs expectativa de 1 bar), `:1230/:1268/:1296/:541` (defaults de knobs do painel vs bytes do engine) já falham desde a round 5 — NÃO são regressão deste trabalho; não perseguir aqui. |
| `gain_reduction.rs` (`:27`) | `comp.gr{i}` por id | Imune. |
| `switch_values.rs` (`:28-29,191`) | `pcf.mode`, `delay.triplet` por id | Imune (valores, não posições). |
| `skin.rs:133` (moved_skin, `transport.play` em (26,22)) e `:253` (janela 624x510, skin sintética) | skin sintética própria | Imunes (não usam a tabela moderna). **Pré-existente**: `skin.rs:133/259` falham desde a round 2 (cliques na skin sintética não chegam ao transport) — não é regressão. |
| `part_textures.rs:88` | contagem de texturas no resize | Provável imune (tamanhos de janela arbitrários), mas **re-rodar**: a altura do painel muda a rasterização. **Pré-existente**: falha desde a round 2 (desk tile +1 no resize) — não é regressão. |
| `classic.rs` | geometria clássica 624x510 | **Nada muda.** Exceção: `the_same_input_gives_the_same_state_in_both_skins` (`:993`) — re-rodar (o input é por `Ctl`, imune em teoria). |
| `browser.rs`, `browser_scroll.rs`, `pattern_editor.rs` | janelas 624x510 literais | Janelas de diálogo/editor, não o painel — re-rodar; o `View::fit` letterboxa mais o painel atrás, o que não deve afetar os cliques do editor. Se algum falhar por escala, anotar como consequência, não como bug do editor. |
| `min_window.rs`, `theme.rs` | `PANEL_W/H` via consts | Imunes (usam os consts; `theme.rs` usa `PANEL_H+MENU_H`). `min_window` não depende da altura do painel. |
| `menu.rs` (WIP não commitado na sessão-pai) | — | **Não tocar.** A sessão-pai é dona. Se os testes de menu falharem por altura, reportar a ela. |

### 7.5 `crates/orb-ui-art/tests/art.rs`

| Teste | Ação |
|---|---|
| `committed_assets_match_the_generator` (`:14`) | Passa sozinho APÓS o `gen` (o commitado tem que ser regenerado no mesmo commit). |
| `every_part_renders_at_1x_2x_3x` (`:38`) | Re-rodar: novos `bg_*` (66x115, 44x115, 82x115) e novos dígitos âmbar têm que renderizar sem problema e sem `<text>`. |
| `controls_are_inside_the_panel` (`:83`) | É o guarda da geometria: todo `ctl` dentro de `PANEL_W×PANEL_H`. Vai falhar se qualquer seção nova passar de 740 ou de 624 — é o teste que prova o §4. |
| `the_labels_are_inter_outlines` (`:54`) | Imune (só proíbe `<text>`/fonte). |
| `iconset_has_the_ten_sizes`, `ico_has_the_sizes...` | Imunes (ícone). |

### 7.6 O que NÃO é teste mas quebra se esquecer

- `docs/ui_spec.md` §19 (onde a arte deixa as tabelas da spec) e
  `assets/ui/README.md` (tabela de backgrounds, "624 x 510") — atualizar
  no mesmo commit (a README já está stale em 625; não deixar stale em
  740).
- `crates/orb-ui/src/skin/mod.rs:36` e `app.rs:8` (docs "624:625").
- `memory/state.md` — registrar a entrega quando o commit pousar
  (o padrão do repo).

---

## 8. Ordem do trabalho (passos numerados)

Pré-condição: o `cargo test -p orb-ui` da sessão-pai terminou (nunca
rodar cargo em paralelo com ele). Trabalho em branch própria, UM commit
por task do backlog (regra do repo: `backlog` — a task vai de To Do para
Done no seu único commit; assunto `<area>: <what>` ≤ 72 chars, ex.
`ui: top effects strip and skin colors`).

### Passo 0 — Decisões que travam o resto (pedir ao Elton ANTES de codar)

1. Mixer na faixa: 4 canais (primária §4.2) ou 5 (alternativa §4.4)?
2. "Botões verdes" da 303: só os flag buttons, ou as pattern keys também
   (§6.1)? E o pad âmbar da 909: recolorir o valor 2 (§6.3)?
3. Task 2: level do `s3m_delay` fica 0.7 (preserva o som) ou 0.8
   (briefing) (§5.3)?
4. (Adendo §10) A ordem de implementação do rack dedicado — junto ou
   depois desta skin? Ver §10.7.

Sem (1), a geometria da faixa não pode ser fechada. (2) e (3) podem ser
decididas durante, mas travam a revisão visual.

### Passo 1 — Faixa do topo: geometria (só `layout.rs` da art + consts)

1. `crates/orb-ui-art/src/layout.rs`: `PANEL_H` 625 → **740**.
2. `layout()`: transport fica; `pattern`/`tb303`/`tr808`/`tr909`/
   `ondamoler`/`mixer5`/`s3m_*` ganham +115 em `oy` (trocar os literais
   `50`/`280`/`395`/`510` e o `50+115r/c` — ver lista no §8.2);
   `mixer()` vira a faixa (mixer1..4 em (86+44c, 50), mixer5 fica na
   fileira); `master()`/`effects()` ganham as origens da faixa (§4.2).
3. `tsv()`: `ROW_AREA` → `(16,165,510,115)`; origens `(o8,o9)` →
   `((90,395),(90,510))`; `ondamoler.focus` → `(98,625)`; `ondamoler.row`
   e `ondamoler.wave` → y 625/645; ordem de desenho: strip antes das
   fileiras.
4. `crates/orb-ui/src/layout.rs`: `PANEL_H` 625 → 740;
   `TR808_ORIGIN`/`TR909_ORIGIN` → `(90,395)`/`(90,510)`.
5. Gate: `cargo run -p orb-ui-art -- gen` + `cargo test -p orb-ui-art`
   (o `controls_are_inside_the_panel` prova o encaixe). Ainda SEM cor
   nova: o painel deve renderizar idêntico em layout, só deslocado.
   Verificar o `preview/panel_1x.png` — fileiras abaixo da faixa,
   nada cortado.

### Passo 2 — Faixa do topo: reflow interno de master/mixer (art + layout)

1. `parts.rs`: `master_bg` → 66x115 (novo desenho, §4.3);
   `mixer_bg` → 44x115 por canal (novo desenho, header CH1..CH4);
   `bg_pcf`/`bg_delay`/`bg_dist`/`bg_comp` → 82x115 (mesma largura,
   redesenhar para a altura; DIST com knobs em y48).
   Atualizar os `gray_plate(ox,oy)` e `grain(ox,oy)` literais para as
   origens novas (o grão é ruído — fase errada é invisível, mas
   corrigir por correção).
2. `layout.rs` (art): `mixer()` com os locais novos do canal 44 px
   (§4.3); `master()` com os locais novos (§4.3); `effects()` com os
   mesmos locais de hoje (só a origem muda); `fx_header` igual.
3. Gate: `gen` + `cargo test -p orb-ui-art` + checagem mecânica de
   overlaps no TSV novo (§6.6 item 4). Controles: 423 (o teste prova).

### Passo 3 — Task 2 (sampler FX) — geometria + modelo + engine

1. Art/layout: `bg_s3m_pcf` 82x55 → 82x111 + faders (locais §5.2);
   `bg_s3m_delay` 82x55 → 70x115 + 2 knobs (locais §5.2); vswitches
   `s3m_pcf.mode` / `s3m_delay.triplet` (`switch_fx_*` reutilizado);
   segundo `fg_pcf` em `layout.foregrounds`.
2. Engine: `triplet: bool` em `OwnDelaySettings` (`bus.rs:56-73`) +
   fator 4/3 em `OwnDelay::process` (`s3m_fx.rs:109-...`).
3. Modelo/app: braço de fader `s3m_pcf` em `Panel::new` (defaults
   0/550/1000/300); braço `s3m_pcf.*` em `set_fader` (Studio Edit);
   remover leituras de knob `s3m_*` em `app.rs::sampler_settings`;
   escrever `level`/`damp` literais (decisão do Passo 0.3) e ler
   `switch_position` para mode/triplet.
4. Gate: `cargo test -p orb-engine --lib` (inclui `studio::bus` /
   `s3m_fx` tests) + `cargo test -p orb-ui --lib` (switches 12,
   `layout_has_every_control` 423).

### Passo 4 — Cores (só `svg.rs` paleta/defs + `parts.rs`, sem geometria)

1. `digits()` → âmbar (§6.5). É a mudança de maior blast radius
   (todos os displays) — fazer PRIMEIRO dentro do passo 4 e olhar o
   preview antes de continuar.
2. `bg_tb303` + `knob_303_*` (prata/laranja/preto/verde, §6.1);
   `bg_tr808` (preto, §6.2); `bg_tr909` + `INK_909` + `step909_*`
   (§6.3); `bg_ondamoler` (escuro/verde, §6.4); faixa (`gHdrFxDark` /
   `gHdrMaster`, placas escuras, §6.5); madeira clipPath 510→740.
3. Gate a cada sub-passo: `gen` + `check` + olhar o `preview/`.
   Não avançar com o painel "quase" — o olho do Elton é o QC final.

### Passo 5 — Testes do app (atualizar os literais do §7)

1. `orb-ui/src/layout.rs`: focus areas + focus bars (§7.1).
2. `orb-ui/src/model.rs`: switches 10→12 (§7.2).
3. `orb-ui/src/embed.rs`: números 625→740 (§7.3).
4. `tests/interaction.rs`: `view_keeps_the_aspect_ratio...` (§7.4).
5. Docs: `assets/ui/README.md`, `docs/ui_spec.md` §19, comentários
   stale (§3, fim).
6. Gate: `cargo +nightly-2026-10-18 fmt --all --check` (o fmt do CI é
   ESSA nightly; stable fmt escreve diferente — `memory/state.md`,
   round 5); `cargo clippy --all-targets -- -D warnings`;
   `cargo test -p orb-ui-art`; `cargo test -p orb-ui --lib`;
   `cargo test -p orb-ui` (integração; rodar DEPOIS do job da
   sessão-pai, nunca em paralelo); `cargo test -p orb-engine`;
   clippy wasm (o gate do CI; local só com clang — se não houver,
   deixar para o CI e ler o log); por fim `cargo test --workspace`
   (o gate final — `memory/state.md`: "cargo test --workspace is the
   gate"). O plugin (`orb-plugin`) tem que continuar compilando:
   `cargo check -p orb-plugin` (o tamanho inicial do editor vem de
   `PANEL_H` via const — muda sozinho).

### Passo 6 — Revisão visual + entrega

1. Reconstruir `/tmp/artview` e `/tmp/artdiff` (apagados no recycle)
   e guardá-los em `~/workspace/tools/` desta vez (§6.6).
2. `preview/panel_1x.png` (e `panel_2x.png`) + checklist do §6.6 item 3.
3. Commit único (`ui: ...`, ≤72 chars) com `gen` rodado (o teste
   `committed_assets_match_the_generator` exige o commitado igual ao
   gerador — NUNCA commitar sem o `gen` depois da última edição de
   `parts.rs`/`layout.rs`/`svg.rs`; a round 5 já mordeu isso: o último
   retoque de TSV à mão foi revertido pelo `gen`).
4. Registrar em `memory/state.md` (padrão do repo) e espelhar no Drive
   (`bash ~/workspace/tools/backup-drive/sync_drive.sh` — regra
   permanente do `AGENTS.md`: toda mudança de skill/agente/script é
   espelhada; este plano é documento, mas a skill de skin muda junto).

### 8.2 Lista de literais de Y que precisam do +115 (checklist do Passo 1)

`crates/orb-ui-art/src/layout.rs`: `pattern()` oy `50+115r` → `165+115r`;
`tb303()` oy idem; `tr808` `(90,280)` → `(90,395)`; `tr909` `(90,395)` →
`(90,510)`; `ondamoler` `(98,510)` → `(98,625)`; `mixer()` oy `50+115c`
→ mixer1..4 vão para a faixa, mixer5 `(456,625)`; `master` `(526,50)` →
`(16,50)`; `effects` `(526,148/259/352/417)` → `(266/352/438/524, 50)`;
`s3m_pcf` `(526,510)` → `(526,625)`; `s3m_delay` `(16,510)` → `(16,625)`;
`ROW_AREA` `(16,50,...)` → `(16,165,...)`; `tsv()` `(o8,o9)`,
`ondamoler.focus/row/wave`. `crates/orb-ui-art/src/parts.rs`: `wood`
16x625 → 16x740 (e clip 510→740); `grain`/`gray_plate` literais de
origem em `tr808_bg` (90,280), `tr909_bg` (90,395), `ondamoler_bg`
(98,510), `mixer_bg` (456, oy), `master_bg` (526,50), `fx_bg`
(526,148/259/352/417, 526/16,510); `pattern_bg` oy `50+115r`.
`crates/orb-ui/src/layout.rs`: `PANEL_H`, `TR808/TR909_ORIGIN`, testes
do §7.1. `crates/orb-ui/src/embed.rs`: testes do §7.3. `app.rs:8`,
`skin/mod.rs:36`, `backdrop.rs:31`, `main.rs:26`, `interaction.rs:2`
(comentários).

### 8.3 Gates — quando roda o quê

| Gate | Quando |
|---|---|
| `cargo run -p orb-ui-art -- gen && -- check` | após CADA edição de `parts.rs`/`layout.rs`/`svg.rs` (art). |
| `cargo test -p orb-ui-art` | após cada passo de art; antes de qualquer commit. |
| `cargo +nightly-2026-10-18 fmt --all --check` | antes do commit (só essa nightly; stable diverge). |
| `cargo clippy --all-targets -- -D warnings` | antes do commit (orb-ui-art e orb-engine rodam sem ALSA; orb-ui/orb-plugin precisam de ALSA ou do stub — ver `memory/state.md` round 5). |
| `cargo test -p orb-engine --lib` + `--test corpus_golden` | Passo 3 (Task 2 mexe no engine; bit-exact: o corpus tem que continuar verde — o triplet novo só ativa com `triplet=true`, que nenhum projeto antigo tem). |
| `cargo test -p orb-ui --lib` | Passos 1–5. |
| `cargo test -p orb-ui` (integração) | Passo 5, depois do job da sessão-pai. |
| `cargo test --workspace` | Gate final antes do commit. |
| clippy wasm / CI | O CI é o gate para wasm32 (sem clang no sandbox). Ler o log do CI antes de declarar verde. |

### 8.4 O screenshot real para o Elton

`assets/ui/preview/panel_1x.png` (gerado por `orb-ui-art check` a partir
do `panel.svg` composto — estado demo: song mode, tocando, loop on,
tempo 140, bar 9, fileira 1 com foco, BD selecionado nas duas drums).
É a tela REAL renderizada pelo mesmo renderer do app (resvg, o renderer
do `egui_extras`), não um mockup. Secundário: `--screenshot` do app
(`app.rs: Shot`) para a tela viva, se ele pedir.

---

## 9. Riscos / perguntas abertas

1. **A largura da faixa (o risco nº 1).** O "só mover" precisa de 760 px
   e só há 592 (§4.1). A primária cabe (570) SÓ com o reflow de master
   (82→66) e mixer (70→44 por canal). Os reflows são medidos (§4.3),
   mas nunca foram desenhados: se na prática o canal de 44 px ficar
   ilegível (rótulos DIST/PCF/COMP + fader + 2 knobs), a alternativa é
   a §4.4 (5 canais, 614 — pior) ou alargar o painel (não recomendado).
   Se nem 44 px funcionar, PARAR e reportar as medidas em vez de
   encolher controles (regra do briefing).
2. **Mixer5 ficar na fileira.** Assimetria (§4.2) precisa da confirmação
   do Elton (Passo 0.1). Se ele quiser os 5 na faixa, a geometria muda
   (§4.4) e a fileira do sampler ganha um buraco de 70 px.
3. **A decisão do rack dedicado (18:01, §10) muda o `layout()`.**
   Hoje `layout()` é uma função pura de geometria fixa; com racks
   dedicados, a altura passa a depender da sessão (740+115n) e o
   `layout.tsv` commitado vira só o caso-base. Se o §10 for feito junto,
   o Passo 1 precisa desenhar `layout()` já parametrizado (cursor de Y
   em vez de `50+115r`); se for feito depois, o Passo 1 pode manter a
   aritmética e o §10 refatora. Decidir no Passo 0.4 — refatorar duas
   vezes é pior que esperar.
4. **Os 115 px da faixa são altos para o DIST.** O conteúdo do DIST
   ocupa 59 px; mesmo centralizado (knobs y48) sobram ~36 px de placa
   vazia (§4.2). Aceitável (placa, não seam), mas o Elton pode achar
   vazio — alternativa: faixa com altura por seção (não uniforme)
   complica o `ROW_AREA` e o cursor; não propor sem ele pedir.
5. **Dígitos âmbar globais.** Trocar `seg_*` muda TODOS os displays
   (transport incluso). É o alvo dos mockups, mas é irreversível no
   mesmo commit se o Elton preferir o transport vermelho — fazer o
   Passo 4.1 isolado e mostrar o preview antes de continuar.
6. **Recolorir `INK_909` afeta o sampler.** O sampler usa `INK_909`
   nos rótulos (`ondamoler_bg`); escurecer a 909 clareia o sampler
   junto — aceito (§6.4), mas se os tons divergirem, criar `INK_S3M`.
7. **O grão (`grain`) é lançado em coordenadas do painel.**
   Reutilizar `bg_pcf`/`bg_delay`/etc. em outra origem (faixa, §10)
   deixa a fase do ruído "errada" — invisível (ruído aleatório,
   clipado por placa), mas os literais de origem em `parts.rs` devem
   ser atualizados onde a placa é ÚNICA (808/909/sampler/pattern/mixer)
   e podem ficar onde a placa é REUTILIZADA (efeitos). Não criar
   variantes de bg por origem.
8. **Testes já vermelhos (não são regressão).** `wired.rs:1180,
   1230/1268/1296/541`, `skin.rs:133/259`, `part_textures.rs:88`
   falham desde as rounds 2/5 (`memory/state.md`, Round 5 verdict) —
   o fork nunca teve a suíte totalmente verde. O implementador deve
   comparar antes/depois e NÃO tentar consertá-los neste commit.
9. **A madeira (clipPath 510).** Stale desde antes da fileira do
   sampler; o grão já não cobre os últimos 115 px hoje. Corrigir para
   740 é trivial, mas prova que ninguém olhou a madeira renderizada
   em 625 — olhar o preview com atenção nas bordas.
10. **O plugin.** `orb-plugin` usa `PANEL_H` para o tamanho inicial do
    editor (`editor.rs:54-55`) e `embed.rs` para o fit — muda sozinho
    via const, mas o editor do plugin com 740 px de altura pode ficar
    grande demais em telas pequenas; o `MIN_SCALE` (0.5) e o resize
    de canto continuam funcionando (fórmulas em `embed.rs:250-275`).
    Testar o redimensionamento do editor no Passo 5.
11. **Nada aqui muda DSP ou bit-exactness** — exceto a Task 2
    (`triplet` novo, default `false`; projetos antigos não o têm, então
    o som não muda). O `corpus_golden` do Passo 3 prova isso.
12. **O `.rbse` / compat com o ReBirth original.** Nada neste plano
    toca o formato (só o §10 toca persistência). A assunção "o original
    ignora chunk desconhecido" continua não provada
    (`memory/t9-rack.md`, § "Compatibility") — fora do escopo aqui.

---

## 10. ADENDO — rack de efeitos DEDICADO por instrumento (Elton, 03/12/2026 18:01, decisão fechada)

> Cada instância de instrumento (303, 808, 909, sampler 3-M4T1C, módulos
> extras) pode ter o seu próprio rack de efeitos dedicado, adicionável e
> removível na UI, com indicação clara de a qual instrumento ele pertence
> (ex.: um rack para 1 303, outro para a 808; 808 A e 808 B podem ter racks
> diferentes). O rack dedicado é HORIZONTAL, no mesmo estilo da faixa do
> topo (PCF, Delay, Distortion, Compressor + os controles de cada efeito),
> mas SEM a seção Master. Roteamento: instrumento → rack dedicado dele
> (se existir) → rack Master → exportação. Sem rack dedicado: instrumento
> → rack Master → exportação. O rack dedicado NÃO tem master outlet: a
> saída dele vai para o Master, e é do Master que se exporta a música
> completa. Persistência (.rbse, chunks RKIT/RACK): salvar quais
> instrumentos têm rack dedicado e as configurações de cada efeito dele;
> sem rack dedicado salvo, o instrumento usa o Master. Música antiga sem
> nada disso continua soando byte-idêntica.

Este adendo NÃO muda §§1–9 (a faixa do topo continua sendo o rack
Master, com as seis seções). Ele acrescenta um segundo artefato que usa
a MESMA geometria de seções — e, por isso, impõe uma exigência nova ao
`layout()`: a altura do painel passa a depender de quantos racks
dedicados existem na sessão (§10.6).

### 10.1 Onde o rack dedicado aparece na tela (posição)

**Proposta primária: uma faixa horizontal logo ABAIXO da fileira do
instrumento dono**, com a largura total do painel (x 16..608, entre as
madeiras), altura 115 (§10.2). Exemplos (caso-base H=740, sem outros
racks):

| Dono | Fileira do dono | Faixa dedicada |
|---|---|---|
| tb303_1 | y 165..280 | y 280..395 |
| tb303_2 | y 280..395 | y 395..510 |
| tr808 | y 395..510 | y 510..625 |
| tr909 | y 510..625 | y 625..740 |
| 3-M4T1C | y 625..740 | y 740..855 (no pé do painel) |

Cada faixa empurra TODAS as fileiras abaixo dela em +115 (o cursor de Y
é sequencial, §10.6). Com `n` racks dedicados, `PANEL_H = 740 + 115n`
(ex.: 1 rack → 855; 2 racks → 970). A ordem das faixas segue a ordem
das fileiras (a faixa do 303_1 vem antes da fileira do 303_2, etc.) —
nunca duas faixas adjacentes sem fileira entre elas, salvo dois donos
adjacentes com rack (ex.: 303_1 com rack em 280..395 e 303_2 em
395..510: a faixa do 303_1 fica imediatamente acima da fileira do
303_2 — legível porque a placa de rótulo do dono (§10.3) separa).

**Confirmação contra a composição das fileiras** (`layout.rs:208-...`):
hoje cada fileira é `pattern(r) + máquina + mixer(c)` com
`oy = 50+115r` (após §4: `165+115r`) e o `tsv()` gera `row` areas e
focus bars por `r`. A faixa dedicada NÃO é uma fileira: não tem pattern
section, não tem mixer strip próprio, não tem focus bar nem `row` area
(§10.3). Ela é um novo tipo de seção, emitida pelo gerador ENTRE a
fileira do dono e a próxima. Isso exige que `layout()` deixe de calcular
`oy` por aritmética (`50+115r`) e passe a avançar um **cursor de Y**:
`y=165` (primeira fileira) → emite fileira (115) → se o dono tem rack,
emite a faixa (115) → próxima fileira... — ver §10.6. **Sem o cursor,
a posição proposta não funciona**: qualquer `oy = 165+115r` fixo erra
todas as fileiras abaixo do primeiro rack.

**Alternativa (se a primária não funcionar):** faixa dedicada DENTRO da
fileira do dono, como uma segunda banda da própria fileira (a fileira
passa a ter 230 px: 115 de máquina + 115 de FX). É geometricamente
equivalente à primária (mesmo cursor, mesma altura total), mas muda o
conceito de "fileira" (a `row` area do dono passaria a ter 230 px de
altura, e o focus bar 230 px — o que conflita com `focus_*` 4x115 e com
o teste `the_rows_focus_areas`). NÃO recomendada: manter fileira e
faixa como bandas separadas, e a `row` area do dono continua 115 px
(§10.3).

### 10.2 Geometria da faixa dedicada (medida das versões atuais + da faixa do topo)

- **Tamanho: 592 x 115** (x 16..608, y = pé da fileira do dono). Mesma
  altura da faixa do topo (§4.2) — reutiliza os MESMOS `bg_*` de 115
  (uma única geometria de seção de efeito para as duas faixas).
- **Seções (4, sem Master): PCF, DELAY, DIST, COMP** — na mesma ordem
  da faixa do topo, com os MESMOS locais internos do §4.3 (PCF/Delay/
  Dist/Comp sem reflow; DIST com knobs em y48). Larguras iguais às do
  topo: 82 cada = 328.
- **O restante da largura (592 − 328 = 264 px) é a placa de rótulo do
  dono** (§10.3): um `bg` novo, sem controles, em x16 com 264 px de
  largura, carregando "FX — <DONO>" grande + a nota de roteamento
  ("→ MASTER"). Posições-x (origem da faixa = `y0`):
  label (16, y0) 264x115; pcf (280, y0) 82x115; delay (362, y0);
  dist (444, y0); comp (526, y0) — o comp termina em 608, na madeira,
  igual ao comp da faixa do topo.
  - Por que o rótulo fica com TODO o resto em vez de esticar as
    seções: esticar as seções exigiria variantes mais largas de
    `bg_pcf`/`bg_delay`/etc. (faders com pitch maior, knobs mais
    afastados) — duas geometrias de efeito para manter. Com o rótulo
    largo, **uma só geometria de efeito serve às duas faixas** e o
    `layout()` pode compartilhar UM helper (`fx_sections(b, x0, y0)`)
    entre a faixa do topo e as faixas dedicadas. A alternativa (seções
    esticadas, rótulo estreito ~118 px) fica registrada para o
    implementador decidir na revisão visual — mas ela cria a segunda
    geometria, e o custo deve ser pesado antes.
  - O rótulo largo (264 px) parece muito, mas é uma faceplate de rack
    com o nome da unidade — o mockup da faixa do topo tem painéis com
    títulos grandes; e a indicação clara do dono é requisito explícito
    do briefing ("indicação clara de a qual instrumento ele pertence").
- **Controles por faixa (iguais aos do Master, §3.3):** PCF 10 (on,
  meter, pattern, up, down, mode, freq, q, amt, dec faders); Delay 8
  (on, meter, steps, up, down, triplet, pan, feedback); Dist 4 (on,
  meter, amount, shape); Comp 13 (on, meter, gr1..9, ratio, threshold).
  **Total por rack dedicado: 35 controles.** Nenhum controle novo é
  inventado (nem bypass geral do rack — cada efeito tem seu próprio
  `on`; se o Elton quiser um bypass do rack inteiro, é um controle
  novo e precisa de decisão).
- **Ordem do sinal dentro do rack (recomendação):** PCF → Delay →
  Dist → Comp (a ordem esquerda→direita da faixa). Justificativa: é a
  ordem já existente no sampler (own_pcf → own_delay, `bus.rs:170-176`)
  estendida com Dist→Comp depois — e, critically, **nunca reordenar
  own_pcf→own_delay do sampler** (mudar a ordem mudaria o som de
  músicas que já usam o S·PCF/S·DLY). A ordem é decisão de DSP do
  task de implementação; qualquer ordem é defensável, mas tem que ser
  UMA, documentada em `docs/` e igual para todos os donos.

### 10.3 Como a UI distingue os racks (rótulo, add/remove, contagens, foco)

- **Rótulo do dono (bg, não controle):** a placa de 264 px (§10.2)
  com o texto "FX — <DONO>" + chip colorido do dono (a cor da máquina:
  prata 303 / preto 808 / cinza 909 / escuro sampler). Nomes:
  "FX — TB-303 1", "FX — TB-303 2", "FX — TR-808", "FX — TR-909",
  "FX — 3-M4T1C"; módulos extras: "FX — 808 A" / "FX — 808 B" (o nome
  de exibição do módulo vem do menu do rack — a nomeação exata é
  decisão da task de implementação; o que importa é que 808 A e 808 B
  têm rótulos DIFERENTES). A placa também carrega a seta "→ MASTER"
  (o roteamento é parte da identidade do rack).
- **Add/remove:** no menu do rack (T9.2, planejado: add/remove/reorder
  de instrumentos — `memory/t9-rack.md`, T9.2). Proposta: submenu por
  instrumento, "FX dedicado" (toggle) — adicionar cria o rack com os
  defaults do Master; remover descarta as configurações (pedir
  confirmação — não há undo no app; o padrão de confirmação existente
  é o prompt de unsaved-changes; o implementador verifica o mecanismo).
  NÃO criar botão "+FX" dentro da pattern section ou da placa da
  máquina (seria um controle novo dentro de uma seção existente, com
  geometria e testes próprios). A lista de racks vive na sessão
  (`App`, junto a `App.modules` — ver §10.5) e é invalidada/regenerada
  junto com a tabela da skin (§10.6).
- **Nomes de seção e ids dos controles:** seções
  `fx_<dono>_pcf`, `fx_<dono>_delay`, `fx_<dono>_dist`,
  `fx_<dono>_comp`, onde `<dono>` é `tb303_1`, `tb303_2`, `tr808`,
  `tr909`, `ondamoler` (fixos) ou `mod_<id>` (módulos, o `id: u32` do
  `ModuleSpec`). Controles com os MESMOS nomes do Master
  (`freq/q/amt/dec`, `steps/triplet/pan/feedback`, `amount/shape`,
  `ratio/threshold`, `on`, `meter`, `pattern`, `gr1..9`) — ex.:
  `fx_tr808_pcf.freq`. Motivo: o modelo casa por `(seção, nome)`
  (como `s3m_pcf`/`s3m_delay` hoje); nomes iguais = os mesmos braços
  de código com o dono como parâmetro. O `classic.rs` filtra os ids
  `s3m_*` como "modern-only" — o filtro precisa ganhar os prefixos
  `fx_*` (o Classic não tem racks dedicados).
- **Contagens (dependem dos racks presentes — é o ponto central):**
  - Controles totais: **423 + 35n** (n = nº de racks dedicados).
    Por rack: PCF 10 + Delay 8 + Dist 4 + Comp 13 = 35.
    (Kinds por rack: faders +4, knobs +6 (delay 2, dist 2, comp 2),
    vswitches +2, displays +2, toggles +4, meters +4 (incl. 9 GR),
    repeats +4.)
  - Switches (teste do modelo): **12 + 2n** (base 12 pós-Task 2;
    +`mode` e +`triplet` por rack).
  - `layout_has_every_control` (423 fixo) **deixa de poder afirmar um
    número fixo**: vira "423 no caso-base (n=0) + 35 por rack",
    verificado contra uma tabela GERADA com uma lista de racks de
    teste (o gerador aceita a lista como parâmetro, §10.6). O TSV
    commitado continua sendo o caso-base (n=0) — racks em runtime
    nunca tocam o arquivo commitado.
- **Fileiras de foco: NÃO mudam.** O rack dedicado NÃO é uma fileira
  de foco (não tem banco de patterns nem editor de passos): o foco
  continua 5 fileiras, `controller.rs:165` continua `rem_euclid(5)`,
  `keys.rs:142-143` (Up/Down) intocado. A banda da faixa NÃO pertence
  a nenhuma `row` area: `row_at()` retorna `None` nela (o teste
  `the_rows_focus_areas` ganha asserções: um ponto na banda da faixa
  → `None`). Alternativa registrada (não recomendada): estender a
  `row` area do dono para cobrir a faixa (o clique na faixa daria
  foco ao dono) — custaria uma segunda linha `row` com o mesmo
  `row=N` por dono (o `Layout.rows` passaria a ter >5 entradas e o
  teste `backgrounds_match_the_art_generator` enumeraria fileiras de
  outro jeito). A primária (banda sem `row`) é mais simples e os
  controles da faixa funcionam sem foco (o controller resolve o
  controle pelo ponto, não pelo foco — como os controles do mixer
  hoje, que ficam fora da `row` area x16..526? Não — o mixer ESTÁ
  dentro de x16..526. Correção: os controles da faixa são atingidos
  pelo hit-test de controles (`Layout.controls`), que independe de
  `row_at`; o foco só importa para o teclado/editor. Mesmo assim,
  registrar no teste que clicar na faixa não muda o foco.)

### 10.4 O precedente no engine: o sampler já tem FX próprios (o molde)

- **O molde existe e funciona:** `SamplerBusSettings.own_pcf` /
  `own_delay` (`crates/orb-engine/src/studio/bus.rs:11-73`) +
  `OwnPcf` / `OwnDelay` (`crates/orb-engine/src/studio/s3m_fx.rs`)
  + `Bus::route` (`bus.rs:170-176`: own inserts ANTES do roteamento
  compartilhado). O sampler é a prova de que "FX por instrumento"
  funciona no engine sem tocar o DSP compartilhado.
- **O que falta para os outros instrumentos (e para Dist/Comp):**
  1. `OwnDist` / `OwnComp`: não existem como FX próprios. O mais
     direto é reutilizar as structs do engine (`dist::Distortion`,
     `comp::Compressor` — o `Bus` do sampler JÁ as instancia como
     mirrors por lado: `bus.rs:132-149`, `[Distortion; 2]` /
     `[Compressor; 2]`). Ou seja: o "OwnDist/OwnComp" pode ser um
     espelho por lado igual ao do sampler, não DSP novo. Registrar.
  2. Um **bus por instrumento** para 303/808/909: hoje eles renderizam
     no loop de canais do frame com os inserts COMPARTILHADOS (mirror);
     não há um `Bus` por máquina como o do sampler. O rack dedicado
     precisa de estado de insert por dono (o `OwnPcf`/`OwnDelay` têm
     estado: `lp/bp/env`, `buf/write/dstate`) guardado por dono no
     frame (ou no `Frame.modules` para módulos + um mapa para os
     fixos). É o trabalho de engine do §10.7.
  3. **Settings por dono:** um `DedicatedFxSettings` (4 blocos:
     pcf/delay/dist/comp, cada um com os mesmos campos de
     `OwnPcfSettings`/`OwnDelaySettings` + dist/comp) por dono, dentro
     de `studio::Settings` (serde `#[serde(default)]` — projetos
     antigos carregam sem rack) e validado por `sanitize()` (como
     `SamplerBusSettings::sanitize`, `bus.rs:99-113`). O wire carrega
     `Settings` como JSON (o campo novo vai para o fim, como
     `modules` — `rack.rs:22-27`), então web/player herdam de graça
     (verificar na web, não redesenhar).
  4. **O sampler é um caso especial:** o rack dedicado DO SAMPLER é
     `own_pcf` + `own_delay` (já existem) + `own_dist` + `own_comp`
     (novos). Consequência de sequenciamento: as placas Task 2
     (`s3m_pcf`/`s3m_delay`, §5.2) SÃO o embrião do rack dedicado do
     sampler — hoje dentro da fileira, no passo do rack dedicado elas
     se MUDAM para a faixa abaixo da fileira (ids `s3m_pcf.*` /
     `s3m_delay.*` NÃO mudam — só a origem; as seções continuam
     `s3m_pcf`/`s3m_delay`) e ganham as seções `s3m_dist`/`s3m_comp`.
     Alternativa: a Task 2 já ir direto para a faixa — NÃO: a Task 2
     está decidida in-row; o rack dedicado é outro passo. Registrar a
     dupla-mudança como custo aceito.
  5. **Os botões de roteamento do mixer** (DIST/PCF/COMP por canal,
     `model.rs:1075-...`, `pcf_id`/`comp_id`): com rack dedicado, o
     canal continua roteando para os inserts COMPARTILHADOS (Master)
     normalmente; o rack dedicado é uma etapa em série ANTES, ligada
     pelos seus próprios `on` por efeito. Recomendação (i). Alternativa
     (ii): com rack dedicado presente, os botões do canal passam a
     endereçar os inserts do rack dedicado — muda a semântica de um
     controle existente. É um `Decide` para o Elton; a primária (i) é
     a que não muda semântica.
  6. **O delay compartilhado vs. o delay dedicado:** separados, como
     hoje (`own_delay` ≠ delay compartilhado; o knob `mixerN.delay` é
     send para o compartilhado). Nada muda.
  7. **Bit-exactness:** sem rack dedicado salvo, o instrumento usa o
     Master — o caminho de sinal é byte-idêntico ao de hoje POR
     CONSTRUÇÃO (nenhum insert novo no caminho). O `corpus_golden`
     prova (nenhum projeto do corpus tem rack dedicado).

### 10.5 Persistência (.rbse) — onde salvar os racks dedicados

- **Formato atual** (`crates/rbs/src/lib.rs:962-1095`): `RACK` v1 =
  `u16` versão + `u8` count + por entrada `u8` kind + `u32` id (+ kit
  ref de 257 bytes SÓ para drums). `RackEntry { kind, id, kit }`;
  `RackKind` bytes 0..7. `Song::parse` guarda chunk que falha no parse
  como `Unknown` (não falha a música; um fork novo sobrevive ao save
  de um fork velho byte a byte — `lib.rs:1018-1023`, `t9-rack.md`).
  `Rack::parse` é ESTRITO: trailing bytes = erro (vira `Unknown`).
- **Proposta: chunk novo `RFXD` (v1), DEPOIS do `RACK`** (ao lado de
  `RKIT`/`RACK`, que o `Song::build` emite em `lib.rs:1350-1353`).
  Por que chunk novo e não estender o `RACK`: estender a entrada do
  `RACK` com payload variável de FX quebraria o parse estrito (e
  misturaria "quais módulos existem" com "como soam os FX deles").
  Corpo (proposta — os bytes exatos são da task de implementação):
  `u16` versão=1 + `u8` count + por rack: `u8` owner_kind (0=tb303_1,
  1=tb303_2, 2=tr808, 3=tr909, 4=sampler, 5=módulo por id) + `u32` id
  (só usado quando kind=5; 0 nos fixos) + 4 blocos de efeito, cada um
  com `enabled: u8` + parâmetros como `u8`/`u16` nas mesmas escalas do
  protocolo (faders 0..1000 → `u16`; knobs 0..1000 → `u16`; steps 1..16
  `u8`; pattern 1..25 `u8`; mode/triplet `u8`). Não inventar escala
  nova: reutilizar as do `rbs`/`model` (`knob_send`/`fader_send`).
- **Regras:** sem chunk `RFXD` → nenhum rack dedicado (o default).
  Chunk presente mas dono desconhecido (módulo removido) → ignorar
  SÓ esse rack (não falhar a música — espelhar a regra do `RACK`).
  Chunk com versão desconhecida → `Unknown` (a música abre, o rack
  sobrevive ao save). `document::compose` (`document.rs`, WIP na
  sessão-pai — coordenar, não tocar) escreve o chunk SÓ quando há
  rack dedicado (música sem rack continua sem o chunk — byte-limpa
  da extensão, como o `RACK` hoje).
- **Compat com o original:** mesma assunção do `RACK` (o original
  ignora chunk desconhecido em nível RB40 — NÃO provada; ver §9.12).
  Se a assunção cair, o fallback é o mesmo do `RACK` (espaço `USRI`,
  ROADMAP 5.2). O `RFXD` não piora o risco: é mais um chunk no mesmo
  mecanismo.
- **Engine/persistência no `rbs`:** `rbs::Rack` ↔ `engine::rack`
  (`ModuleSpec::to_rbs`, `rack.rs:120-...`) é o molde: um
  `rbs::DedicatedFx` + `engine::DedicatedFxSpec` + conversão, com
  testes de round-trip (salvar com rack → recarregar dá o mesmo rack;
  abrir pelo caminho sem chunk → nenhum rack; exportar `.rbs` padrão
  → sem o chunk — os mesmos 3 testes do `.rbse` em `t9-rack.md`).

### 10.6 A consequência arquitetural: altura dinâmica e tabela gerada em runtime

Esta é a parte que o implementador precisa entender ANTES de desenhar
o Passo 1 (§8): **o `layout.tsv` commitado e o `PANEL_H` const só
exprimem geometria FIXA**. Com racks dedicados:

1. `orb-ui-art/src/layout.rs::layout(parts)` ganha um parâmetro — a
   lista de racks (donos, na ordem das fileiras) — e vira cursor de Y
   (§10.1). Sem racks, o resultado É o layout de §§4–5 (o caso-base,
   commitado). `PANEL_H` (art) vira a altura do CASO-BASE (740); a
   altura viva é `740 + 115n` e sai da linha `panel` da tabela gerada.
2. O app NÃO pode continuar com `LAYOUT_TSV` `include_str!` + `modern()`
   `OnceLock` (`skin/svg.rs:378-...`) para a tabela viva: a skin
   moderna precisa ser **(re)construída em runtime** a partir de uma
   tabela gerada (`SvgSkin::new(tabela_gerada, PartSet::embedded())` —
   `orb-ui-art` JÁ é dependência normal de `orb-ui`
   (`crates/orb-ui/Cargo.toml:122`: `orb-ui-art = { path =
   "../orb-ui-art" }`), então o gerador pode rodar dentro do app; o
   `Layout.size` já vem da linha `panel` (`skin/mod.rs:57-82`), e o
   `View::fit_size` já aceita qualquer tamanho — o caminho de
   renderização NÃO muda, só a origem da tabela).
   O cache `OnceLock` vira um cache invalidado quando a lista de racks
   muda (add/remove / open / new). O TSV commitado continua existindo
   como caso-base e como fixture dos testes.
3. Tudo que lê `PANEL_H` direto (`app.rs:49` `View::fit`,
   `main.rs:111`, `embed.rs:250,272-275`, `editor.rs:54-55`) precisa
   ler a altura VIVA (`app.skin().layout().size.y`) em vez do const —
   ou o plugin/janela inicial nasce com a altura errada quando há
   racks. `MIN_WINDOW` não muda (editores). Os testes do §7.3 passam
   a usar a altura-base 740 (caso n=0) + um caso com racks.
4. `controls_are_inside_the_panel` (`art.rs:83`) passa a receber a
   lista de racks (o `PANEL_H` do teste é o da tabela gerada, não o
   const). `committed_assets_match_the_generator` continua no
   caso-base.
5. `TR808_ORIGIN` / `TR909_ORIGIN` deixam de poder ser consts (as
   origens dependem dos racks acima delas) — viram funções do layout
   gerado ou valores do caso-base com o teste parametrizado (§7.1).
6. **Não fazer isso no Passo 1** se o §10 for depois: o Passo 1 mantém
   a aritmética `165+115r` e o §10 refatora para cursor + tabela em
   runtime. Se o §10 for JUNTO, o Passo 1 já nasce com cursor (e o
   caso-base é só `n=0`). Decidir no Passo 0.4.

### 10.7 Ordem do trabalho do adendo (depois de §§1–9, salvo decisão contrária)

1. **Decide (Elton):** roteamento dos botões do mixer com rack presente
   (§10.4 item 5: primária (i) — botões continuam no Master) + nome de
   exibição dos módulos ("808 A") + a ordem PCF→Delay→Dist→Comp (§10.2).
   Sem isso, o engine não pode ser escrito.
2. **Engine:** `DedicatedFxSettings` + `OwnDist`/`OwnComp` (espelhos,
   §10.4) + estado por dono no frame + aplicação na ordem §10.2 +
   `sanitize()` + testes (round-trip de settings; som bit-idêntico sem
   rack; rack do sampler soa igual ao S·PCF/S·DLY atual).
3. **`rbs` + `document`:** chunk `RFXD` (parse/build/round-trip) +
   `compose` escrevendo-o só quando há rack + testes do §10.5
   (coordenar com a sessão-pai: `document.rs`/`menu.rs` são WIP dela).
4. **UI — menu:** add/remove por instrumento (submenu do rack) +
   `App` guardando a lista de racks + invalidação da skin.
5. **UI — layout dinâmico:** `layout()` com parâmetro de racks + cursor
   de Y (§10.6) + `fx_sections()` compartilhado topo/dedicado + placa
   de rótulo (`bg_fx_label`, 264x115) + `modern()` em runtime com
   cache invalidável + `PANEL_H` vivo nos call sites do §10.6 item 3.
6. **UI — modelo:** braços por dono em `Panel::new` (defaults = os do
   Master: faders PCF 500? — NÃO: os defaults do PCF master são
   `fader_send` dos valores da música; para racks dedicados os defaults
   são os da Task 2 para o sampler e os do Master para os outros —
   registrar na task), `set_fader`/`set_knob`/`set_switch` por dono
   (emitir Studio Edit, como s3m), `switch_position` (o caso `pcf.mode`
   precisa cobrir `fx_*_pcf.mode` — estender o `if` de
   `behavior.rs:113-119`).
7. **Testes:** `layout_has_every_control` parametrizado (423+35n);
   switches 12+2n; focus areas com banda de faixa → `None`;
   `backgrounds_match...` com racks; `the_classic_skin_has_the_modern_controls`
   com o filtro `fx_*`; `corpus_golden` verde (sem rack = byte-idêntico).
8. **Visual + entrega:** `preview/panel_1x.png` COM um rack dedicado
   (ex.: na 808) + sem rack (caso-base); checklist §6.6; commit
   (`ui: ...` ou `engine,ui: ...` conforme o escopo); `memory/state.md`;
   espelho no Drive.

### 10.8 Nota posterior — interação rack/VSTi (Elton, 03/12/2026 18:12, decisão fechada)

> Adicionar instrumento por botão direito no rack (menu com 303, 808,
> 909, 3-M4T1C, VSTi) + botão + no fim do rack; botão direito no módulo
> abre duplicar, remover, adicionar rack dedicado, recolher, editor de
> pattern, carregar mod/kit. VSTi ocupa slot no rack: largura ajusta ao
> editor do plugin (com limite e rolagem), altura o tamanho necessário,
> recolher na barra do módulo (vale para todos os módulos). Pattern
> editor por plugin via botão direito (notas viram MIDI para o plugin;
> áudio volta ao canal → dedicado → Master). Futuro: OpenRB vira host
> VST3 (VST2 fora); base pronta agora é o slot genérico com MIDI in +
> áudio out; host VST3 fica para a próxima fase.

Interseções com este adendo (registradas, não redesenhadas aqui):

- **O mecanismo de add/remove do rack dedicado (§10.3) passa a ser o
  botão direito no módulo** ("adicionar rack dedicado" no menu de
  contexto), não só o submenu do menu do rack. O toggle continua
  existindo (adicionar = criar com defaults; remover = descartar com
  confirmação); muda só o gesto que o dispara. O botão "+" no fim do
  rack e o menu de botão direito no rack vazio ("adicionar instrumento")
  são o T9.2 (add/remove de instrumentos), não este adendo.
- **O roteamento do VSTi confirma §10.4:** áudio do plugin volta ao
  canal → dedicado → Master. O VSTi é, para fins de FX, um dono como
  outro qualquer (`mod_<id>`, §10.3) — o rack dedicado dele segue a
  mesma geometria (§10.2).
- **Recolher (collapse) na barra do módulo vale para todos os módulos:**
  um módulo recolhido ocupa só a altura da barra (não 115 px). Isso é
  outra dimensão dinâmica do cursor de Y (§10.6): o cursor precisa
  somar a altura de CADA banda (fileira 115, faixa dedicada 115,
  módulo recolhido = altura da barra, VSTi = altura do editor). O §10.6
  já prevê o cursor; o collapse só acrescenta alturas variáveis por
  banda — registrar, não resolver aqui.
- **VSTi com largura variável (ajusta ao editor do plugin, com limite
  e rolagem) é o único ponto que escapa da geometria deste plano:**
  tudo aqui assume largura fixa 624. Um slot VSTi largo demais ou
  rolável horizontalmente é trabalho do T9.2/host (a base agora é o
  slot genérico com MIDI in + áudio out; o host VST3 é a próxima fase,
  fora deste plano). Se um VSTi entrar no rack antes do §10, a faixa
  dedicada dele continua 592x115 (§10.2) — a largura do SLOT não muda
  a largura da FAIXA.
- **Pattern editor por plugin:** fora deste plano (é editor, não FX);
  só se registra que as notas viram MIDI e o áudio volta pelo canal —
  ou seja, o editor não cria caminho de sinal novo.
