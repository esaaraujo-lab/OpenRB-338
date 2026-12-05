# Plano de porte ORB-338X → Reborn 338 — GENERATE, LFO, LEDs, waveform, pitch-audition

- **Fonte:** `~/workspace/src/ORB-338X`, HEAD `a48b117` (fork do OpenRB-338).
- **Destino:** `~/workspace/src/Reborn-338-orb-338x-features`, branch `orb-338x-features`, base `ad31989`
  (OpenRB-338 + rack modular Module 5, flags `rack-modular`/`skin-nova`/`fx-dedicado`/`vst-host`,
  chunks `.rbse` `RACK`/`RPLG`/`RFXD`, skins modern/classic, VST3 host).
- **Natureza:** somente leitura/análise. Nenhum código foi modificado, nenhum commit feito.
- **Escopo (ordem do Elton, 04/12/2026 20:59):** GENERATE, LFO, LEDs de step, waveform clicável,
  ouvir a nota em pitch mode com a música parada.
- **Fora do escopo (mesma ordem):** `.rbsx`, SOLO/MUTE, volumes das baterias, settings unificados,
  Inter/logo (skin). O `GenState` do ORB carrega tudo isso junto (ver §0.3) — portar só o subconjunto.

## 0. Leitura prévia — o que o ORB-338X realmente é

### 0.1 Arquitetura comum (não muda)
Ambos derivam do OpenRB-338: `orb-engine` (frame/seq/tables), `orb-ui` (egui + `Panel` em
`model.rs` + `Link` para o engine/player), `orb-ui-art` (gera `layout.tsv` + `panel.svg` a partir
de `layout.rs`/`parts.rs`), `rbs` (parser do formato `.rbs`, IFF `RB40`). O porte é, em 4 das
5 funções, **UI + `Panel` + `Link`**; o engine só é tocado pelo LFO (caminho `Modulate`) e pela
audition (segundo `Engine` só para renderizar a prévia).

### 0.2 Convenção de nomes
No ORB os dois 303 são `tb303_1`/`tb303_2`, chamados **BAZE 1 / BAZE 2** no menu GENERATE.
IDs de controle: `tb303_N.<nome>` (`cutoff`, `reso`, `envmod`, `decay`, `accent`, `tune`, `wave`,
`key0..key12`, `generate`, `stepled1..16`, `pitch_led`, …). O Reborn usa os mesmos IDs de seção
(`tb303_1`/`tb303_2`) — o porte não renomeia nada.

### 0.3 O que NÃO portar de `rbsx.rs`
`crates/orb-ui/src/rbsx.rs` (fonte) guarda num só `GenState` muito mais que GENERATE/LFO:
`mix_solo`/`mix_mute`, `flip`, `voice_mix`, `kits`, `drum_solo`/`drum_mute`, `step_own`, `sub`,
`limit`, `mixer_fx`, `lanes`, `comp_in_slots`. Tudo isso fica de fora. Portar só:
`scale_keys`, `sel`/`done`/`generated` (GENERATE) e `lfo[2][5]` (rate/amount/mode).

### 0.4 Decisões do Elton que mudam o plano (MEMORY.md, 04/12 20:47 e 21:01)
- **20:47:** as duas fileiras 303 passam a usar o **layout do ORB-338X** (teclado de piano, fileira
  de LFO RATE/SYN/WF/AMT sob cada knob, LEDs EDIT STEP 1-16 + RNDM, DOWN/UP/ACCENT/SLIDE/NOTE,
  WAVEFORM serra/quadrada, TUNE grande). Os 16 botões verdes de step **saem** das 303. Isso reverte
  a decisão das 17:05 (sem piano) só nas 303.
- **21:01:** botões da 303 iguais aos do ORB (planos e claros, EDIT STEP 1-8 verdes e 9-16
  vermelhos, DOWN/UP verdes, ACCENT/SLIDE/NOTE cinza-claros, RNDM branco, PITCH preto + CLEAR),
  sem aspecto 3D brilhante.
- Consequência para este plano: o **RNDM vive no painel, à direita dos LEDs** (posição do ORB),
  não só no editor de step. O briefing original deste plano dizia "GENERATE deve abrir do botão
  RNDM no editor de step" — essa instrução está **superada** pela decisão das 20:47. Proposta:
  RNDM primário no painel (como no ORB); um segundo gatilho no editor de step é opcional e usa o
  mesmo `toggle_generate` (§1.6, item aberto nº 1).
- **Conflito registrado:** `memory/state.md:452-461` (branch `web-303-mockup-fix`) registra a
  decisão oposta — "os 16 botões quadrados verdes do mockup são invenção da IA (o 303 real não
  tem esses botões), e virá-los exigiria trocar o layout". A decisão do Elton das 20:47/21:01 é
  posterior e a reverte para as 303. O agente da 303-fix precisa ser avisado; ver §7.

---

## 1. GENERATE (menu RNDM)

### 1.1 Fonte (ORB-338X, lido)
| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Menu, estado e desenho | `crates/orb-ui/src/generate.rs` (862 linhas) | `ACTIONS` ~42, `MENU_W/H` 143×100 ~46, `ROW_Y/H` ~50, `COL_X/W` ~54, `BOTTOM_X/W` ~57, `SLOT=[1,0,2,3,4]` ~61, `Op::{Random,Alter,Move}` ~101, `Field::{Scale,Key}` ~123, `List` ~131, `synth_of` ~139 (`tb303_1.generate`→0, `tb303_2.generate`→1), `glows` ~149, `options` ~168, `title_case` ~188; `impl App` ~210: `toggle_generate`, `row_done`, `op_selection`, `generated`, `reset_generate`, `press_op`, `press_op_param`, `can_undo`, `undo_generate`, `op_label_rect`, `op_button_rect`, `generate_rect` (menu sob o botão, bordas direitas alinhadas), `field_rect`, `generate_button`, `list_rect`, `press_field`, `choose_item`, `generate_ui` ~491, `generate_menu` ~504, `scroll_list`, `paint_open_list`, `show_list`, `press_list`, `paint_table`/`paint_fields`/`paint_list`/`paint_op_buttons` ~707–862 |
| Escalas e regra de harmonia | `crates/orb-ui/src/scale.rs` (357 linhas) | `SCALES: [(&str,&[u8]); 37]` ~16 (conjunto KORG Gadget), `KEYS: [&str;12]` ~60, `mask` ~65, `key_in` ~73, `ScaleKey` ~79, `ScaleKeys([ScaleKey;2])` ~93, `enabled` ~102, `fits` ~108, `scale_options` ~118, `key_options` ~128, `set_scale` ~137, `set_key` ~153, `clear` ~164, `revalidate` ~170; testes ~194–357 |
| Aleatório | `crates/orb-ui/src/random.rs` (387 linhas) | `PARAMS=[DOWN,UP,ACCENT,SLIDE,NOTE]` ~15, `FLAG_CHANCE=0.25` ~23, `NOTE_CHANCE=0.75` ~24, `Rng(u64)` xorshift64* ~28–74 (`new`, `from_time`, `next_u64`, `unit`, `chance`, `below`), `randomize` ~76, `MOVES=[-2,-1,? ,+1,+2]` ~117, `MOVE_RANDOM=2` ~119, `move_offset` ~122 (`?` = 1+`below(15)`), `rotate` ~134 (anel, nada se perde), `chain` ~143 (Sattolo, um ciclo), `alter` ~156; testes ~193–387 |
| Estado no `App` | `crates/orb-ui/src/app.rs` | `generate_open: Option<usize>` ~193, `generate_list` ~194, `scale_keys: ScaleKeys` ~195, `op_sel: [[[bool;5];2];3]` ~197, `op_done` ~198, `generated: [bool;2]` ~203, `gen_undo`/`gen_redo: [Vec<(u8,[Step303;16])>;2]` ~204–216, `rng: Rng` ~216; init ~303–327 (`Runner::new` p/ LFO, `Rng::from_time`); `generate_ui` chamado ~847; `toggle_generate` no `trigger` ~1138; RNDM com glow verde quando aberto (`btn_rndm_on`) ~1187–1189; teclas da escala acesas (`generate::glows` → sufixo `_scale`) ~1199–1200 |
| Escrita do pattern | `crates/orb-ui/src/model.rs` | `Step303` ~229, `choose_edit_step` ~2085, `pattern_303(k)` ~2090 (16 steps do pattern selecionado), `set_pattern_303(k, steps)` ~2096, `set_pattern_303_at(k, pattern, steps)` ~2102 (troca o array e **emite um evento por campo alterado**, como se cada botão/tecla tivesse sido pressionado — é assim que o engine recebe a mudança; não há gancho no engine para o GENERATE) |
| Persistência (NÃO portar como está) | `crates/orb-ui/src/rbsx.rs` + `menu.rs` | `HEADER="ORB-338X GENERATE 2"`, `EXTENSION="rbsx"`, `GenState` ~46, `encode` ~200 (linhas `baze{n}.scale/key/random/alter/move/*.done/generated`, `baze{n}.{param}.lfo/amount/sync/shape`), `decode` ~340, `App::gen_state` ~722, `App::set_gen_state` ~838; `menu.rs:515,643,657,725,742,862` (carrega na abertura, pergunta "Save as .rbs/.rbsx" quando há estado GENERATE e o arquivo é `.rbs`) |
| Testes de referência | — | `scale.rs` testes de `fits`/`revalidate` (BAZE 2 só recebe o que cabe em BAZE 1), `random.rs` testes de distribuição, `rbsx.rs` testes de round-trip ~995–1183 |

### 1.2 Como funciona (comportamento exato)
1. **Abertura:** clique no botão `tb303_N.generate` (trigger, parte `btn_rndm_rest`, 29×15)
   → `App::toggle_generate(k)` abre/fecha o menu daquele synth; um menu por vez
   (`generate_open: Option<usize>`). Com o menu aberto o botão usa a parte `btn_rndm_on` (glow verde).
2. **Linha 0 — SCALE AND KEY:** dois campos (`scale`, `key`). Clicar abre uma lista rolável
   (5 linhas visíveis × 14 px, slider próprio, `List{synth, field, scroll, grab}`).
   A lista de escalas tem as **37 escalas** de `SCALES` (KORG Gadget: CHROMATIC, IONIAN…,
   RAGA 1–3, ARABIC, SPANISH, GYPSY, BASS LINE, WHOLETONE, MINOR/MAJOR 3RD, FOURTH, FIFTH,
   OCTAVE, MAJOR, MINOR). A de keys tem as 12 notas.
3. **Regra de harmonia (segundo synth):** `ScaleKeys::fits` — BAZE 2 só pode escolher escala+key
   cuja máscara de 12 bits seja **subconjunto** da de BAZE 1 (`mask & !primary == 0`).
   `enabled(1)` é falso até BAZE 1 ter escala+key; `revalidate` limpa a escolha de BAZE 2 quando
   BAZE 1 muda e ela deixa de caber; `reset_generate(0)` também derruba o `done` de BAZE 2.
   Efeito visual: as teclas `key0..key12` cuja nota está na escala acendem em ciano claro
   (`glows` + parte `*_scale`, sem glow).
4. **Linhas 1–3 — GENERATE / ALTER / SHIFT:** cada linha tem 5 botões à esquerda (ordem visual
   dada por `SLOT=[1,0,2,3,4]`, i.e. UP, DOWN, ACCENT, SLIDE, NOTE) e o nome da ação à direita.
   - **GENERATE** (`press_op`, `Op::Random`): exige escala+key (`op_usable`); `randomize` reescreve
     só os campos ligados: DOWN/UP com chance 25% cada e nunca os dois no mesmo step; ACCENT/SLIDE
     25%; NOTE sorteia nota da máscara da escala e vira rest com 25% (`NOTE_CHANCE=0.75`).
     Marca `generated[k]=true`, o que destrava ALTER e SHIFT.
   - **ALTER** (`Op::Alter`): exige `generated`; `alter` move os campos ligados juntos ao longo
     de uma cadeia aleatória única (`chain`, Sattolo — nenhum step fica com os próprios valores);
     os demais campos ficam; UP/DOWN nunca se sobrepõem no destino.
   - **SHIFT** (`Op::Move`): exige `generated`; botões mutuamente exclusivos; `rotate` desloca o
     pattern inteiro em −2/−1/aleatório(1–15)/+1/+2, em anel.
   - Cada ação é um passo de UNDO: `gen_undo[k].push((pattern, before))`, teto `UNDO_DEPTH`,
     limpa `gen_redo`. Se nada mudou, não empilha.
5. **Linha 4 — RESET / UNDO / REDO:** `reset_generate` limpa escala/key, seleções, `done` e
   `generated` (o pattern e o UNDO ficam); `undo_generate(k, redo)` troca `gen_undo`/`gen_redo`
   via `set_pattern_303_at` (vale para pattern não selecionado também). Nome da ação fica verde
   quando `op_done` (`row_done`).
6. **Renderização:** overlay egui desenhado por `generate_ui`/`generate_menu` todo frame quando
   `generate_open` é `Some(k)`; retângulo ancorado no botão RNDM (`generate_rect`: sob o botão,
   bordas direitas alinhadas, 143×100 px de painel); `Esc` fecha a lista, depois o menu; qualquer
   mudança de estado marca `doc.modified=true` (em `generate_ui`, comparando `gen_state()`).
   O menu **não** é um controle de `layout.tsv` — é geometria calculada em código.
7. **Engine:** nenhum. O GENERATE só manipula `[Step303; 16]` no `Panel` e reutiliza
   `set_pattern_303[_at]`; o engine recebe os eventos normais de campo de step.

### 1.3 Destino (Reborn)
| Peça | Arquivo de destino | Ação |
|---|---|---|
| `scale.rs` | `crates/orb-ui/src/scale.rs` (**novo**) | Copiar quase verbatim (37 escalas + `ScaleKeys` + `fits`/`revalidate` + testes). Renomear BAZE→303 1/2 só nos comentários se preferir; manter os nomes das escalas em inglês (são os do KORG). |
| `random.rs` | `crates/orb-ui/src/random.rs` (**novo**) | Copiar verbatim (`Rng`, `randomize`, `rotate`, `chain`, `alter`, `MOVES`) + testes. Verificar se já existe um `Rng` no Reborn (grep não achou — confirmar antes de criar; se existir, reutilizar). |
| `generate.rs` | `crates/orb-ui/src/generate.rs` (**novo**) | Copiar e adaptar: constantes de geometria, `Op`/`Field`/`List`, `synth_of`, `glows`, `toggle_generate`, `press_op[_param]`, `reset_generate`, `undo_generate`, `*_rect`, `generate_ui`/`generate_menu`, `paint_*`. Trocar `rbsx` por `RGEN` (§1.5). |
| Estado no `App` | `crates/orb-ui/src/app.rs` | Adicionar os campos de `app.rs` do ORB (~192–216): `generate_open/list`, `scale_keys`, `op_sel/op_done`, `generated`, `gen_undo/gen_redo`, `rng`. Chamar `generate_ui` no frame (posição equivalente à linha ~847 do ORB) e `toggle_generate` no ramo `trigger` (equivalente a ~1138), glow `btn_rndm_on` (~1187) e `glows` nas teclas (~1199). |
| Escrita do pattern | `crates/orb-ui/src/model.rs` | Adicionar `pattern_303(k)`, `set_pattern_303(k, steps)`, `set_pattern_303_at(k, pattern, steps)` (equivalentes a ORB ~2090–2102). O Reborn já tem `synth[k].patterns: Vec<[Step303;16]>` (32 patterns) e `Step303` (~204) e emite `Event::Step303` por campo em `press_303` (~1484) — o `_at` deve emitir os mesmos eventos de diff para o `Link` mandar `Command::StepField` (o `Link::set_pattern` em `link.rs:701` já existe para o pattern editor; confirmar o caminho de eventos antes de implementar). |
| Botão RNDM | painel 303 + `assets/ui/layout.tsv` (via `crates/orb-ui-art/src/layout.rs`) | **Posição primária: no painel, à direita dos LEDs**, como no ORB (`layout.tsv` do ORB: `tb303_1.generate` 29×15 em (411.5,112); `tb303_2.generate` em (411.5,227); `orb-ui-art/src/layout.rs::rndm_303()`). No Reborn atual não existe: o painel 303 tem `edit_step` display + `back`/`step` em `layout.tsv:225–227` e `275–277`. A geometria exata depende do redesenho da 303 (§7) — ver §1.6. Parte `btn_rndm_rest`/`btn_rndm_on` nova em `orb-ui-art/src/parts.rs` (botão branco, plano, decisão 21:01). |
| Menu | — (código) | Overlay egui, sem linha em `layout.tsv`. Funciona igual no standalone e no web (verificar `orb-web`: o menu usa só `egui::Context`/retângulos — sem dependência de desktop). |

### 1.4 O que adaptar (não copiar cego)
- **Nomes:** nada muda nos IDs (`tb303_N.generate`); só comentários BAZE→303 se desejado.
- **Persistência:** trocar `rbsx.rs` por `RGEN` (§1.5). `gen_state()`/`set_gen_state()` do ORB
  leem/escrevem também `mix_solo/mute`, `flip`, `kits` etc. — **não** trazer esses campos.
- **UNDO:** `gen_undo`/`gen_redo` são só de sessão (o ORB os zera em `set_gen_state`, ~838).
  Não persistir. O `undo.rs` geral do Reborn (Edit menu) não é usado aqui.
- **RNG seed:** o ORB semeia com o relógio (`Rng::from_time`); manter. `set_random_seed` existe
  só para testes.
- **Teclas da escala:** o Reborn já tem `key0..key12` + LEDs no painel; o sufixo `_scale` exige
  partes `key_*_scale` novas em `parts.rs` (ciano claro, sem glow) — ou reutilizar a cor do
  mockup-fix se ele já tiver tecla acesa. Coordenar (§7).

### 1.5 Persistência — proposta `RGEN` (sem `.rbsx`)
- **Novo chunk `RGEN` v1** em `crates/rbs/src/lib.rs`, no mesmo padrão dos chunks fork
  (`RKIT` ~922, `RACK` ~962–1262, `RFXD` ~1262–1320): tag de 4 bytes, corpo little-endian,
  `u16` de versão no início, chunk direto sob `RB40` (o ReBirth original ignora chunk
  desconhecido nesse nível — mesma premissa já assumida para `RACK`/`RFXD`, registrada em
  `rbs/src/lib.rs:862–874`; song sem o chunk carrega com defaults e reescreve sem mudança).
- **Corpo: reutilizar o formato de linhas do `rbsx::encode`** restrito ao subconjunto:
  `baze{n}.scale`, `baze{n}.key`, `baze{n}.random|alter|move` (lista de botões ligados),
  `baze{n}.{random|alter|move}.done`, `baze{n}.generated`,
  `baze{n}.{cutoff|reso|envmod|decay|accent}.lfo|amount|sync|shape` (estes últimos são do LFO,
  §2.5, mas vivem no mesmo chunk). Texto puro, como no ORB — depurável e reaproveita
  `decode` quase verbatim. Alternativa binária descartada: o ganho não compensa perder o
  reuso do parser.
- **Modelo:** `Song.rgen: Option<Rgen>` em `rbs/src/lib.rs` (~1340–1360, junto a
  `rkit`/`rack`/`rfxd`); `Rgen{scale_keys, sel, done, generated, lfo}` com `parse`/`build`.
- **Carga/salvamento:** `crates/orb-ui/src/document.rs` + `menu.rs` (equivalentes a ORB
  `menu.rs:515,742,862`): ao abrir, `set_gen_state` aplica escala/key, seleções, `generated`
  e LFO; ao salvar, `gen_state` coleta do `App`/`Panel`. Sem prompt de formato (não há `.rbsx`).
- **LFO e song-mode:** no ORB, `gen_state()` lê RATE/AMOUNT do início da song quando há
  track de song-mode para o controlador fork (`frame::LFO + 10k+2p+w`). Na v1 do Reborn o
  `RGEN` é a fonte da verdade; tracks de song-mode para RATE/AMOUNT só existirão se o
  controlador fork for criado (§2.4) — decidir na implementação do LFO, não aqui.

### 1.6 Onde vive o botão RNDM no nosso layout (resposta direta)
- **Primário — painel da 303, à direita da fileira de LEDs**, exatamente como no ORB
  (`stepled1..16` em duas fileiras de 8 + `generate` à direita, `layout.tsv` ORB ~113–129).
  É o que a decisão do Elton das 20:47/21:01 determina (layout ORB nas 303, RNDM branco).
- **Secundário (opcional, a confirmar com o parent/Elton):** um botão RNDM na linha superior
  da janela do editor de step (`crates/orb-ui/src/pattern_editor.rs::window_ui` ~660 — a
  linha que já tem bank/pattern number/Copy/Paste/Clear/Length/Shuffle), chamando o mesmo
  `toggle_generate(k)`. Justificativa: o editor de step é onde o pattern é editado de fato e
  o menu precisa de espaço — mas duplicar o gatilho antes de o painel existir confunde;
  **recomendação: só o painel na v1**.
- **Bloqueio:** a geometria do painel 303 está com o agente da `web-303-mockup-fix` (§7).
  A lógica do GENERATE (arquivos novos + `App` + `model`) pode pousar antes, com o menu
  ancorado provisoriamente num retângulo calculado a partir do `edit_step` display atual;
  o botão físico e a âncora final entram no rebase pós-merge.

### 1.7 Testes (GENERATE)
- Portar os testes de `scale.rs` (fits/revalidate, BAZE 2), `random.rs` (randomize/rotate/alter/
  chain, inclusive "UP e DOWN nunca no mesmo step") e `rbsx.rs` (round-trip) adaptado para
  `RGEN` (`crates/rbs/src/lib.rs` + `crates/orb-ui/src/generate.rs`).
- Teste de integração: abrir menu, escolher escala+key, GENERATE com seed fixo
  (`set_random_seed`), conferir que todas as notas estão na máscara e que ALTER/SHIFT ficam
  travados antes do primeiro GENERATE; UNDO/REDO restauram os steps byte a byte.

---

## 2. LFO (um por knob: CUTOFF, RESO, ENV MOD, DECAY, ACCENT)

### 2.1 Fonte (ORB-338X, lido)
| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Lógica + UI | `crates/orb-ui/src/lfo.rs` (621 linhas) | `FREE_MIN_HZ=0.05`, `FREE_MAX_HZ=20.0` ~27, `SYNC_BEATS=[16,8,4,2,1,0.5,0.25,0.125]` ~31, `TICKS_PER_BEAT=192.0` ~33, `RATE_DEFAULT=64`, `AMOUNT_DEFAULT=0` ~37, `PARAMS=[cutoff,reso,envmod,decay,accent]` ~41, `synth_of_section` ~44, `target_of` ~54, `ids(synth,param)` ~64 → `[tb303_N.{p}, tb303_N.{p}_lfo, tb303_N.{p}_amt, tb303_N.{p}_lfo_mode]`, `knob_default` ~75, `Shape::{Sine,SampleHold}` ~91, `Mode{sync,shape}` ~100, `MIN_JUMP=0.6` ~107, `GLIDES=[(1,0.7),(2,0.2),(3,0.1)]` ~110, `MAX_GLIDE=3` ~112, `glide` ~115, `peak` ~127, `free_hz` ~137 (log), `sync_beats` ~142, `modulate(base,amount,v)` ~149 (`base + amount*127*v`, clamp 0..=127), `Runner` ~158 (`cycles`, `held`, `held_cycle/len`, `rng`, `base/sent/drawn/touched`), `Runner::advance` ~198, `Runner::value` ~213 (seno `sin(TAU*phase)`; S&H = glide cossenoidal entre picos aleatórios), `impl App` ~248: `lfo_mode`, `press_lfo_mode`, `lfo_base/sent`, `lfo_reset_knobs`, `lfo_knob_moved`, `lfo_around`, `lfo_pause`, `lfo_arc`, `lfo_mode_control`, `lfo_step`, `lfo_step_hidden`, `lfo_step_one`; testes no fim do arquivo |
| Estado no `App` | `crates/orb-ui/src/app.rs` | `lfo_mode: [[Mode;5];2]` ~215, `lfo_run: [[Runner;5];2]` ~216, `lfo_time: Option<f64>` ~217, `lfo_stamp: Option<Instant>` ~218; init ~315 (`Runner::new(11+10k+p)`); `lfo_step_hidden` ~450, `lfo_step` ~890; ramo `"lfomode"` ~1078, `"lfoknob"` ~1075; `lfo_knob_moved` após `knob()` ~885; arco no desenho do knob ~1409 (`lfo_arc(&c.id).unwrap_or(p)`) |
| Layout | `assets/ui/layout.tsv` ~94–112; `crates/orb-ui-art/src/layout.rs::tb303` ~337–362, `lfo_knobs_303`, `LFO_DX_303`, `LFO_KNOB_CY_303=46.0`, `LFO_LABEL_Y_303=37.3`, `LFO_MODE_Y_303`; `parts.rs::lfo_modes` ~452–540 (`lfo_mode_{sync}{hold}`, 4 variantes, 24×11), `tb303_bg` ~1411–1470 (rótulos RATE/SYN/WF/AMT); `cuts.rs::tb303` LFO ~74+3j | RATE 12×12 à esquerda, AMOUNT 12×12 à direita, botões de modo 23–24×11 entre eles, tudo sob o knob grande, rótulos RATE/SYN/WF/AMT acima |
| Engine (só guarda RATE/AMOUNT) | `crates/orb-engine/src/frame/mod.rs` | `MixerParams.lfo: [[[u8;2];5];2]` ~588–590 ("The panel reads them; nothing is heard of them here"), `LFO: u8 = 29` ~691–695 (`LFO + 10k + 2p + w`), `LFO_END`, `LFO_DEFAULTS=[64,0]` ~704, leitura fork ~739, escrita ~811, defaults ~1019/1061/1098 |
| Caminho UI→engine | `crates/orb-ui/src/link.rs` | `send_value(id, value)` ~1464 (envia como mudança de painel; com record ligado, grava), `drawn_value(id, tick)` ~1482 (valor da automação no tick), `send_modulated(id, Option<u8>)` ~1492 (`Command::Modulate`, **não** gravado); `crates/orb-engine/src/frame/edit.rs::modulate` ~215, `crates/orb-engine/src/seq.rs::Sequencer::modulate` ~1362 (aplica `set()` e, com `None`, volta a perseguir a track) |
| Arte do arco | `crates/orb-ui/src/app.rs` ~1409 | No desenho do knob: `let arc = self.lfo_arc(&c.id).unwrap_or(p)` — o **arco mostra o valor modulado enviado**, o ponteiro continua no valor do usuário |

### 2.2 Como funciona (comportamento exato)
- **Estado por knob:** cada um dos 5 knobs grandes tem 1 LFO: 2 mini-knobs 12×12 (RATE à
  esquerda, AMOUNT à direita) + 1 controle de modo 24×11 entre eles, dividido em 2 metades
  clicáveis: esquerda = **nota** (tempo sync liga/desliga), direita = **onda** (seno ↔ seno
  aleatório). Defaults: RATE 64 (meio), AMOUNT 0 (parado), sync off, seno.
- **Onda seno:** `value = sin(2π·fase)`, −1..=1, suave.
- **Onda seno aleatório (Sample & Hold):** a cada meio ciclo sorteia uma altura nova em −1..=1
  (≥`MIN_JUMP=0.6` da anterior) e desliza até ela em cosseno; cada glide dura 1, 2 ou 3 meios
  ciclos (70%/20%/10%); pode subir duas vezes seguidas; sem salto no fim do ciclo.
- **RATE livre:** `free_hz = 0.05 · (20/0.05)^rate`, 0.05–20 Hz, escala log; `cycles += dt·hz`.
- **RATE com sync:** o knob escolhe 1 de 8 durações (`SYNC_BEATS`, 16 a 0.125 beats = 4 compassos
  a 1/32); tocando, `cycles = posição_ticks / (192·beats)` (travado no compasso, começa no tempo);
  parado, avança pelo relógio com o tempo da song.
- **Aplicação (o ponto central): o LFO NÃO roda no engine.** Roda na thread de UI, um passo por
  frame (`lfo_step`, `repaint_after(16ms)`; `lfo_step_hidden` usa o relógio quando a janela está
  oculta e o tempo do egui para). Por knob e por frame (`lfo_step_one`):
  1. lê RATE/AMOUNT do painel; AMOUNT 0 → para, restaura o valor base no engine e no painel;
  2. `base` = valor do usuário (ou o valor da automação no tick, `drawn_value`, quando a song tem
     pontos para o knob — nesse caso o LFO modula **ao redor dos pontos** e envia por
     `send_modulated`, sem gravar por cima);
  3. `v = modulate(base, amount, runner.value(shape))`;
  4. envia `v` ao engine (`send_value`, ou `send_modulated` se há automação) só quando muda;
  5. devolve o valor do usuário ao painel (`panel.adopt(knob, base)`) — o knob **não se mexe**;
     o que se move é o **arco** (`lfo_arc` → valor enviado por último).
  6. se o usuário move o knob, `lfo_knob_moved` atualiza `base`; `lfo_pause` restaura todos os
     `base` quando pausa; `lfo_reset_knobs` volta RATE 64/AMOUNT 0/modo default ao abrir outra song.
- **Engine:** o engine só **guarda** RATE/AMOUNT como controladores fork do mixer
  (`LFO=29`, `MixerParams.lfo`, 20 controladores `LFO+10k+2p+w`); "nothing is heard of them here".
  O valor modulado chega como mudança normal de parâmetro do knob alvo (`cutoff` etc.) via
  `Command::Modulate` → `Sequencer::modulate` → `set()`. Por isso o LFO funciona em pattern
  mode e song mode, com e sem automação, sem nenhuma mudança de DSP.

### 2.3 Destino (Reborn)
| Peça | Arquivo de destino | Ação |
|---|---|---|
| `lfo.rs` | `crates/orb-ui/src/lfo.rs` (**novo**) | Copiar verbatim (constantes, `Shape`/`Mode`, `Runner`, `modulate`, `free_hz`/`sync_beats`, `ids`, `target_of`, `knob_default`, todo o `impl App`) + testes. Dependências: `crate::random::Rng` (§1.3), `behavior::knob_from_engine`, `link::{send_value,send_modulated,drawn_value}` (§2.4). |
| Estado no `App` | `crates/orb-ui/src/app.rs` | Adicionar `lfo_mode/lfo_run/lfo_time/lfo_stamp` (ORB ~215–218), init com `Runner::new(11+10k+p)`, chamar `lfo_step`/`lfo_step_hidden` no frame, ramos `"lfoknob"`/`"lfomode"` no `control()`, `lfo_knob_moved` após mover knob, `lfo_arc` no desenho do knob. |
| Caminho UI→engine | `crates/orb-ui/src/link.rs` + `crates/orb-engine/src/frame/edit.rs` + `crates/orb-engine/src/seq.rs` | **Ausente no Reborn (grep vazio):** não há `send_value`/`send_modulated`/`drawn_value` em `link.rs`, nem `Command::Modulate`, nem `Sequencer::modulate`, nem `MixerParams.lfo`/`LFO=29` em `frame/mod.rs`. Portar os 4: (a) `Link::send_value` (o Reborn já tem `send`/`send_extension` em `link.rs:1253,1271` e `Command::Stop/Load/Preview` — verificar como um valor de painel vira `Command` hoje e seguir o mesmo caminho); (b) `Link::send_modulated` + `Command::Modulate`; (c) `Sequencer::modulate` + `Edit::modulate` (ORB `seq.rs:~1362`, `edit.rs:~215`); (d) `drawn_value` (depende das lanes de automação do Reborn — se o Reborn não tem lanes, a v1 pode omitir o ramo `drawn` e modular sempre ao redor do valor do painel via `send_value`; registrar a decisão). |
| Guarda de RATE/AMOUNT | `crates/orb-engine/src/frame/mod.rs` | Adicionar `LFO: u8 = 29` (+ `LFO_END`), `MixerParams.lfo: [[[u8;2];5];2]`, `LFO_DEFAULTS=[64,0]`, leitura/escrita fork e defaults — **somente se** a v1 quiser RATE/AMOUNT em song-mode/automação. Se o `RGEN` for a única persistência (§2.5), este item é opcional e pode ficar para a v2. Verificar colisão: o Reborn tem controladores fork próprios (rack/FX dedicado) — confirmar que 29..49 está livre no `MixerParams` do Reborn antes de fixar o número. |
| Layout | `crates/orb-ui-art/src/layout.rs::tb303` + `assets/ui/layout.tsv` + `crates/orb-ui-art/src/parts.rs` | Adicionar por knob (5× por 303): `{p}_lfo` e `{p}_amt` (`lfoknob`, 12×12) + `{p}_lfo_mode` (`lfomode`, 24×11) nas coordenadas do ORB (`layout.tsv` ORB ~94–112; `lfo_knobs_303`, `LFO_DX_303`, `LFO_KNOB_CY_303=46`, `LFO_MODE_Y_303`). Partes `lfo_mode_00/01/10/11` novas (nota + seno/S&H) e rótulos RATE/SYN/WF/AMT no `bg_tb303`. **Isto é geometria do painel 303 → coordenar com `web-303-mockup-fix` (§7);** a lógica do LFO pode pousar antes sem os controles visíveis (RATE/AMOUNT default, modo default). |
| Arco do knob | `crates/orb-ui/src/art.rs` + desenho do knob em `app.rs` | O Reborn registra "The knobs have no value arc since task-179" (`art.rs:139`) e `behavior::knob_angle` existe (`behavior.rs:52`). Portar o arco como no ORB (~1409): desenhar o arco com `lfo_arc(id)` (valor enviado) e o ponteiro com o valor do usuário. É o único lugar onde o Reborn precisa de desenho novo de knob; verificar como o knob moderno é desenhado hoje (partes SVG `knob_303_body`/`_pointer` giradas) antes de implementar. |

### 2.4 O que adaptar
- **Sem DSP no engine:** não criar oscilador no engine; o LFO é UI-side, como no ORB. Qualquer
  proposta de "LFO no engine" deve ser recusada — mudaria o som em web/plugin e quebraria a
  compatibilidade `.rbs`.
- **Automação:** se o Reborn não tiver `drawn_value`/lanes, a v1 modula só ao redor do valor do
  painel. Não inventar lanes para o LFO.
- **Seeds do `Runner`:** `Runner::new(11+10k+p)` no ORB — manter (cada LFO tem sua sequência
  S&H independente).

### 2.5 Persistência
- **No mesmo chunk `RGEN`** (§1.5): por synth e parâmetro,
  `baze{n}.{param}.lfo={rate}`, `.amount={amount}`, `.sync={0|1}`, `.shape={sine|sh}` —
  exatamente as linhas do `rbsx::encode`. `set_gen_state` aplica nos knobs do painel
  (`put_knob` com `behavior::knob_from_engine`) e no `lfo_mode`; `lfo_reset_knobs` antes.
- **Não persistir** `Runner` (`cycles`, `held`, `base`, `sent`): estado efêmero, recriado ao abrir.
- Se o controlador fork `LFO=29` for criado (§2.3), os valores também passam a existir como
  controladores de mixer — mas o `RGEN` continua sendo a fonte da verdade na carga.

### 2.6 Testes (LFO)
- Portar os testes de `lfo.rs` do ORB: `free_hz` (log 0.05→20), `sync_beats` (8 durações),
  seno (1 ciclo), S&H (alturas aleatórias, glides 1–3 meios ciclos 70/20/10, `MIN_JUMP`,
  sem salto), `modulate` (clamp 0..=127).
- Teste de integração: AMOUNT 0 não envia nada e restaura `base`; mover o knob com LFO ativo
  muda `base` sem mover o ponteiro; `lfo_step` com sync e song tocando trava `cycles` na posição.
- Teste de `RGEN`: round-trip de rate/amount/sync/shape dos 10 LFOs.

---

## 3. LEDs de step (16 por 303)

### 3.1 Fonte (ORB-338X, lido)
| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Estado | `crates/orb-ui/src/model.rs` | `playing_step303: [Option<usize>; 2]` ~324–328 ("The playing step of each 303 (live byte 9); None when stopped"), `rows[k].len[pattern]` (comprimento 1..=16), `synth[k].edit` (edit step) |
| Regra de cor | `crates/orb-ui/src/model.rs::part_name`, ramo `"stepled"` ~2264–2282 | Prioridade: **amarelo (`play`)** se `playing_step303[k]==Some(i-1)` > **verde (`sel`)** se `edit==i-1` > **vermelho (`on`)** se `i <= len` > **apagado (`off`)**. Formato `{fam}{state}` → partes `stepled_play/sel/on/off`. Teste `step_leds_show_the_edit_step_and_the_length` ~2386–2430 |
| Origem do step tocando | `crates/orb-ui/src/link.rs` ~1895–1900 | `panel.playing_step303 = [step(Tb303_1, 9), step(Tb303_2, 9)]` — **byte live 9** de cada 303, filtrado por `playing && b<16`; mesmo mecanismo que `playing_step808` (byte 29) e `playing_step909` (byte 30) |
| Clique | `crates/orb-ui/src/app.rs` ~1079–1110 | Ramo `"stepled"`: clique → `panel.choose_edit_step(k-1, i-1)`; desenha a parte + o número do step por cima (`stepnum_{n}`, escuro nas cores acesas) |
| Layout | `assets/ui/layout.tsv` ~113–128; `orb-ui-art/src/layout.rs::tb303` + `step_led_303`, `STEP_LED_Y_303`; `parts.rs` partes `stepled_*` + `stepnum_*` | 16 LEDs 8×8 em 2 fileiras de 8 (y 111 e 120, x 336.5–399.5, passo 9) + RNDM à direita (§1.3); `cuts.rs::tb303` LEDs ~grupo 89 |
| Escolha do edit step | `crates/orb-ui/src/model.rs::choose_edit_step` ~2085 | `synth[k].edit = i.min(15)` |

### 3.2 Semântica exata (atenção — diverge da descrição do Elton)
- **Verde = só o edit step** (1 LED). **Vermelho = todos os steps dentro do comprimento do
  pattern** (`i <= len`). **Amarelo = o step que está tocando** (passa por cima do verde e do
  vermelho). **Apagado = além do comprimento.** Com `len=16` e edit=1, vê-se 1 verde + 15
  vermelhos; com `len=8`, 9–16 apagados.
- **A ordem do Elton das 21:01 ("EDIT STEP 1-8 verdes e 9-16 vermelhos") NÃO é a semântica do
  código ORB.** Hipóteses: (a) ele descreveu a foto do mockup v2, onde por acaso os 8 primeiros
  parecem verdes; (b) ele quer outra semântica (1–8 = banco A, 9–16 = banco B?). **Item aberto
  nº 2 (§8): confirmar com o Elton antes de implementar** — a recomendação é implementar a
  semântica do ORB (edit=verde, length=vermelho, tocando=amarelo), que é a do 303 real com
  running light, e só mudar se ele confirmar.
- O mockup-fix registra em `memory/state.md:460` que "no 303 de verdade os passos são as teclas
  e os LEDs são vermelhos" — coerente com o ORB (vermelho = dentro do length).

### 3.3 Destino (Reborn)
| Peça | Arquivo de destino | Ação |
|---|---|---|
| Origem do step tocando | — | **Já existe.** `crates/orb-ui/src/model.rs:301` tem `playing_step303: [Option<usize>; 2]`; `crates/orb-ui/src/link.rs:1351–1353` já o preenche a partir do byte live 9 (`step(Device::Tb303_1, 9)` etc.), igual ao ORB. O `pattern_editor.rs:594` já usa `playing` para destacar o step. Nada a fazer aqui. |
| Regra de cor | `crates/orb-ui/src/model.rs::part_name` | Adicionar o ramo `"stepled"` (ORB ~2264–2282), lendo `playing_step303`, `synth[k].edit` e `rows[k].len[pattern]`. |
| Clique | `crates/orb-ui/src/app.rs` | Adicionar o ramo `"stepled"` (ORB ~1079–1110): clique → escolher edit step. |
| Escolha do edit step | `crates/orb-ui/src/model.rs` | Adicionar `choose_edit_step(k, i)` (ORB ~2085). O Reborn tem `synth[k].edit: u8` (~234) e `move_edit` (~255) — o clique só precisa setar `edit`. Verificar se o `edit_step` display + `back`/`step` atuais continuam (ver §3.4). |
| Layout + partes | `crates/orb-ui-art/src/layout.rs::tb303` + `assets/ui/layout.tsv` + `crates/orb-ui-art/src/parts.rs` | Adicionar `stepled1..16` (8×8, 2 fileiras) + `stepnum_*` + partes `stepled_off/on/sel/play`, nas coordenadas do ORB adaptadas ao painel largo do Reborn. **Geometria do painel 303 → `web-303-mockup-fix` (§7).** Nota: os SVGs `assets/ui/step303_green_*.svg` existem **só** na branch `web-303-mockup-fix` (não nesta branch) e não são referenciados em código — verificar com o agente da 303-fix se são as células de step/LED a reutilizar ou se as partes `stepled_*` serão novas. |
| Remoção do display | `layout.tsv` / `layout.rs` / `model.rs` | No ORB os LEDs **substituem** o display `edit_step` e suas setas. No Reborn atual existem `tb303_N.edit_step` (display) + `back` + `step` (`layout.tsv:225–227`, `275–277`). Decidir com o mockup-fix: remover do painel (o número do edit step continua visível no editor de step, `pattern_editor.rs`) ou manter. Recomendação: remover do painel, como no ORB. |

### 3.4 O que adaptar
- Nada de lógica; só geometria (painel Reborn é mais largo: 518 px vs 366 do ORB) e as cores
  da skin (o ORB usa vermelho `#e2413b` p/ `on`, verde p/ `sel`, amarelo p/ `play` — a skin
  moderna do Reborn pode ajustar os tons, mantendo a semântica).
- Os 16 botões verdes de step do mockup **saem** (decisão 20:47) — os LEDs não são botões de
  step, são indicadores clicáveis que só escolhem o edit step. Não confundir com o editor de
  step (`pattern_editor.rs`, grade 16×13), que continua existindo.

### 3.5 Persistência
Nenhuma. LEDs são derivados de `playing_step303` (live), `edit` e `len` — tudo já persistido
no `.rbs` normal.

### 3.6 Testes (LEDs)
- Portar `step_leds_show_the_edit_step_and_the_length` (ORB `model.rs` ~2386): estados
  `S/o/P/.` com edit, length e playing variando, nos dois synths e em patterns diferentes.
- Teste de clique: clicar no LED 5 escolhe edit=4 (via `choose_edit_step`).

---

## 4. Waveform como duas imagens clicáveis + TUNE como knob grande

### 4.1 Fonte (ORB-338X, lido)
| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Partes | `crates/orb-ui-art/src/parts.rs` | `wave_glyphs` ~327 (glifos serra/quadrada 7.5×6), `switch_wave_0/1` ~541–567: quadro preto 24×11, serra à esquerda e quadrada à direita; a escolhida verde com glow suave, a outra vermelho fosco (`WAVE_OFF=#6b302e`, `WAVE_GLOW=#53d86a40`); `WAVE_W_303 = LFO_MODE_W = 24`, `WAVE_H_303 = LFO_MODE_H = 11` |
| Layout | `crates/orb-ui-art/src/layout.rs::tb303` ~316–336 | `b.part("wave", "hswitch", "switch_wave_0", WAVE_X_303, WAVE_Y_303)`; `WAVE_X_303 = LEFT_X_303 − WAVE_W/2`, `WAVE_Y_303 = LFO_MODE_Y_303` (na fileira dos modos LFO); `TUNE_Y_303 = KNOB_Y_303` (mesma altura dos 5 knobs grandes); `LEFT_X_303 = 29.0`; `KNOB_W_303 = 27.0`; `knob_x_303` centraliza TUNE na coluna do pitch/clear |
| Rótulos | `crates/orb-ui-art/src/parts.rs::tb303_bg` ~1401–1430 | `WAVEFORM` rotulado acima do switch (como RATE/SYN/WF/AMT), `TUNE` acima do knob |
| Clique | `crates/orb-ui/src/app.rs` ~1160 (ramo `"hswitch"`) | Clique no `hswitch`: se `c.name()=="wave"`, `v = (p.x >= rect.center().x) as u8` — metade esquerda = serra (0), direita = quadrada (1); senão alterna. `panel.set_switch(&c.id, v)` |
| Estado | `crates/orb-ui/src/model.rs::switch_position` / `set_switch` | O switch `wave` é um controlador normal (posição 0/1); nada de especial |
| Origem na arte | `crates/orb-ui-art/src/cuts.rs::tb303` ~815–838 | Serra/quadrada recortadas do mockup (grupo 67); escolhida em ciano claro `#b0f6ff` no `cuts` (a versão `parts.rs` usa verde — duas representações da mesma ideia; a do `parts.rs` é a que o layout gerado usa) |
| TUNE | `layout.tsv` ORB ~92 | `tb303_1.tune` knob `knob_303` 27×27 — **mesmo tamanho dos outros 5 knobs**, posicionado sobre a coluna da waveform |

### 4.2 Destino (Reborn)
| Peça | Arquivo de destino | Ação |
|---|---|---|
| Partes | `crates/orb-ui-art/src/parts.rs` | Substituir `switch_wave_0/1` atuais (~1854, estilo slider 16×12 com handle cinza que desliza) pelas duas imagens lado a lado do ORB (24×11, serra+quadrada, escolhida verde com glow). Manter os nomes `switch_wave_0/1` e o tamanho de referência — só muda o desenho. |
| Layout | `crates/orb-ui-art/src/layout.rs::tb303` (~355) + `assets/ui/layout.tsv` | Mover `tb303_N.wave` para sob o TUNE, na fileira dos modos LFO (`WAVE_Y = LFO_MODE_Y`), com 24×11; mover `tb303_N.tune` para a coluna da waveform (sobre o switch), mantendo 30×30 (no Reborn o knob já é grande: `layout.tsv:219` `tune` 30×30 — **não** precisa crescer, só mudar de lugar). Hoje: `wave` 16×12 em (114.65,183.5) e `tune` em (197,177) junto aos outros 5 knobs. |
| Clique | `crates/orb-ui/src/app.rs` | Verificar o ramo `hswitch` do Reborn: se já divide o clique por metade para `wave`, nada a fazer; se alterna sempre, portar a regra do ORB (esquerda=serra, direita=quadrada). `model.rs` do Reborn já tem `switch_position`/`set_switch` (~873/877). |
| Rótulo | `parts.rs::tb303_bg` | Adicionar rótulo `WAVEFORM` acima do switch (o Reborn hoje não rotula a waveform). |

### 4.3 O que adaptar
- O TUNE do Reborn já é knob grande (30×30, `span=62`); a mudança é **posicional** (coluna da
  waveform), não de tamanho. Isso mexe no espaçamento dos 6 knobs (`KNOB_X_303` em
  `layout.rs`) — é geometria do redesenho da 303, **competência do `web-303-mockup-fix` (§7)**.
- Cores: verde/glow do ORB vs paleta sóbria da decisão 20:50 — manter a semântica (escolhida
  acesa, outra fosca), ajustar o tom na skin se o Elton pedir.

### 4.4 Persistência
Nenhuma nova: `wave` já é um controlador do `.rbs` normal (posição 0/1).

### 4.5 Testes (waveform)
- Clique na metade esquerda → serra (0); direita → quadrada (1); parte desenhada corresponde
  (`switch_wave_0/1`); TUNE continua enviando o mesmo controlador.

---

## 5. Ouvir a nota em pitch mode com a música parada

### 5.1 Fonte (ORB-338X, lido)
| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Renderização da prévia | `crates/orb-ui/src/audition.rs` (740 linhas) | Doc ~1–12; `FRAMES=26_460` (~0.6 s a 44.1 kHz) ~27, `DRUM_FRAMES=66_150` ~29, `play_mono` ~37 (engine em pattern mode, `locate(0)`→`play()`→`render()` em blocos `REALTIME_FRAMES`, média L/R, `stop()`), `render_drum` ~59, `render_note(tables, song, synth, pattern, step)` ~104, `audition_drum` ~167, `audition_song` ~201 (song como o painel mostra: `song_bytes()` → `rbs::Song::parse` → `orb_engine::load::convert`), `audition_step` ~209, `audition_note` ~221; testes com `tests/songs/shipped/Silent Default Song.rbs` |
| Gatilho no `Panel` | `crates/orb-ui/src/model.rs` | `audition: Option<(usize, u8, usize, bool)>` ~373–375 (synth, pattern, step, `any_time`); `press_303` tecla ~1742–1753: fora de pitch mode → `audition=(k, pattern, edit, true)` (ouve a qualquer momento); em pitch mode → escreve a nota, vira rest em nota, `move_edit(1)`, `audition=(k, pattern, edit, false)` (só com a música parada); `pitch_mode` ~260, `toggle_pitch` ~288 (ao ligar, volta ao step 1); testes ~2913–3012 |
| Consumo no frame | `crates/orb-ui/src/app.rs` | `audition_tables: Option<Arc<Tables>>` ~230 (criado uma vez, lazy); `audition_step()` chamado todo frame ~855–856; Shift+clique cancela a audição ~1151–1152 |
| Reprodução | `crates/orb-ui/src/link.rs` | `preview(&audio)` ~1117–1124 → `preview_sample` → `Command::Preview` (o mesmo player da startup sound, `startup.rs`); doc ~1068–1118 |
| Render da nota | `audition.rs::render_note` ~104–160 | **Segundo `Engine` próprio** (não toca no engine da song): `Engine::new(tables, Devices::implemented(None))`, `load(song)`, `activate(ReplacesCurrent{current_playing:false})`, `stop()`, `set_song_mode(0)`; a nota no step 1 do pattern, rests nos demais; `pattern_field(dev, pattern, 1, 16)`; `device_param(dev, 1, pattern)`; `mixer_channel(c, 0, (c==synth) as u8)` (só o canal do synth, demais mudos); `play_mono(FRAMES)` |

### 5.2 Como funciona (comportamento exato)
- O original não faz som ao pressionar uma tecla em pitch mode (a nota só soa quando o step
  toca). O fork ouve a nota **uma vez, na hora**:
  1. `press_303` (tecla) agenda `panel.audition = (synth, pattern, edit, any_time)`.
     `any_time=true` fora de pitch mode (ouve até com a música tocando); `any_time=false` em
     pitch mode (só com a música parada — é o caso deste item).
  2. Todo frame, `App::audition_step` consome (`take()`) o pedido; se
     `transport.playing && !any_time`, descarta sem tocar.
  3. `audition_note` monta a song como o painel mostra (`audition_song`), renderiza a nota
     num segundo `Engine` (`render_note`: nota no step 1, resto rests, só o canal do synth) e
     entrega o áudio mono ao `Link::preview`, que toca no player de prévia **depois** da song,
     sem tocar no engine principal.
- O som ouvido é o do synth **como está** (knobs, waveform, pattern selecionado) — não é um
  beep genérico.

### 5.3 Destino (Reborn)
| Peça | Arquivo de destino | Ação |
|---|---|---|
| `audition.rs` | `crates/orb-ui/src/audition.rs` (**novo**) | Portar `render_note` + `play_mono` + `audition_song` + `audition_step` + `audition_note` (a parte de `render_drum`/`audition_drum` é opcional — o Reborn já tem audição de pads/slices em `app.rs:1122` e `drum_editor.rs`; **não** portar drums na v1). Constantes `FRAMES`/`DRUM_FRAMES` iguais. |
| Gatilho | `crates/orb-ui/src/model.rs` | Adicionar `Panel::audition: Option<(usize,u8,usize,bool)>` (ORB ~373). Em `press_303` (~1484): hoje o Reborn já escreve a nota e em pitch mode faz `move_edit(1)` — **falta só** setar `audition`: fora de pitch mode `(k, pattern, edit, true)`, em pitch mode `(k, pattern, edit, false)` + virar rest em nota (o ORB faz isso em ~1745–1753; verificar se o Reborn já vira rest em pitch mode — pelo código lido, não). |
| Consumo + tabelas | `crates/orb-ui/src/app.rs` | Adicionar `audition_tables: Option<Arc<Tables>>` e chamar `audition_step()` no frame (posição equivalente a ORB ~855). Cancelar com Shift+clique como no ORB (~1151) se o Reborn já tiver esse gesto. |
| Reprodução | `crates/orb-ui/src/link.rs` | O Reborn **já tem** o player de prévia: `Command::Preview` (`link.rs:930–939`, slot 46, startup sound). Falta o método `Link::preview(&[i16])` / `preview_sample` (grep não achou `pub fn preview` no Reborn — **verificar**; se existir com outro nome, usar esse). É o único gancho de player necessário. |
| Engine | `crates/orb-engine/src/frame/edit.rs` + `frame/mod.rs` | Nada a criar: `Engine::new`, `load`, `step` (~230), `pattern_field` (~174), `device_param` (~122), `mixer_channel` (~153), `set_song_mode` (`frame/mod.rs:2235`) já existem no Reborn. Confirmar as assinaturas na implementação (o ORB usa `Devices::implemented(None)` para o 303 — sem samples). |

### 5.4 O que adaptar
- **Nada de engine novo.** A audition é um segundo `Engine` descartável + `Command::Preview`.
  Não ligar a audição ao engine principal (evita cortar a song e evita gravar a nota de audição).
- **Gate de pitch mode:** manter a regra `any_time=false` em pitch mode — com a música tocando,
  a tecla em pitch mode só escreve/avança, sem soar. É o comportamento pedido ("com a música
  parada").
- **Custo:** um `Engine` + render de 0.6 s por tecla. No ORB isso é aceitável (áudio curto, tabelas
  em cache). Se o web build reclamar, renderizar sob demanda com debounce é v2, não v1.

### 5.5 Persistência
Nenhuma. Audição é efêmera (um `Option` consumido por frame).

### 5.6 Testes (pitch-audition)
- Portar os testes de `audition.rs` do ORB (render com `Silent Default Song.rbs`): `render_note`
  devolve `Some` com `FRAMES` amostras e não é silêncio; com a música tocando e `any_time=false`,
  `audition_step` descarta; fora de pitch mode (`any_time=true`) toca mesmo tocando.
- Teste de `press_303`: tecla em pitch mode agenda `audition=(k, pattern, edit, false)` e avança
  o edit; tecla fora de pitch mode agenda `(…, true)` sem avançar.

---

## 6. Ordem de implementação

| # | Função | Por que nesta ordem | Pré-requisito |
|---|---|---|---|
| 1 | **GENERATE** | Autocontida: só UI + `Panel` + `RGEN`. Nenhum engine, nenhum DSP, nenhum player. Destrava o valor visível primeiro (o menu RNDM é o pedido mais visível do Elton). | Nada. O botão físico pode esperar o §7; o menu ancora provisoriamente no `edit_step` atual. |
| 2 | **LFO** | Precisa do caminho `Command::Modulate` + `Sequencer::modulate` + `Link::send_*` (engine/link), que o GENERATE não precisa. Reutiliza `Rng` e o `RGEN` do passo 1. | Passo 1 (`random.rs::Rng`, `RGEN`). Verificação de colisão do controlador fork (§2.3). |
| 3 | **LEDs + waveform + pitch-audition** | Juntas porque as três tocam o painel 303 e/ou o frame: LEDs e waveform são geometria do painel (só pousam depois do merge do `web-303-mockup-fix`); a audition é independente de geometria mas usa o mesmo `press_303`/frame e fecha o trio "o painel 303 do ORB". | Merge do `web-303-mockup-fix` (LEDs/waveform). A audition pode pousar antes, junto ao passo 2, se preferir — não depende do painel. |

**Regra de sequenciamento:** nada de geometria do painel 303 (`layout.tsv`, `layout.rs`,
`parts.rs`, `bg_tb303.svg`) nesta branch até o merge do `web-303-mockup-fix`. Lógica
(`generate.rs`, `scale.rs`, `random.rs`, `lfo.rs`, `audition.rs`, `App`, `model.rs`,
`rbs/src/lib.rs` `RGEN`, engine `Modulate`) pode pousar antes, atrás de geometria provisória
ou sem controle visível (LFO com defaults).

---

## 7. Coordenação com `web-303-mockup-fix` (não tocar nele)

- **Branch:** `web-303-mockup-fix`, commits `591f995` (rebuild do painel 303 no mockup) e
  `a6df823` (gates em `state.md`). **Não** está mergeada em `orb-338x-features` (diff de 19
  arquivos vs `HEAD`).
- **Arquivos que ela possui (conflito direto se este porte mexer):**
  `assets/ui/layout.tsv` (140 linhas), `assets/ui/bg_tb303.svg`, `assets/ui/panel.svg`,
  `assets/ui/step303_green_{lit,off,on,pressed,rest}.svg` (5 SVGs novos, sem referência em
  código ainda), `crates/orb-ui-art/src/layout.rs` (90 linhas), `crates/orb-ui-art/src/parts.rs`
  (155 linhas), `crates/orb-ui/src/model.rs` (+18), `crates/orb-ui/src/key_help.rs`,
  `memory/state.md`, `site/img/tema-*-v2.jpg`.
- **O que este porte precisa dela:** a geometria final da 303 — posição dos LEDs + RNDM, fileira
  LFO, TUNE sobre a waveform, partes `stepled_*`/`lfo_mode_*`/`switch_wave_*`/`btn_rndm_*`.
  Tudo isso vive nos arquivos acima.
- **Protocolo:**
  1. Este porte **não** edita nenhum arquivo da lista acima enquanto a branch não mergear.
  2. A lógica (passos 1–2 e audition) pousa em `orb-338x-features` sem geometria de painel.
  3. Após o merge do mockup-fix em `orb-338x-features`, rebase deste porte e só então
     adicionar LEDs/RNDM/LFO/waveform nas coordenadas finais, reutilizando as partes que o
     mockup-fix já criou (`step303_green_*` — confirmar se são as células de LED/step).
  4. Avisar o agente da 303-fix: a decisão do Elton das 20:47/21:01 (layout ORB nas 303, LEDs +
     RNDM + LFO) **reverte** o registro de `state.md:452–461` (sem os 16 botões verdes). Se o
     mockup-fix foi desenhado sem LEDs/RNDM/LFO, ele precisa de um adendo — não é este porte
     que o faz.
- **Skins:** o Reborn tem skins modern/classic; o ORB tem uma só. As partes novas
  (`stepled_*`, `lfo_mode_*`, `switch_wave_*`, `btn_rndm_*`) entram na modern primeiro; a
  classic recebe o equivalente (ou herda) conforme o plano de skins — fora do escopo deste
  plano, mas o implementador deve checar `crates/orb-ui/src/skin/` para não quebrar a classic.

---

## 8. Itens abertos (decisão do parent/Elton, não deste plano)

1. **RNDM também no editor de step?** Recomendação: só no painel na v1 (§1.6). Se o Elton
   quiser no editor, é um botão na linha superior de `pattern_editor.rs::window_ui` (~660)
   chamando `toggle_generate(k)`.
2. **Cor dos LEDs: semântica do ORB vs "1-8 verdes, 9-16 vermelhos" (21:01).** O código ORB diz
   verde=só o edit step, vermelho=dentro do length, amarelo=tocando (§3.2). Confirmar com o
   Elton (ou com o mockup v2) qual vale antes de implementar os LEDs.
3. **Controlador fork `LFO=29`:** criar ou não na v1? Sem ele, RATE/AMOUNT vivem só no `RGEN`
   e não há automação de song-mode para eles (§2.3/§2.5). Verificar colisão com os
   controladores fork do rack/FX dedicado antes de fixar o número.
4. **`drawn_value`/lanes no Reborn:** existe automação por lanes? Se não, a v1 do LFO omite o
   ramo `drawn` (§2.4).
5. **`Link::preview`:** confirmar o nome exato no Reborn (`Command::Preview` existe,
   `link.rs:930–939`; o método `preview(&[i16])` não foi achado por grep).
6. **Display `edit_step` + `back`/`step` no painel:** remover quando os LEDs entrarem (§3.3)?
   Recomendação: remover, como no ORB.
7. **TUNE:** confirmar que a coluna da waveform comporta o knob 30×30 sem colidir com os
   rótulos/piano no painel largo (geometria do mockup-fix).

---

## 9. Riscos

1. **Colisão com `web-303-mockup-fix`** (alto): os dois trabalhos escrevem nos mesmos 4 arquivos
   de geometria/arte da 303. Mitigação: §7 (lógica primeiro, geometria só pós-merge).
2. **Decisão de LED contraditória** (alto): `state.md` (sem botões verdes) × Elton 20:47/21:01
   (layout ORB + cores). Mitigação: item aberto nº 2; não implementar LEDs antes da confirmação.
3. **Compatibilidade `.rbs` do chunk `RGEN`** (médio): a premissa "chunk desconhecido sob `RB40`
   é ignorado pelo ReBirth original" é a mesma já assumida para `RACK`/`RFXD` e **não foi
   provada com o original** (`rbs/src/lib.rs:862–874`). Mitigação: mesma premissa dos chunks
   existentes; o loader do Reborn preserva chunk desconhecido byte a byte; song sem `RGEN`
   abre com defaults.
4. **LFO na thread de UI** (médio): passo a cada ~16 ms, depende de `repaint_after` e do relógio
   (`lfo_step_hidden` quando oculto). Em web/plugin, frames podem espaçar e o S&H pode pular
   glides (o ORB trata com o `while half >= …` em `Runner::value`). Portar o tratamento, não
   simplificar. Não mover o LFO para o engine (quebraria compat `.rbs` e o comportamento de
   automação).
5. **Audição: custo por tecla** (baixo): um `Engine` + 0.6 s de render por tecla pressionada;
   aceitável no ORB, mas medir no web build.
6. **Duplicação de `Rng`** (baixo): verificar se o Reborn já tem gerador aleatório antes de
   criar `random.rs::Rng`.
7. **Skin classic** (baixo): partes novas só na modern quebram a classic se ela compartilhar o
   `layout.tsv`. Checar `skin/` na implementação.
8. **Nomes BAZE vs 303** (baixíssimo): o ORB chama os synths de BAZE 1/2 no menu; o Reborn
   chama de 303 1/2. Decidir o rótulo do menu na implementação (recomendado: "303 1"/"303 2").

---

## 10. Mapa de arquivos (resumo)

| Função | Fonte (ORB) | Destino (Reborn) — criar | Destino — editar |
|---|---|---|---|
| GENERATE | `orb-ui/src/{generate,scale,random}.rs`, `app.rs`, `model.rs`, `menu.rs`, `rbsx.rs` | `orb-ui/src/{generate,scale,random}.rs` | `orb-ui/src/{app,model,menu,document}.rs`, `rbs/src/lib.rs` (`RGEN`), `orb-ui-art/src/{layout,parts}.rs` + `layout.tsv` (pós-merge) |
| LFO | `orb-ui/src/lfo.rs`, `app.rs`, `link.rs`, `frame/{mod,edit}.rs`, `seq.rs` | `orb-ui/src/lfo.rs` | `orb-ui/src/{app,link}.rs`, `orb-engine/src/{frame/mod.rs,frame/edit.rs,seq.rs}`, `orb-ui-art/src/{layout,parts}.rs` + `layout.tsv` (pós-merge), `rbs/src/lib.rs` (`RGEN`) |
| LEDs | `orb-ui/src/{app,model,link}.rs`, `orb-ui-art/src/{layout,parts}.rs` | — (partes `stepled_*`/`stepnum_*` em `parts.rs`) | `orb-ui/src/{app,model}.rs`, `orb-ui-art/src/{layout,parts}.rs` + `layout.tsv` (pós-merge) |
| Waveform/TUNE | `orb-ui/src/{app,model}.rs`, `orb-ui-art/src/{layout,parts}.rs` | — | `orb-ui-art/src/{layout,parts}.rs` + `layout.tsv` (pós-merge), `orb-ui/src/app.rs` (clique por metade, se faltar) |
| Pitch-audition | `orb-ui/src/audition.rs`, `app.rs`, `model.rs`, `link.rs` | `orb-ui/src/audition.rs` | `orb-ui/src/{app,model,link}.rs` |

*Verificação feita por leitura de código (sem `cargo`, sem modificar nada). Linhas citadas são
aproximadas (±5) a partir do HEAD `a48b117` (ORB) e `ad31989` (Reborn).*

## 11. Convenções do repositório que o implementador deve respeitar (AGENTS.md)

- Rust com no máximo 100 colunas (`cargo +nightly fmt --all --check`); `cargo clippy
  --all-targets -- -D warnings`; `cargo test` (workspace).
- Commit único por tarefa, assunto `<area>: <what>` (≤72 caracteres; áreas `engine`,
  `player`, `cli`, `ui`, `tools`, `tests`, `docs`, `backlog`); sem `#<número>` no assunto/corpo
  salvo para issue/PR do GitHub.
- Decisões pendentes viram tarefas `Decide:` no backlog (não decidir sozinho) — os itens do §8
  são candidatos a isso; o plano registra a recomendação, a decisão é do Elton/supervisor.
- Engine em f64, sem FMA; mudança de engine é checada contra o corpus de referência
  (`cargo test -p orb-engine --test corpus_golden`). Este porte evita mudar DSP (LFO e GENERATE
  são UI-side; a única exceção é o caminho `Modulate`, sem DSP).
