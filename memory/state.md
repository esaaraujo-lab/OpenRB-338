# state — the running log (newest first)

One entry per delivered change or diagnosed problem. Format: date, what, the commit, and the
next agent's takeaway. Read this file at session start; do not re-derive what is here.

## 2026-12-05 (Merge do clone ORB-808/909 no main)

- Merge `--no-ff` de `origin/orb-808-909-clone` (`a890dfc`, 12 commits) no main
  `2c919a1` (merge do sampler 909). Conflitos resolvidos mantendo os dois
  lados: `layout.tsv` (entradas novas do sampler + faces `tr808f`/`tr909f` e
  MIX 808/909; entradas velhas do sampler por slices removidas),
  `rack.add` descartado (o rack é fixo desde o merge do sampler), contagem
  de controlos 587 → 827, `panel.svg` + previews regenerados com
  `orb-ui-art gen`.
- Gaps do clone, NÃO corrigidos (ficam para follow-up): MUTE/SOLO e PAN por
  som são estado de UI só — não chegam ao motor (falta `voice_mix`/
  `Command::VoiceMix` do ORB); `set_fx` não reescreve as lamps por step;
  sem menu de kit (KIT é display-only); sem `flip_label`; faces FLIP não
  clonadas nas bandas de módulo.


## 2026-12-05 (Clone ORB-808/909 — fiação da UI + faces FLIP; branch orb-808-909-clone)

- **O que é:** a FIAÇÃO dos controles das TR-808 e TR-909 clonadas (worker 3;
  arte + layout já estavam no branch), mesmo método do clone da 303
  (`56b00b1` + merge `0d7d8ea`), mais as faces FLIP `tr808f`/`tr909f` que
  eram follow-up da frente de arte. Plano em
  `memory/orb-808-909-clone-plano.md` (passos 5–8).
- **Faces FLIP** (`285067e`): `bg_tr808_flip`/`bg_tr909_flip` (rótulos KIT/
  PAN/FX em vez dos knobs), lamps `flip808lamp`/`flip909lamp_on/off`, chip
  `sel_22x14`; layout `tr808f()`/`tr909f()` (KIT + 11 PAN + 44 lamps, 57
  entradas cada; `layout.tsv` 786→900, teste de contagem 692→804). Defeito
  achado e corrigido: o `compose()` pintava as faces por cima das fileiras
  normais no preview — agora pula `tr808f`/`tr909f` e o `panel.svg` voltou
  byte-idêntico ao HEAD. `cargo run -p orb-ui-art -- check`: **406 parts ×
  3 escalas, 0 problemas**; preview conferido por olho (fileiras 808/909
  normais, sem overlay).
- **Fiação** (`4d62e37`): kind novo `sololed` (pares `mute1..11`/`solo1..11`,
  estado de UI só — o motor não tem mute por som; o ORB ouve via
  `voice_mix`/`Command::VoiceMix`, que este repo não tem); `mix808`/
  `mix909` → canais 3/4 do mixer (pan/level alias do mixer, delay/dist/pcf/
  comp dos racks dedicados `fx_tr808`/`fx_tr909`; `mix_target`/`mix_channel`
  generalizados, `mix303_*` intactos); FLIP troca a face (knobs escondem,
  FLAM da 909 fica, FLIP e lamps ficam nas duas faces; fundo troca para
  `bg_tr*_flip` com guarda de existência da parte, então a skin clássica
  mantém o fundo dela); PAN da face é estado de UI só (default 64),
  lamps FX ligadas por default; KIT é display-only (sem menu de kit neste
  repo); `Frame.hidden` passou de `Fn(&str)` para `Fn(&Ctl)`;
  `row_of_section` para `mix808`/`mix909`/`tr808f`/`tr909f`.
- **Persistência** (`2618c8d`): `GenState` ganha `flip`, `drum_solo`/
  `drum_mute`, `pan` (default 64) e `lamps` (default 15, todos os slots) por
  máquina, no formato de linha do ORB (`tr808`/`tr909` `.flip`, `.pan`,
  `.lamps`, `.solo`, `.mute`); `is_gen_key` é dono dessas linhas (a linha
  `kit` continua extra do ORB); `gen_state()`/`set_gen_state()` lêem e
  devolvem as faces (FLIP via `set_flip`, PAN e lamps sem enviar). Um chunk
  antigo sem as linhas decodifica como o painel novo.
- **Commits** (branch `orb-808-909-clone`, push após cada um, nunca main):
  `285067e` ui: add the 808 and 909 FLIP faces to the art generator;
  `4d62e37` ui: wire the 808 and 909 clone controls to the panel;
  `2618c8d` ui: persist the 808 and 909 FLIP faces in the GENERATE chunk.
- **Gates (05/12/2026 ~13:00):** fmt nightly pinado limpo; `cargo check
  -p orb-ui` limpo; clippy nativo `-p orb-ui -p orb-ui-art --all-targets`
  limpo; lib **233 passed 0 failed 1 ignored** (era 230, +3 testes novos do
  modelo); suíte completa do `orb-ui` rodada: **exatamente as 9
  pré-existentes** (1 `part_textures` + 2 `skin` + 6 `wired`) — a falha nova
  em `tests/rbsx.rs` era o `extra()` ainda com `tr909.flip=1` (agora dono;
  corrigido no mesmo commit de persistência); `corpus_golden` 4/4 (músicas
  antigas byte-idênticas). `scripts/qc.sh --ui` NÃO roda nesta VM (sem
  headers ALSA — pré-existente); clippy wasm NÃO roda (sem clang —
  pré-existente); o CI confirma.
- **Gaps registados (para o Elton / próxima frente):** MUTE/SOLO por som e
  PAN por som são estado de UI só — não chegam ao motor (falta
  `voice_mix`/`Command::VoiceMix` do ORB); `set_fx` não reescreve as lamps
  por step (o ORB faz); sem menu de kit (KIT é display-only); sem
  `flip_label` (nome do efeito sobre cada lamp — este repo não tem o
  conceito de slots do mixer); as faces FLIP não são clonadas nas bandas
  de módulo (o toggle FLIP clona como `toggle` mas o `press` não faz nada
  em `tr808_2`/`tr909_2`).

## 2026-12-05 (Clone ORB-808/909 — arte + layout; branch orb-808-909-clone)

- **O que é:** port da ARTE + LAYOUT das TR-808 e TR-909 do ORB-338X para o
  Reborn (mesmo método do clone da 303), mais os fundos industriais aprovados
  pelo Elton (03/12). Só as fileiras 808/909; as 303 não foram tocadas. Plano
  em `memory/orb-808-909-clone-plano.md`. Interpretação do brief: "formato
  366×115 por painel" é o formato-fonte do ORB; as placas ficam em 518 como
  no clone da 303 (precedente), nunca esticadas.
- **Fundos industriais** (`bg_tr808`/`bg_tr909`, 518×115, re-derivados no Rust
  a partir dos parâmetros dos scripts, nunca esticados; os SVGs aprovados em
  `~/workspace/your_files/` NÃO foram reescritos): gunmetal (`m808`
  #33363a→#17181a→#232527→#101112, `m909` #2e3134→#141518→#1f2124) + malha
  escura 7×7 + grade perfurada + rebites (cantos + meio) + "STEP SEQUENCER"
  laranja na 808. Rótulos como outlines Inter (zero `<text>`). Desvios
  corrigidos no port: 909 LEVEL/TUNE trocados em y 46 e DECAY/TONE
  aproximados em y 73 no script; 808 PARAM2[10]=DECAY errado, PARAM3[9]/[10]
  vazios — os nossos rótulos (de `KNOBS_808`/`KNOBS_909`) estavam certos e
  foram mantidos.
- **Peças novas** (`parts.rs`): `flip_off/on` (tecla creme, LED redondo
  cinza/vermelho), `flip909_off/on` (tecla clara, pill escuro/laranja),
  `drum808mute/solo_off/on` (7×7, `led_round` verde/âmbar),
  `drum909mute/solo_off/on` (9×9), `bg_mix808`/`bg_mix909` (mesma face do
  `bg_mix303`, `mix_column_bg` partilhado).
- **Layout** (`layout.rs`): `tr808`/`tr909` ganham `flip` + `mute1..11`/
  `solo1..11` (kind `sololed`, arte off por enquanto); 808: flip (12, 30.5),
  mute sobre solo à direita de cada LEVEL (centro+8, y 8/15); 909: flip
  (7.5, 55.5), mute à esquerda do solo sobre cada instrumento (centros em
  `MUTE_X_909`, y 14.5). `mix808`/`mix909` em (538, 395)/(538, 510), 41
  entradas cada (meters 8 e 3, como mixer3/4 do ORB); `mix303` virou
  `mix_column` partilhado. 909: rótulos dos knobs no tamanho do ORB (3.8,
  baselines 26.2/53.2) para os LEDs limparem; caixa AC para (6.2, 15.0) —
  `led_909(0)` → (10.0, 19.2), `layout.tsv` só moveu `tr909.led_AC`
  (97.5, 561.3 → 526.7) — e caixa FLAM para (4.6, 70.0, 20.6, 42.8).
- **`rack.add` mudou de casa** (`fbd4446`): a margem direita da 909 agora é
  a coluna mix909, então o `+` foi para a margem livre da 808 (481, 436);
  `rack_layout::build` usa `row_tops[2]`; teste
  `the_add_button_follows_the_last_band` atualizado (x 551→481, y sem
  módulos 551→436).
- **Commits** (branch `orb-808-909-clone`, push após cada um, nunca main):
  `fbd4446` ui: move the rack + button home to the 808 row's margin;
  `fc38af7` ui: clone the ORB-338X TR-808 and TR-909 art; `580da88` ui: lay
  out the ORB-338X TR-808 and TR-909 rows with MIX.
- **Evidência:** `cargo run -p orb-ui-art -- check`: **399 parts × 3 escalas,
  0 problemas** (era 385, +14 peças); `cargo check -p orb-ui` limpo. Preview
  conferido por olho (`panel_1x.png` + crops 808/909): fileiras industriais
  gunmetal alinhadas com as 303, MIX à direita, teclas FLIP, pares mute/solo,
  caixa AC no topo e FLAM abaixo do FLIP na 909, STEP SEQUENCER laranja na
  808. (O `+` não aparece no preview — a seção `rack` não é pintada nele; o
  `layout.tsv` o tem em 481,436.)
- **Testes (correção, `55620ee`):** a suíte completa mostrou 14 falhas contra
  o baseline 9; as 5 novas eram expectativas que o clone moveu, não
  regressões: `layout_has_every_control` (564→692), `backgrounds_match_the_
  art_generator` (o escritor do tsv não emitia `mix808.bg`/`mix909.bg` — a
  ordem de seções em `tsv()` ganhou-as), `a_modules_dedicated_rack_adds_a_
  band_below_its_band` (x do `+` 551→481), `the_classic_skin_has_the_modern_
  controls` (flip/mute/solo/MIX do clone são modern-only, como os da 303),
  `a_frame_of_the_panel` (975 shapes / 885–920 meshes; orçamentos 680/650→
  1000/950). Re-run completo: **exatamente as 9 pré-existentes** (1
  `part_textures` + 2 `skin` + 6 `wired`). `cargo +nightly-2026-10-18 fmt
  --all --check` limpo; `cargo test -p orb-ui-art` verde (6 passed, 1
  ignored + 3 passed); clippy nativo `-p orb-ui-art -p orb-ui
  --all-targets` limpo. `scripts/qc.sh --ui` NÃO roda nesta VM (sem headers
  ALSA — pré-existente); clippy wasm NÃO roda (sem clang — pré-existente);
  o CI confirma.
- **Gaps registados (não desta frente):** FLIP é só botão — as faces
  `tr808f`/`tr909f` (KIT + PAN + 4 lamps de FX por som, 88 entradas cada) e
  a troca de face são follow-up; fiação — kind novo `sololed`, `mix808`/
  `mix909` → canais 3/4 (alias), `flip`/`mute`/`solo` no modelo,
  `row_of_section` para `mix808`/`mix909` (o controller tem catch-all
  `_ => {}`, então nada quebra antes da fiação); bandas extras via
  `clone_section` não ganham MIX (mesmo gap das 303 extras); `mix303`
  continua fora de `fixed_row` (gap latente pré-existente); o `+` em x=481
  fica à esquerda do centro nas bandas de módulo (margem 456..538 herdada
  da 808).
- **Para o próximo (fiação):** ver o plano, § "Fiação (fora do escopo)" — os
  ids são `tr808.flip`, `tr808.mute1..11`, `tr808.solo1..11`, `tr909.flip`,
  `tr909.mute1..11`, `tr909.solo1..11`, `mix808.*`, `mix909.*`.
## 2026-12-05 (3-M4T1C como 909 — Passos 2 a 6; branch sampler-909-engine)

- **Passo 2 — painel novo + dono do estado** (`59a4547` + `e7f4d92`):
  o tick embaralhado chega ao sampler (`frame` → `Studio` → `Sampler`,
  teste novo; o limite conhecido do motor está corrigido, não é follow-up);
  o painel é a geometria da 909 (366×115, 16 step keys, PATTERN 1–8/BANK/
  SHUFFLE/STEPS, 2 fileiras de knobs) em dark + onda verde, nunca o
  gunmetal+laranja industrial; wave screen mostra o sample inteiro da lane
  seleccionada; LOAD por lane guarda os bytes originais (`SampleRef`) com
  tecto de 16 MiB; o estado vive no documento/modelo
  (`Panel::sampler_patterns`, `sampler_pattern`/`sampler_bank`,
  `sampler_samples`, tabela `SAMPLER_KNOB_BYTES` + `Panel::sampler_params()`);
  a clássica não muda. `frame_cost` subiu de 805 para 846 shapes (teto 680,
  pré-existente, NÃO mexido); `part_textures` continua a falhar 1, com as
  contagens 237 vs 238 (eram 188 vs 189 — o painel cresceu).
- **Passo 3 — rack fixo** (`6161edf`): `rack.add`, o menu Add instrument,
  `App::add_module` e `Cmd::AddModule` sumiram, para todos os kinds. Não
  havia item "Add instrument" na barra de menu (só o menu de contexto do
  espaço vazio + o botão `+`). Duplicar/remover/recolher ficam; duplicar
  uma fileira fixa foi DESACTIVADO (a cópia seria uma máquina nova — o rack
  é fixo), duplicar um módulo fica. Os testes põem os módulos presentes
  directamente (`present_module` + `reset_next_module_id` agora público).
  Contagem de controlos 588 → 587; arte `check` 384 parts × 3 scales, 0
  problemas. Os 2 falhanços de `rack` com as features do CI
  (`a_dedicated_rack_on_a_fixed_row...`, `adding_a_dedicated_rack...`) são
  PRÉ-EXISTENTES (falam no `6f3b889` também: o label do rack tem kind `bg`,
  geometria, por isso `layout().control()` nunca o encontra — bug de teste
  antigo, fora deste trabalho). O falhanço das strips da 808 era regressão
  do Passo 2 (`ondamoler.strip`) e foi corrigido no teste.
- **Passo 4 — chunk SMPL** (`410e0db`): `rbs::Smpl` v1 (32 patterns em
  forma 909 + 33 params + por lane nome/formato/bytes originais),
  `Song.smpl`, parse tolerante, write só quando presente;
  `document::smpl_of` (None com o sampler vazio, para a música antiga
  escrever byte-idêntica), `Panel::apply_smpl`/`clear_sampler` (lane acima
  de 16 MiB é saltada com aviso, nunca falha o load), `adopt_as` descodifica
  cada lane para o player e a wave screen. rbs 40 passed + corpus 4 passed.
- **Passo 5 — exportar `.rbs` padrão** (`6f57514`): File > Export Standard
  .rbs (nativo + web) tira todos os fork chunks (RKIT, RACK, RFXD, RGEN,
  SMPL, OGEN) depois do compose; os 4 dispositivos ficam byte-idênticos
  (teste novo). A acção NÃO existia no código — o plano assumia que sim.
  Também corrigido o typo `into_owned` do LOAD web, achado pelo check wasm.
- **Passo 6 — docs:** `memory/t8-sampler.md` reescrito (motor/painel/
  persistência/exportar); `docs/ui_spec.md` §18 (item de menu + os chunks
  do fork); esta entrada.
- **Gates:** lib orb-ui 234 passed; menu 79 passed (era 78); interaction
  9/23/78 por suite; engine `studio` 44 passed; rbs 40 + corpus 4; fmt
  nightly-2026-10-18 e clippy `-D warnings` verdes (orb-ui, orb-engine,
  rbs); wasm lib check verde. A lista dos 9 conhecidos não cresceu (skin 2,
  wired 6, part_textures 1). `scripts/qc.sh --ui` fica para o parent (VM).
- **Decides para o Elton (plano §9, NÃO decidir por ele):**
  1. **Compatibilidade — A (implementada) vs B.** A: o `.rbse` leva tudo do
     sampler (patterns + samples no `SMPL`); fora do Reborn a parte dele
     some e o resto toca byte-idêntico. B: o `.rbs` padrão dobraria os
     patterns do sampler no slot da 909, sacrificando os patterns da 909
     verdadeira. Recomendação: A. Se ele escolher B, só o Passo 5 muda.
  2. **Tecto do `SMPL`: 16 MiB totais** (precedente T10). Acima disso, aviso
     e a lane fica sem sample; nunca falhar o load.
  3. **Lanes: 11 + AC** (a forma da 909), em vez das 8 actuais.
- **Em aberto (follow-ups, não deste trabalho):** o pattern seleccionado
  do sampler não persiste (o SMPL v1 não o carrega; um load começa no
  pattern 0); o `adopt_as` do plugin retorna antes do apply do SMPL, por
  isso uma música aberta no plugin não carrega ainda o estado do sampler;
  o sampler ainda não tem `midi_event` (canal 5 descartado até à frente do
  sampler, cf. frente MIDI 05/12 08:14).

## 2026-12-05 (3-M4T1C como 909 — Passos 0 e 1; branch sampler-909-engine)

- **Passo 0 — rebase do `sampler-formats`:** cherry-pick de `72c4c99` sobre o
  branch (`2787e38`, só conflito em `memory/state.md`, resolvido mantendo as
  duas entradas). Carregador FLAC/OGG/AIFF-C + WAV/AIFF/MP3 integrado;
  `sampler_formats` 2/2 verde.
- **Passo 1 — motor novo** (`c57086a` + `d63620c`): `studio/sampler.rs`
  reescrito — 11 lanes (BD..RC) + AC, banco 32×194 bytes e params de 33 bytes
  reutilizando `tr909.rs` (`PATTERN_LEN`, `PATTERNS`, colunas `AC..RC`,
  `DEFAULT_PARAMS`); step engine espelhando `Tr909::step` (accent 0.8/2.0,
  colunas em ordem decrescente, flam a re-disparar valores > 2 a 1.5, tick do
  flam `(FLAM*tempo)/700000+1`); 1 `Wave` por coluna, 4 vozes por coluna;
  LEVEL→ganho quadrático (100 = unidade), TUNE→pitch (64 = unidade),
  DECAY→envelope (127 = sem decay); lane sem sample = silêncio, nunca
  síntese. `Mode`/`slices`/`warp`/`gater`/sidechain por lane mortos
  (`markers.rs` e `warp.rs` apagados); `Settings` carrega `sampler_patterns`,
  `sampler_params` e `sampler_pattern` (serde como array de bytes, JSON antigo
  carrega os defaults); caminho de áudio do `Studio` intacto (`sampler_bus`,
  sends, meters, dedicated FX, `replace_settings`); sidechain global do
  `Studio` fica, aplicado à fileira inteira. `app.rs sampler_settings` é só o
  mínimo para compilar (pan do painel antigo; os steps do painel antigo NÃO
  chegam ao motor até o Passo 2).
- **Testes:** 10 testes novos em `studio/sampler/tests.rs`, incluindo a
  igualdade accent/flam contra um `Tr909` vivo (8 casos AC×valor×coluna) e
  lane sem sample = silêncio; `studio` 43/43; engine lib 313; `corpus_golden`
  4/4 (músicas antigas byte-idênticas); `orb-player` verde (inclui o
  round-trip do `Settings` no wire). `cargo clippy -p orb-engine
  --all-targets -D warnings` verde (inclui 1 lint pré-existente corrigido em
  `dedicated.rs`, de `1d0cfc5`); fmt `nightly-2026-10-18` verde.
- **orb-ui:** 37 suites ok, 10 falhas — as 9 conhecidas (1 `part_textures`,
  2 `skin`, 6 `wired`) + `frame_cost::a_frame_of_the_panel` (805 shapes, teto
  680, comentário de 2026-10-30 com 559 shapes): pré-existente na base — o
  único ficheiro de UI que mudou foi `app.rs:sampler_settings`, que o teste
  nem chama (`App::new(Panel::demo())` + `show`); o painel cresceu com o
  clone da 303 (`0d7d8ea`). O teto de 680 shapes está desatualizado; cabe a
  quem tocar no painel rever o teto, não a este passo.
- **Limites conhecidos deste passo:** o shuffle do pattern lê o tick cru
  (o `Studio` não recebe o tick embaralhado — fica para o Passo 2 ou
  follow-up); o painel antigo está mudo até o Passo 2 (patterns vazios por
  defeito); `scripts/qc.sh --ui` completo e o clippy wasm não correram nesta
  VM carregada (gates direccionados acima + relatório honesto). `cargo clippy
  -p orb-ui --all-targets -D warnings` verde.
- **Takeaway para o Passo 2:** o dono do estado (patterns + mapa lane→sample)
  tem de migrar para o documento/modelo; o painel novo é 366×115 com a língua
  do sampler (escuro + onda verde), nunca o gunmetal+laranja da 909.

## 2026-12-04 (Clone ORB-303 — Worker 2, fiação da UI; branch orb-303-clone)

- **O que é:** a fiação dos controles da TB-303 clonada do ORB-338X (Worker 1
  portou arte + layout; este passo liga tudo ao modelo/app). Sem motor, sem
  lógica GENERATE, sem modulação LFO, sem persistência (só estado de UI — a
  persistência é da frente `.rbsx`, ver o merge no fim).
- **Id duplicado resolvido — a FLAG foi renomeada, o knob ficou:**
  `tb303_N.accent` era o knob ACCENT (controlador 7 do motor, `link::controls`,
  save, `wired::param_controls`) e a flag ACCENT. A flag moderna agora é
  `tb303_N.accent_flag` (`crates/orb-ui-art/src/layout.rs`, FLAGS_303; `gen`
  reescreveu só essas 2 linhas do `layout.tsv`). `Panel::press_303` aceita
  `"accent"` (clássica + tecla P + testes de modelo) e `"accent_flag"`.
- **Knobs (`art.rs`):** `KNOBS` 6→9, espelhando `orb-ui-art`: `knob_303`
  30×30→27×27 (cx 15→13.5) + `knob_lfo` 12, `knob_22` 22, `knob_small` 14.
- **LFO (estado de UI, `model.rs`):** `LfoMode { sync, shape }` (sine /
  sample-hold), `lfo_mode: [[LfoMode; 5]; 2]`, `LFO_PARAMS =
  [cutoff, reso, envmod, decay, accent]`; `press_lfo_mode(id, half)` (metade
  esquerda = sync, direita = onda, como o `lfo.rs` do ORB); knobs `*_lfo`
  (default 504 = valor 64 do ORB) e `*_amt` (0) guardam só no mapa de knobs,
  sem evento ao motor; duplo clique volta a 64/0 (`Link::knob_default`).
  `tb303_N.sub` guarda só estado (o motor não tem SUB) — default 0.
- **EDIT STEP:** `Panel::choose_edit_step` + `step_led(k, i)` (play = tocando,
  sel = edição, on = dentro do tamanho, off); clique no `stepled` escolhe o
  passo; pintura `stepled_off/on/play/sel` via `Look::Value` em `part_name`.
  Sem números sobre os LEDs: não existem partes `stepnum_*` (o ORB pinta
  `stepnum_{n}` por cima) — gap de arte, não desta frente.
- **RNDM / GENERATE (só o gancho):** `App::generate_open: Option<usize>` +
  `toggle_generate` (abre/fecha a 303, como o ORB); o controller intercepta
  `tb303_N.generate` e chama o gancho. Nenhum menu é desenhado aqui.
- **Piano:** sem mudança de lógica — as teclas/LEDs já iam por `press_303`
  (nota + flash em pitch mode); o `accent_flag` é o único id novo no caminho.
- **MIX (`mix303_N`, `mix303_target` em `model.rs`):** PAN → `mixerN.pan`,
  level → `mixerN.level` (mensagem 147 do mixer); delay → rack dedicado
  `fx_tb303_N_delay.feedback` (420), dist → `fx_tb303_N_dist.amount` (500),
  pcf → `fx_tb303_N_pcf.amt` (999), comp → `fx_tb303_N_comp.ratio` (500) —
  um parâmetro representativo por efeito, via o `Studio(Edit)` do rack
  dedicado (Passo 5). EQ hi/mid/lo (500) e sends rvrb/cho/fla/pha + `*_b` (0)
  guardam só estado (sem EQ no motor; sem roteamento de segunda instância).
  SOLO: `Panel::solo: [bool; 4]` (só UI — o motor não tem solo);
  `channel_active(c)` = mixer ligado E (nenhum solo OU este soloado). Clicar
  na activity (`chanled`) muta o canal; a tecla C (`ccompkey`) liga/desliga o
  comp dedicado (não há face de COMP para abrir — adaptação desta frente).
  O medidor da coluna lê `mixerN.meter`. Os ids `mix303_*` sem alvo semeiam o
  seu próprio id; os com alvo semeiam o id canónico (coluna e canal lêem um
  só estado); o `held` do arrasto também é normalizado para o id canónico.
- **Kinds novos (`controller.rs`/`skin/svg.rs`):** `lfoknob` arrasta como knob;
  `lfomode` clica por metade; `stepled` clica e escolhe o passo; `chanled` e
  `ccompkey` pressionam; `label` sem entrada. Pintura: `lfoknob` como knob
  (body + pointer); `lfo_mode_{sync}{shape}` (`00..11`); `mix303_1/2` em
  `row_of_section` (fileiras 0/1, como o gerador de arte).
- **Testes atualizados (geometria do Worker 1 + esta fiação):** `layout`
  424→564 controles; `every_control_has_a_part_for_its_state` (564, `lfoknob`
  composto); `the_tall_panel_grows_its_rows` (tune 198.5/183 27×54,
  `bg_tr909` 518); `the_focused_skin_holds_one_row` (808: 592×115,
  `bg_tr808` 518); `interaction` (wave 200,205.5 24×11; `accent_flag`;
  `mix303_*` nas fileiras 0/1); `classic` (filtro do clone + `accent_flag`↔
  `accent` na sonda); `wired` (`accent_flag`, `stepled2` no lugar de `step`,
  `tb303_N.sub` em OTHER); `rack_layout` (cutoff do clone 254.5,749.0 /
  recolhida 254.5,198.0; banda dedicada 42 controles — o `fg` do PCF conta);
  `model` (`rest_led` só existe na clássica — `led_303_*` — e a moderna usa
  `led_8_*`; `switch_position` vale para qualquer `*_pcf.mode`, não só
  `pcf.mode`); `layout` (`panel_bg.bg` atravessa os cortes como o `panel`).
  Correção fora do escopo, mas necessária para compilar o binário `menu`:
  `document::compose` ganhou o 6º argumento (`dedicated`) e o `menu.rs`
  ainda chamava com 5 — os 4 sítios ganharam `&[]` (sem racks dedicados).
- **Evidência (VM, `PATH=$HOME/.cargo/bin`, `CARGO_INCREMENTAL=0`,
  `CARGO_BUILD_JOBS=1`):** `cargo check -p orb-ui-art -p orb-ui` limpo;
  `cargo run -p orb-ui-art -- check`: **385 parts × 3 escalas, 0 problemas**,
  exit 0 (só as 2 linhas do `accent_flag` mudaram no `layout.tsv`);
  `cargo +nightly-2026-10-18 fmt --all --check` limpo; lib **198 passed, 0
  failed, 1 ignored**; `interaction` 23/23, `classic` 9/9, `wired` 12/12,
  `menu` 78/78, `keyboard` 12/12, `tall_window` 16/16, `pattern_editor` 2/2.
  Clippy: wasm `--lib` limpo (4 erros meus no caminho — `int_plus_one`,
  `collapsible_if`, 2× `manual_range_contains` — corrigidos); nativo `-p
  orb-ui -p orb-ui-art --all-targets` limpo (4 `clone_on_copy` pré-existentes
  nos testes de `document.rs`, corrigidos — `DedicatedFx` é `Copy`); wasm
  `--all-targets` em `-p orb-ui` NÃO roda nesta VM (falta o `clang` para o
  `ogg_next_sys` — pré-existente, ver a entrada do Passo 3; o `clippy_wasm`
  do `qc.sh` é em `-p orb-web`).
  Restam as 3 falhas pré-existentes do baseline, confirmadas por `git stash`
  no HEAD `5dd7e27` (falham sem as minhas mudanças também): `skin` 2/2
  (`transport.playing` nas skins de teste) e `part_textures` 1
  (`the_textures_of_a_size_left_behind_are_dropped`, 231 vs 232 — a
  `bg_panel` de ecrã inteiro tirou o tile do desk do resize). As 6 `wired`
  do baseline antigo passaram (eram geometria do Worker 1, corrigida aqui).
  `scripts/qc.sh --ui` NÃO roda nesta VM (sem headers ALSA — pré-existente);
  o CI confirma.
- **Gaps registados (não desta frente):** sem arco de valor nos knobs (o ORB
  pinta o arco vermelho em runtime; sem conceito no `compose()`/skin); os
  `rvrb/cho/fla/pha` + `*_b` sobrepõem-se nas mesmas coordenadas da MIX
  (o ORB mostra-os por slot — sobre-impressão visual até haver slots); a
  escolha delay→feedback / dist→amount / pcf→amt / comp→ratio é desta frente
  (um parâmetro por efeito) — confirmar com o Elton; a tecla C a ligar o comp
  em vez de abrir a face é adaptação (não há face de COMP no Reborn).
- **Merge com o main (nota para o pai, NÃO feito aqui):** o main avançou
  entretanto — GENERATE + `.rbsx` (OGEN) integrados em `f2315ee` (23:25,
  "ui: .rbsx song compatibility (OGEN chunk) + GENERATE port"). Este branch
  parte de `ad31989` e divergiu (7 vs 5 commits). No merge: o menu GENERATE
  do main deve ler `App::generate_open` (o gancho desta frente); o OGEN deve
  persistir `Panel::lfo_mode` + os valores `tb303_N.*_lfo/_amt` + `solo` —
  verificar se a frente `.rbsx` já tem o seu próprio estado de LFO (possível
  duplicação a resolver no merge). Não dei `pull`/merge — decisão do pai.
- **Commit:** `ui: wire the ORB-338X TB-303 clone controls` (`56b00b1`, 17
  arquivos, push do branch `orb-303-clone`, nunca main).
- **Para o próximo:** nada pendente nesta frente além do merge acima; a
  persistência (`.rbsx`/OGEN) e o menu GENERATE são das outras frentes.

## 2026-12-04 (Clone ORB-303 — Worker 1, arte + layout; 4 fundos aprovados)

- **O que é:** port da ARTE + LAYOUT da TB-303 do ORB-338X para o Reborn
  (branch `orb-303-clone`, worktree `Reborn-338-orb-303-clone`), mais os 4
  fundos de painel aprovados pelo Elton (303, 808, 909, moderno). Só
  `crates/orb-ui-art` (parts/layout/svg) + `assets/ui` gerados + plano/state.
  Sem `crates/orb-ui`, sem motor, sem lógica GENERATE/LFO, sem persistência
  (a fiação é do Worker 2, depois; a persistência é da outra frente).
- **Decisões do plano** (`memory/orb-303-clone-plano.md`): 11 vertical (fileiras
  empilhadas, y 165/280, largura 518, MIX dentro de cada fileira); 12 painel
  metálico com malha; 13 fundo da 303 aprovado
  (`~/workspace/your_files/fundo-painel-303.svg`, 366×115, script
  `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py`); 14 mais três
  fundos aprovados (808 preto brilhante, 909 cores originais, moderno
  624×740, script `fundos_808_909_moderno.py`). **Reversão (Elton 22:08, NÃO
  desta frente):** a decisão 6 (só RGEN, nunca .rbsx) foi revertida — o sistema
  também será compatível com .rbsx; isso é da frente de funções.
- **303** (`bg_tb303`, 518×115): metal escovado (gradiente #e3e5e9→#c9cbd1→
  #b3b6bc→#c6c9ce + sheen) + micro-malha 6×6 + grade perfurada meshBold 10×10
  + ticks ao redor dos 6 knobs + parafusos; rótulos nos tamanhos do fundo
  (knobs 6.5 bold, RATE 4.5, EDIT STEP 5.5 bold). Layout ORB re-derivado:
  79 entradas por 303 (knobs passo 56, LFO RATE/AMT + modo, 16 stepled,
  RNDM, pitch/clear, 13 teclas + 5 flags) + coluna MIX (`mix303_1/2`, 41
  entradas, 70×115 em x 538) — `mix303`, não `mixer`, para não colidir com os
  canais do mixer do topo. Novas partes: `knob_lfo` 12, `knob_22` 22,
  `knob_small` 14, `lfo_mode_*`, `stepled_*`, `btn_rndm/clear/pitch/flag`,
  `key_*_pressed/scale`, `mix303_parts`.
- **808** (`bg_tr808`, 366→518×115): preto metálico brilhante (gradiente
  #2a2c30→#0b0c0e→#1e2023→#101112 + gloss + micro-malha branca) + parafusos +
  "STEP SEQUENCER" sobre os steps. Rótulos no esquema do ORB (LEVEL no topo,
  TONE/TUNE/DECAY abaixo das fileiras) — ver desvios. Correção junto: o rótulo
  da fileira 2 do SD dizia TUNE, o knob é `sd_tone` — agora TONE (ORB+fundo).
- **909** (`bg_tr909`, 366→518×115): creme original (#ede9df→#dcd9d0→#c6c1b4
  + sheen + micro-malha) + parafusos + grade à direita (487,28,28,40).
  Rótulos escuros `#1b1c1e` (a tinta clara antiga era do fundo escuro).
  Chips e rótulos dos knobs mantidos (esquema do ORB) — ver desvios.
- **Moderno** (`bg_panel`, 624×740, parte nova): navy #262a31→#1d2127→#14171b
  + micro-malha + faixa teal #3b8a8f com REBORN 338 + linha laranja #f08a24
  + 4 faixas de grade nas fileiras (165/280/395/510) + parafusos. Seção nova
  `panel_bg` (0,0,624,740), primeira na ordem — a skin pinta todo `bg` em
  ordem (`skin/svg.rs:65`), então ela vai atrás de tudo. A fiação na skin
  moderna (se ela já a consome) é do Worker 2 / frente de skin, não daqui.
- **Adaptação (método):** os 4 fundos foram re-derivados no Rust a partir dos
  parâmetros dos scripts (cores, patterns, posições) — NÃO esticados, e os
  SVGs aprovados em `~/workspace/your_files/` NÃO foram reescritos (são o
  registro aprovado). Todos os rótulos saem como outlines Inter (zero
  `<text>` nos 4 fundos — o build exige; `text()` já converte).
- **Desvios e gaps (decisões desta frente, para o Elton/parent julgar):**
  (1) 303: a grade do fundo (70,62,165,24) cai onde vai o papel do piano —
  portada sobre o papel, centrada nas nossas teclas (93.5,62,165,24), visível
  nos vãos entre as teclas pretas; não há outro lugar visível na fileira.
  (2) 303: os nomes das notas do fundo são espaçados uniformes (10.5) e erram
  de F em diante (falta o vão E–F) — mantidos os nossos, nos centros reais
  das teclas; os nomes das flags do fundo (y 96) cairiam sobre as teclas —
  mantidos os nossos (y 109.2). (3) 303: a colisão EDIT STEP × 4º RATE do
  fundo NÃO existe na nossa geometria (RATE em 38.8, EDIT STEP em 59.2).
  (4) 808: os nomes creme no topo do fundo duplicariam as pills da legenda e
  colidiriam com a fileira LEVEL — omitidos; o esquema de rótulos do ORB foi
  mantido (o acabamento preto brilhante é o que o fundo traz). (5) 808: o
  fundo traz o rótulo FLIP, mas a nossa 808 NÃO tem o controle `tr808.flip`
  (o ORB tem, em (12,30.5) local) — rótulo omitido; o controle é gap da
  frente de funções/Worker 2. (6) 909: o fundo traz 12 colunas uniformes
  (21 px), mas a nossa 909 tem 11 canais de level (CH+OH partilham o `hh_level`)
  em grupos de 42 px (chips) — mantidos chips + rótulos dos knobs; o título
  laranja TR-909 e o "STEP SEQUENCER" do fundo não têm lugar livre (o topo
  são os chips; a fileira dos nomes é y 74..82) — omitidos. A fileira de nomes
  do fundo (um nome por coluna) também está errada contra o próprio ORB (dois
  knobs por tambor). (7) Moderno: as 4 faixas do fundo (120/300/480/660) não
  alinham com as nossas fileiras (165/280/395/510/625) — re-derivadas para os
  topos das 4 fileiras de máquinas; na composição clássica as placas opacas
  as cobrem (só aparecem onde não há placa — hoje, em nenhum lugar — ou com
  fileiras recolhidas na skin moderna).
- **Evidência:** `cargo check -p orb-ui-art` limpo; `gen` escreveu 387 arquivos
  (era 386, +1 `bg_panel`); `layout.tsv`: `tb303_1/2.bg` 518×115 em (90,165/280),
  `mix303_1/2.bg` 70×115 em (538,165/280), `tr808.bg`/`tr909.bg` 518×115 em
  (90,395/510), `panel_bg.bg` 624×740 em (0,0); `cargo test -p orb-ui-art --lib`
  1 passed; testes de integração `art` 5 passed (sem o de render); `cargo
  +nightly-2026-10-18 fmt --all --check` limpo; `cargo run -p orb-ui-art --
  check`: **385 parts × 3 escalas, 0 problemas, exit 0**. Preview conferido por
  olho (`assets/ui/preview/panel_1x.png` + crops): 303 metálica com malha e
  grade atrás do piano, 808 preta brilhante 518, 909 creme 518 com grade à
  direita, sem colisão EDIT STEP × RATE.
- **Commit:** `ui: clone the ORB-338X TB-303 art and layout` (`66de4da`, 78
  arquivos, push do branch `orb-303-clone`, nunca main).
- **Para o Worker 2 (fiação, não feito aqui):** `crates/orb-ui/src/art.rs` tem
  seu próprio `KNOBS: [KnobDesign; 6]` e `knob_design(part)` dá panic em nome
  desconhecido — adicionar `knob_lfo`, `knob_22`, `knob_small` e atualizar
  `knob_303` 30×30 → 27×27 (cx 15 → 13.5). Id duplicado fiel ao ORB:
  `tb303_1.accent` é o knob ACCENT e a flag ACCENT (idem `tb303_2`) — desambiguar
  por kind/posição ou renomear um. Kinds novos sem handling em `controller.rs`/
  `behavior.rs`: `lfoknob`, `lfomode`, `stepled`, `chanled`, `ccompkey`, `label`.
  Sem arco de valor nos knobs (o ORB pinta o arco vermelho em runtime; nosso
  `compose()`/skin não tem o conceito) — delta visual conhecido. Removidos do
  layout da 303 mas referenciados em `model.rs`: `edit_step`, `back`, `step`,
  `rest_led` (a lógica é por id, os testes de modelo devem passar; os testes
  de skin/wired que clicam nessas coordenadas mudam — escopo do Worker 2).
  `tr808.flip` não existe no nosso layout (ver gap 5). `bg_panel` precisa ser
  consumida pela skin moderna (orb-ui) se ela ainda não pinta `bg` genérico.
- **Caveats:** a suíte `orb-ui` NÃO roda nesta VM (sem headers ALSA — limitação
  pré-existente); o baseline da QC é 9 falhas pré-existentes (1 `part_textures`
  + 2 `skin` + 6 `wired`) e não pode crescer — o CI confirma. Músicas antigas
  byte-idênticas (nada no motor foi tocado).

## 2026-12-04 (APK híbrido — retomada)

- **Esqueleto commitado** (`android: hybrid APK skeleton`, `26de81f`): o
  projeto Android do agente 1 (Gradle, `MainActivity.java` com WebView em
  tela cheia para `https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern`,
  manifest, ícones da fênix) + `.gitignore` (local.properties, `.gradle/`,
  build, apks). Corrigido antes do commit: o README afirmava uma validação
  no celular do dono que nunca aconteceu — nenhum APK tinha sido construído.
- **SDK instalado por download direto (não pelo apt/sdkmanager):** o
  `apt-get update` travou (6+ min sem sair do lugar) e o `sdkmanager` falha
  em `HttpURLConnection.doTunneling` (o proxy de egresso quebra o HTTP do
  Java); o `curl` passa pelo proxy sem problema. JDK 17 Temurin baixado do
  Adoptium (`~/Android/jdk-17`, 17.0.21.1); pacotes baixados com `curl` de
  `dl.google.com` e descompactados à mão em `~/Android/Sdk`
  (`platforms;android-34` ext12, `build-tools;34.0.0`, `platform-tools`
  37.0.3 — os zips trazem um diretório extra no topo, mover o conteúdo um
  nível acima). Proxy sem autenticação para o Gradle em
  `~/.gradle/gradle.properties` (só host/porta, sem credencial).
  `android/local.properties` aponta `sdk.dir=$HOME/Android/Sdk`
  (gitignorado). Comandos em `android/README.md`.
- **Pendente:** o `gradle wrapper` falha com "Could not receive a message
  from the daemon" (o daemon morre ao iniciar; `org.gradle.daemon=false`
  está em `~/.gradle/gradle.properties`). Próximo passo: descobrir por que o
  daemon morre (log em `~/.gradle/daemon/8.7/`) ou rodar com `--no-daemon`
  e compilar o APK debug.
- **Decisão do dono (04/12 09:14): o redesenho da Fase 1 entra JUNTO na
  web E no APK.** Como o APK híbrido carrega o app publicado ao vivo, o
  redesenho entra nos dois com um só deploy — NÃO embutir cópia congelada
  do app web no APK nesta v1; a WebView tem que carregar sempre o site
  publicado, para o APK acompanhar o redesenho automaticamente.
  Registrado em `android/README.md` e aqui.
- **APK debug construído e verificado** (branch `android-hybrid-apk`,
  `app/build/outputs/apk/debug/app-debug.apk`, 255.457 bytes):
  `apksigner verify` OK; `aapt dump badging`: pacote
  `lab.esaaraujo.reborn338`, versionCode 1, versionName 1.0, sdk 24,
  target 34, label "Reborn 338", activity lançável `MainActivity`,
  `classes.dex` presente, ícones da fênix embutidos. Build SEM Gradle
  (`android/build-apk.sh`, aapt2 + javac + d8 + zipalign + apksigner) —
  o Gradle não funciona nesta VM (o daemon dele usa TCP em 127.0.0.1 e
  o sandbox intercepta o TCP de processos JVM; provado com um teste de
  socket em Java que recebeu "muse: Other TCP ..." no lugar dos bytes).
  Dois consertos no caminho: o manifest precisa do `package` (o aapt2
  não tira do namespace — cópia gerada no build, original intacto) e o
  `javac` precisa de `-encoding UTF-8` (o comentário da MainActivity
  tem um travessão). Instalação e primeiro uso no celular do dono ainda
  NÃO validados — sem emulador/dispositivo nesta VM; validar após o
  primeiro build (ver `android/README.md`).
## 2026-12-04 (sampler: formatos de importação do 3-M4T1C)

- **Ordem do dono** (04/12 08:14): testar o sampler carregando samples de WAV,
  REX, AIFF, MP3 e outros. Branch `sampler-formats` (não empurrar ao main — o
  principal integra; o hash fica no commit do branch).
- **Matriz medida** (fixtures sintetizadas, seno 440 Hz, 0,25 s, em
  `crates/orb-engine/tests/fixtures/sampler/`, 31 arquivos, 780 KB; teste
  `crates/orb-engine/tests/sampler_formats.rs`, 2 testes): WAV PCM 8/16/24/32
  bit + float 32/64, mono/estéreo, 8–192 kHz, com LIST e WAVE_FORMAT_EXTENSIBLE
  — OK; AIFF 16/24 + float 32 — OK; MP3 CBR/VBR/mono/48k — OK; FLAC 16/24 e
  OGG Vorbis — NÃO carregavam (feature symphonia ausente), agora OK; OGG traz
  ~800 frames (~18 ms) de padding do encoder sem trim gapless — documentado,
  não cortado. AIFF-C: `NONE`/`sowt`/`fl32` — NÃO carregavam (só `FORM`/`AIFF`
  era aceito), agora OK. WAV µ-law/ADPCM recusado (`Compressed WAV is
  unsupported`); AIFF-C comprimido recusado (`Compressed AIFF-C is
  unsupported`); Opus/M4A/AAC recusados nativamente (o browser decodifica na
  web); REX2 NÃO SUPORTADO (ver abaixo).
- **O que mudou.** `crates/orb-engine/Cargo.toml`: symphonia ganha as features
  `flac`, `ogg`, `vorbis` (o probe ignora o hint — `probe.rs` recebe `_hint` —
  então a detecção é por magic/marcador e nada mais precisa mudar no probe).
  `crates/orb-engine/src/studio/mp3.rs` renomeado para `symphonia.rs`
  (doc + mensagens `MP3 ...` → `Audio ...`, prefixo do erro inclui os novos
  formatos). `audio_file.rs`: `FORM`/`AIFC` aceito; COMM lê o tipo de compressão
  (`NONE`/`twos`/`in24`/`in32` big-endian, `sowt` little-endian, `fl32`/`fl64`
  float; outro → erro). `orb-ui/src/app.rs`: filtro do diálogo nativo ganha
  `aifc`, `flac`, `ogg`, `oga`. `orb-ui/src/web.rs`: o drop da web tenta o
  decoder nativo primeiro para `flac`/`ogg`/`oga`/`aifc` (fallback ao browser
  se falhar); o browser continua decodificando m4a/aac/opus/webm.
- **REX2 NÃO SUPORTADO — motivo.** Formato proprietário da Propellerhead/Reason
  Studios; o áudio usa o codec proprietário DWOP (DPCM com bit stuffing,
  preditor de 4 estados, estéreo como Left + Delta). A especificação foi
  "aberta" em 2012 só via SDK sob licença, não há decoder aberto: libsndfile
  tem só um stub não implementado (`src/rx2.c`, `SFE_UNIMPLEMENTED`); não há
  crate Rust nem suporte no symphonia. O único decoder aberto conhecido é o
  **chirashi** (Go, MIT, github.com/g-lok/chirashi, reverso do DWOP, bit-perfect
  vs o SDK) — portar o DWOP para Rust é um projeto próprio de engenharia
  reversa, fora do escopo. Caminho para o Elton: converter `.rx2` para WAV
  antes (`chirashi loop.rx2 -o loop.wav`, ou ReCycle/Reason). Registrado em
  `docs/ui_spec.md` (§19, "Sample import formats") e no teste (fixture
  `rex2-fake.rx2` cobre só o caminho de recusa).
- **Takeaway:** o decode do sampler é `Wave::decode` (WAV/AIFF à mão, resto via
  symphonia) e o erro que o usuário vê é o prefixo `Choose a valid WAV, AIFF,
  FLAC, OGG or MP3: ...` — qualquer formato novo entra por feature do
  symphonia + fixture na matriz, nunca por aceitar extensão no diálogo.

## 2026-12-04 (Módulo 5 — rack modular UI, início)

- **Ordem do dono** (03/12 22:35 e 22:51): a skin terminou (item 5, `ba69e3d`); prosseguir
  para o Módulo 5 sem esperar nova ordem, até finalizar. Plano:
  `memory/rack-interaction-plano.md` (1.443 linhas, escrito no HEAD `8ebc71a` —
  os números de linha dele estão desatualizados; re-verificar cada âncora no
  código atual antes de usar) + ROADMAP T9. Passos: 1 layout dinâmico (cursor
  de Y) → 2 menus + botão `+` → 3 collapse → 4 slot genérico MIDI/áudio
  (engine) → 5 rack dedicado → 6 editor de pattern por plugin → 7 slot VSTi
  → 9 entrega. O host VST3 (§7 do plano) já tem spike provado (T10 Fase 0,
  merge `7f2c4a0`, crate `orb-vst3-host`, Dexed 1.1.1) — o §7 do plano está
  desatualizado nesse ponto. Um commit por item, push direto ao main (ordem
  do dono). Flag `rack-modular` (declarada em `4514cb2`, nada ligado) é a
  desta fase.
- **Decide — Passo 0 do plano (7, registradas; nenhuma trava o trabalho, segue
  a recomendação do plano):** 1. VSTi no menu antes do host integrado: mostrar
  desabilitado ("VSTi (next phase)") até o slot com host pousar; depois, o
  item abre o seletor de `.vst3`. 2. Botão direito sobre um controle NÃO abre
  o menu do módulo — só no fundo/placa da fileira fora dos controles.
  3. Ordem do rack dedicado: PCF → Delay → Dist → Comp. 4. Botões do mixer
  com dedicado presente continuam no Master (i). 5. Host VST3 v1 sem
  isolamento de processo (in-process). 6. Nomes de exibição dos módulos
  derivados (kind + ordem + nome do plugin), não editáveis. 7. Mixer na faixa:
  4 ou 5 canais — pergunta da skin, fora deste trabalho (passos 1–4 não tocam
  na faixa).
- **Baseline:** `cargo test -p orb-ui --no-fail-fast` no main tem as 9 falhas
  pré-existentes (1 `part_textures` 188 vs 189 + 2 `skin` + 6 `wired`, Round 5)
  — o Módulo 5 não pode aumentar essa lista. (Linha de base re-confirmada
  2026-12-04 antes do Passo 1: os mesmos 9 nomes.)
- **Passo 1 — layout dinâmico (`ui: dynamic rack layout (Module 5, Passo 1)`):** o cursor de Y. Novo
  `crates/orb-ui/src/rack_layout.rs`: `build(base, modules)` clona a fileira
  fixa de cada módulo (seção da máquina + barra de pattern, seção e ids
  retargetados, y deslocado), 115 por banda; a fileira do painel cresce e as
  madeiras escalam com ela. O filtro de clone deixa fora strip, select, mark,
  focus, row, logo e modview (uma strip/select/mark de módulo corromperia os
  passos/instrumento da máquina fixa; o foco fica nas 5 fileiras base).
  `SvgSkin::from_rows` (o `new` virou parse + `from_rows`). `App` reconstrói
  a skin moderna quando o rack muda (`rack_layout` guarda o último; a clássica
  não tem bandas) e o tall fit desliga com módulos (ele estica só as 5
  fileiras base). A janela NÃO cresce com o rack: o painel encolhe para caber
  (o `fit` existente) — redimensionar a janela/editor para a altura viva fica
  para depois (`embed::window_height`, `orb-plugin` `DEFAULT_SIZE`). `Panel::ensure_controls` (os defaults do `new` extraídos
  para `control_default`; o switch da 808 vale para `tr808_*` também) semeia
  os controles novos (knob de módulo começa em 500, não 0). Guardas no
  `Panel`: `press`, `toggle_on`, `look` (grid), `led_lit` e `step_look`
  ignoram `pattern5+` e `tb303_3+` — sem elas, um botão de módulo reescrevia
  a fileira da 909 e uma tecla de módulo, a segunda 303. `Cmd::AddModule` /
  `DuplicateModule` / `RemoveModule` (atrás da flag `rack-modular`) +
  `App::add_module` / `duplicate_module` / `remove_module`; o sampler e o
  VSTi não têm banda ainda (o sampler não é adicionável; a do VSTi chega no
  Passo 7). Testes: `crates/orb-ui/tests/rack.rs` (5, com a flag) + 1
  unitário em `model.rs` (os guardas). Limitação conhecida: com módulos, o
  painel não estica em janela alta (letterbox); o crossfade de troca de tema
  usa a skin moderna base (sem bandas) enquanto o tema é clássico.
- **Passo 2 — menus + botão `+` (`ui: modular rack menus (Module 5, Passo 2)`):** botão
  direito no rack abre o menu Add instrument e no módulo abre o menu dele; o `+`
  abre o mesmo menu Add. Arte: parte nova `plus` (32×32, `+` âmbar `#f6a25c`,
  `orb-ui-art/src/parts.rs`) + controle `rack.add` na tabela base (seção `rack`,
  kind `rackadd`, 551,551,32,32 — a margem direita livre da fileira da 909; a da
  sampler está ocupada pela sua placa PCF), 423→424 controles; a clássica filtra
  `rack.*` sem mudar de geometria. O `+` acompanha o fim do rack
  (`rack_layout::build` move-o para a última banda, 551,última+41) e os testes
  de adicionar instrumento passam nas duas skins (o `+` só existe na moderna;
  na clássica o add vem do menu de fundo). Menus em `crates/orb-ui/src/rack_menu.rs`
  (novo, atrás da flag): `Popup::menu` no `+` (clique primário, ancorado ao botão)
  e `Response::context_menu` no fundo e nas bandas (secundário, na posição do
  ponteiro); o Add tem os 5 itens + contador (`N of 8 slots used` / `Rack full
  (8 modules)`), sampler e VSTi desabilitados (o segundo sem casa; o VSTi até o
  slot com host, Passo 4); o menu do módulo tem os 6 itens (Duplicate, Remove,
  Add dedicated FX rack e Collapse desabilitados até os Passos 5/3, Pattern
  editor, Load mod/kit); o da fileira fixa duplica a máquina como módulo e tem
  Remove desabilitado, Pattern editor abre o editor fixo, Load mod/kit
  desabilitado (as fixas mantêm o kit da música). `App`: `next_module_id`
  (nunca reutiliza id removido; reset em `adopt_as`/`fresh`/refresh do plugin),
  `rack_bands` (bandas da última skin construída), `rack_menu_target`,
  `kit_target`, `rack_menu_hits` (acessor `rack_menu_hit`, como `browser_hit`) +
  `skin_size`/`skin_control_rect` (a janela do Harness acompanha o rack);
  Add/Duplicate/Remove marcam `doc.modified` e chamam `studio_start()` (sem
  link, no-op). `Cmd::LoadKitForModule(u32)`: abre o browser de mods e a escolha
  escreve `spec.kit` com o nome INFO (nunca o nome do ficheiro), via `chosen`
  e via `Picked::Mod` na web; cancelar limpa o alvo. Com a flag desligada o `+`
  some: o `compose` não o embute no `panel.svg` (é pintado vivo pela skin) e
  `App::hidden` esconde-o — o build estável não mostra como adicionar
  instrumentos. Desvios do plano: as áreas de fundo/banda vão ANTES do
  `panel_input` (o egui dá o clique ao widget adicionado por último; o "depois
  do panel_input" do plano poria o fundo por cima e roubaria o clique de todos
  os controles); o `+` não guarda posição — usa `Popup::menu` nativo; sem menus
  de rack com o foco aberto. Testes: `crates/orb-ui/tests/rack_menu.rs` (11,
  com a flag; add nas duas skins) + 1 unitário em `rack_layout.rs` (o `+` segue
  a última banda). Gates: fmt nightly ok; clippy wasm ok; clippy `-p orb-ui`
  com as 4 flags ok; engine ok (313 + suítes); `orb-ui-art` ok; `orb-plugin`
  check ok; `cargo test -p orb-ui --features rack-modular --no-fail-fast`
  exatamente as 9 falhas pré-existentes (lib 192, `rack` 5/5, `rack_menu` 11/11,
  clássica 9/9) e sem a flag as mesmas 9 (lib 189); `qc.sh --ui`: fmt, clippy_wasm
  e engine ok, ui vermelho só no `part_textures` conhecido (como no main). A
  suíte pede a aprovação de rede `esaaraujo-lab.github.io` (o teste do menu que
  aperta Cmd+Shift+Y → Open Random busca o índice publicado): pedida 3 vezes
  (07:38:59, 07:58:36 e 08:32:31 UTC), as 3 expiraram sem resposta e as suítes
  terminaram offline; "Always allow" para esse host deixaria as próximas
  corridas buscar o índice ao vivo. Próximo: Passo 3 (collapse).
- **Passo 3 — collapse (`ui: modular rack collapse (Module 5, Passo 3)`):** botão
  direito no módulo ou na fileira fixa → Collapse (o item do menu do Passo 2,
  habilitado neste passo; o rótulo vira Expand quando recolhido) e o botão da
  barra recolhe/expande também. A fileira vira uma barra de 24 px com o nome da
  máquina, o número dela e o nível do mixer; expandir restaura a placa. Só de
  sessão: não marca `doc.modified`, não vai para o `.rbse`, e uma música nova
  começa expandida. Arte: partes novas `bar_303`/`bar_808`/`bar_909`/`bar_s3m`
  (592×24, `header()` com o gradiente `gHdrMix` e o nome em Inter Bold 12, título
  em x=44 — depois do botão) + `collapse_arrow` (16×16, ▸ âmbar `#f6a25c`, o
  mesmo do `+`), `orb-ui-art/src/parts.rs` (`collapse_bar`, registrado em
  `all_parts`); `gen` + `check` ok (329 parts × 3 escalas, 0 problemas). Layout:
  `rack_layout::build(base, modules, collapsed)` com `Owner = Fixed(usize
  0..=4) | Module(u32)` e `COLLAPSED_H = 24`; o cursor de Y reconstrói as
  fileiras fixas (expandida 115, recolhida 24) e as bandas; a fileira recolhida
  emite só a barra (bg + botão `collapse` + displays `index` e `level` — a
  banda de módulo não tem `level`, sem canal de mixer até a Fase 1) e mantém a
  sua área `row` redimensionada para 24 px, para o menu continuar a achar a
  fileira; as fileiras abaixo sobem 91 e a altura viva cai 91 por recolhida; o
  `+` continua no fim do rack (centrado na banda: +41 numa de 115, −4 numa de
  24). `App`: `collapsed` + `collapsed_layout` (o rebuild dispara quando o
  conjunto muda), `toggle_collapse`, `is_collapsed_row` (só na moderna),
  `owner_for_section`, `nearest_visible_row`; `reset_next_module_id` limpa o
  recolhido (a música recarregada começa expandida), `remove_module` tira o
  satélite do módulo, `set_theme` invalida o layout (o recolhido sobrevive à
  troca de tema); o foco do teclado (`panel.focus`) e o modo foco (`App.focus`)
  migram para a fileira visível mais próxima (acima, senão abaixo) quando a
  sua recolhe; o fit alto desliga com qualquer recolhida (`stretchable =
  modules.is_empty() && collapsed.is_empty()`); `focus_click` e `focus_toggle`
  ignoram fileiras recolhidas. `Cmd::ToggleCollapse(Owner)` (`menu.rs`) e o
  braço `"collapse"` no `controller.rs` (nunca `Panel::press` — o botão não é
  um controle da máquina); `Panel::display` ganha `level` (o fader do mixer da
  fileira, `mixer1..5.level`) e `index` (o número final da seção: `tb303_3` é
  a terceira 303 — o nome derivado kind+ordem da Decide 6 do Passo 0). Menu:
  `FixedRow::row()` e `MenuTarget::owner()`; o Collapse é moderno-só (na
  clássica fica desabilitado, plano §2.3). Desvios do plano: o mini-medidor vivo
  na barra ficou fora (duplicaria o id do medidor do mixer; só o número);
  `focus` (a barra fina de foco) some com a placa recolhida. Testes:
  `crates/orb-ui/tests/collapse.rs` (6, com a flag: fixa recolhe/expande pelo
  menu e pelo botão, banda de módulo move o `+`, foco migra, só-de-sessão e
  troca de tema, clássica sem collapse, fit alto desligado) + 2 unitários em
  `rack_layout.rs` (fileira e banda recolhidas). Gates: fmt nightly ok; clippy
  wasm lib ok (default e com `rack-modular`); clippy `-p orb-ui --all-targets`
  com as 4 flags ok; engine ok; `cargo test -p orb-ui --features rack-modular
  --no-fail-fast` exatamente as 9 falhas pré-existentes (lib 194, `rack` 5/5,
  `rack_menu` 11/11, `collapse` 6/6, clássica 9/9) e sem a flag as mesmas 9 (lib
  189); `orb-ui-art` ok (329 parts × 3 escalas, 0 problemas); `qc.sh --ui`:
  fmt, clippy_wasm e engine ok, ui vermelho só no `part_textures` conhecido
  (como no main). Nota: o clippy wasm `--all-targets` em `-p orb-ui` não roda
  nesta VM (falta o `clang` para o `ogg_next_sys`, e o bin desktop não compila
  para wasm32 — os dois pré-existentes, conferidos no main limpo); o
  `clippy_wasm` do `qc.sh` é em `-p orb-web`, não em `-p orb-ui`. A suíte pede
  a aprovação de rede `esaaraujo-lab.github.io` (o teste do menu que aperta
  Cmd+Shift+Y → Open Random busca o índice publicado): pedida de novo nas duas
  corridas completas desta sessão e expirada sem resposta nas duas, sem
  retentativa; as suítes terminaram offline. Próximo: Passo 4 (slot genérico
  MIDI/áudio, engine).
- **Passo 5 — rack dedicado de FX (em andamento, gates pendentes):** o rack
  dedicado por instrumento existe: engine (`crates/orb-engine/src/studio/
  dedicated.rs`: `DedicatedFxSettings/State/Spec`, `OwnDist/CompSettings`,
  PCF → Delay → Dist → Comp em série no bus, antes dos inserts partilhados;
  `Frame.dedicated` + `dedicated_state`, `set_dedicated`, `block_taps` com
  `frames_per_step`; sampler ganha `own_dist`/`own_comp` em
  `SamplerBusSettings`/`Bus::route`) + `rbs` (`Rack::VERSION = 2` com flags
  por entrada — bit 0 dedicado, bit 1 padrões de plugin → Unknown — +
  level/pan; `Rfxd` v1 só para os 4 fixos + sampler; ordem de escrita RKIT,
  RACK, RFXD) + UI (`rack_layout::build` com banda `fx_bands` 592×115 abaixo
  da fileira, `Panel::apply_dedicated`/`dedicated_fx`, menu "Add/Remove
  dedicated FX rack" habilitado nas duas skins, `App.dedicated_fx`,
  `Cmd::ToggleDedicatedFx`, `document::dedicated_fx_of`/`rack_of`/`rfxd_of`/
  `compose`) + arte (`bg_fx_label_303/808/909/s3m`, seta desenhada — a fonte
  não tem "→" — + display `fxindex`). Testes novos: `frame/tests.rs` 5,
  `rack.rs` 7, `rack_menu.rs` 3, `rack_layout.rs` 4, `rbs` 5, `document.rs` 1,
  unitários `dedicated.rs` (+ 1 `From<&rbs::DedicatedFx>`).
  Decisões (D1–D12): D1 estado no Frame, não no ModuleSlot; D2 dedicado do
  sampler = own_pcf + own_delay (já existiam) + own_dist + own_comp novos;
  D3 fileira recolhida esconde a banda; D4 o `+` não desce para a banda
  dedicada; D5 duplicar não herda o dedicado; D6 bit 1 (padrões) no parse →
  erro/Unknown (formato é do Passo 6, RPLG); D7 level/pan no RACK v2 com
  padrão 800/500, resetados no save até a Fase 1; D8 medidor dedicado escuro
  na v1 e GR do dedicado não mostra o do Master; D9 item do menu habilitado
  nas duas skins (só a banda é moderna); D10 rótulo por kind + `fxindex`
  com o número da ordem; D11 ordem de escrita RKIT, RACK, RFXD; D12 Frente C
  vai ocupar a margem direita da 909 onde hoje vive o `+` — quando pousar,
  o `+` precisa de outro lugar. Mais: triplet do `DedicatedFx::default`
  `true` para igualar o painel; `fxindex` em y+24, não no header.
  Gates até aqui: fmt nightly ok; `cargo check -p orb-ui --features
  rack-modular` ok; `rbs` 36+4 ok; `corpus_golden` 4/4 ok (músicas antigas
  byte-idênticas). Clippy wasm achou 2 `collapsible_if` em
  `frame/mod.rs:1516,1617` (corrigidos com let-chain) e 8 erros reais:
  `document.rs` usa `crate::rack_layout::Owner` sem a flag `rack-modular`,
  mas o módulo era gated por ela — o build estável quebrava. Correção:
  `lib.rs` tira o gate do `pub mod rack_layout` (o módulo não tem `cfg`
  interno; todos os chamadores que montam bandas/menus continuam gated,
  então o comportamento sem a flag não muda). Engine lib 328/332: 2 falhas,
  ambas minhas, corrigidas — (1) `a_modules_dedicated_rack_changes_only_
  the_module`: o dist dobra o DC e os ganhos (dist + mix) rampam 0,93/0,07
  por bloco, então no bloco 1 a saída fica < 0,001; o teste agora aquece
  1 bloco e mede no bloco 2 (~0,002, calculado das tabelas do repo);
  (2) `settings_json_round_trip_carries_the_module_list`: o JSON agora
  termina com `,"dedicated":[]}` (o campo novo é o último do Settings) —
  sufixo esperado atualizado. Re-runs pendentes: clippy wasm, engine lib
  (os 2 testes), orb-ui `--no-fail-fast` (tem que ficar nas 9 conhecidas),
  orb-plugin, e o `check` completo da arte
  (só o escopo das 4 partes novas rodou: 4×3 escalas, 0 problemas). Evidência
  final antes do commit: fmt nightly ok; clippy wasm ok (re-run após os
  3 fixes); `rbs` 36+4 ok; engine lib verde — os 2 testes corrigidos
  re-rodados (dedicated 10/10, settings_json 1/1) sobre os 328/332 da
  corrida anterior; `corpus_golden` 4/4 ok. PENDENTE (a suíte orb-ui
  completa estava compilando quando o commit saiu; carga 16–67 e restarts
  não deixaram terminar): orb-ui `--no-fail-fast` (tem que ficar nas 9
  conhecidas), orb-plugin, testes do orb-ui-art e o `check` completo da
  arte. O veredicto da QC fica para o principal, com esses gates.
  NÃO reportado como APROVADO.
  A VM reiniciou 04/12 ~13:43 (o log da primeira cadeia de gates veio vazio) e a
  carga ficou em 16–32 com os agentes paralelos: o `corpus` travou 30 min
  numa leitura de disco e foi morto; o cargo desta sessão ficou 20 min com
  0 CPU esperando o lock de build do `target` principal, segurado pelo
  agente da moderna (15482, `cargo test -p orb-ui --test landscape ...`),
  que aponta `CARGO_TARGET_DIR=~/workspace/src/OpenRB-338/target` — os
  worktrees partilham o `target` principal e serializam todos os builds.
  Conhecido, não é defeito do Passo 5: a ação "Exportar.rbs padrão" não
  existe no código (só citada em ROADMAP.md:280 e aqui); a regra da skill
  de QC "agentes nunca dão push no main" conflita com a ordem direta do
  Elton (push direto ao main), que prevalece, como nos Passos 1–4.
  Próximo: terminar os gates, veredicto da QC, um commit, push ao main.
- **Passo 4 — slot genérico MIDI/áudio (`engine: generic MIDI/audio module slot
  (Module 5, Passo 4)`):** o slot genérico existe no engine: `MidiEvent` (o
  `Message` do player, do lado do engine — NoteOn/NoteOff com o frame 0..64 do
  bloco) + `ModuleSlot` (o `ModuleInstance`, a fila SPSC, o índice do canal e o
  `ChannelState` do mix) + `ChannelDevice::midi_event` (default no-op — só o
  VSTi consome a fila) + `Frame.modules: Vec<ModuleSlot>` + o loop dos módulos
  em `block_taps` (depois dos 4 fixos, antes do sampler: drena a fila, renderiza
  no bus compartilhado e mistura em l/r com a matemática dos fixos — suavização
  0.93/0.07, rampa, pan) + `Engine::module_midi` / `Frame::push_module_midi` +
  `Command::ModuleMidi { module, events: Vec<TimedMidi> }` (o braço do `apply`
  converte `Message` → `MidiEvent`; o wire é o código 37, só NoteOn/NoteOff —
  qualquer outra mensagem é pulada na escrita, o frame é travado em 0..63, e o
  teste de round-trip cobre isso). `ModuleKind::Vsti` + `ModuleSpec.plugin:
  Option<String>` (o caminho do plugin: o JSON dos Settings carrega; o chunk
  `RACK` não — o `RPLG` da Fase 3 carrega o caminho e o blob de estado, por
  isso um spec que passa só pelo `RACK` perde o plugin e constrói silencioso) +
  o kind `Vsti` (byte 8) no `rbs::RackKind`. O dispositivo VSTi
  (`crates/orb-engine/src/vsti.rs`, `VstiDevice`): carrega o plugin pelo
  `orb-vst3-host` (só com a flag `vst-host`, fora do wasm32), sem plugin é
  silêncio (sem caminho, sem a flag, ou a carga falhou — nunca um erro); o
  estéreo do plugin vira mono `(L+R)/2` no bus do frame (o frame tem um bus por
  canal; o estéreo de verdade para módulos é um follow-up). Mix do módulo na
  instalação: os padrões dos fixos (level 100, pan 64 centrado, sem send — a
  escala do engine é 0..127, não a 0..1000 da UI; o passo começou com 800/500
  e o clippy/testes apanharam o índice fora da tabela). A flag `vst-host` do
  `orb-ui` agora liga também `orb-engine/vst-host`. A UI não ganhou banda para
  o VSTi neste passo (`rack_layout::build` dá `continue` no `Vsti`, como no
  sampler — a banda vem com o dimensionamento do slot, Passo 7 — e o `bar_part`
  reutiliza a `bar_303` se lá chegar); o som passa pelo slot do engine. Gancho
  da persistência: `VstiDevice::plugin_state()` / `load_plugin_state()` (o blob
  opaco, teto 16 MiB — `PLUGIN_STATE_MAX`; acima do teto é recusado, nunca
  truncado) e `plugin_name()` / `latency_samples()` / `output_levels()` (o
  medidor que o `process_audio` trava por bloco). Desvios do plano: o
  `MidiEvent` do engine é um tipo próprio, não o `orb_player::midi::Message`
  (o player depende do engine — reutilizar seria um ciclo; a conversão vive no
  braço do `apply`, só NoteOn/NoteOff; a §3.5 do plano não vê isso); a fila é a
  `crossbeam_queue::ArrayQueue` com capacidade 256 (a `SegQueue` é ilimitada e
  aloca segmentos — não cumpre o "sem alocação no áudio"; cheia, descarta e
  conta, nunca bloqueia); sem taps por módulo (estender `Taps` mudaria o layout
  do ReWire/export); sem inserts compartilhados para módulos na Fase 1 (o
  roteamento do mixer para módulos ainda não existe — Passo 0, decisão 7). Testes:
  `rack.rs` (a fila drena em ordem e conta os descartes — 300 notas, 256 na
  fila, 44 descartadas; o VSTi sem plugin constrói silencioso; o spec com
  plugin passa pelo `RACK` mas perde o plugin; o plugin passa pelo JSON) +
  `frame/tests.rs` (aceitação 4, com um `Probe`: as notas chegam ao device em
  ordem, a constante chega a l/r, a fila drena, nada descartado; um módulo
  silencioso renderiza bit a bit igual ao sem-módulo, pelo `set_modules` real;
  a fila cheia descarta e conta) + `wire.rs` (`module_midi_round_trip`) +
  `crates/orb-engine/tests/vsti_slot.rs` (Dexed 1.1.1 em `/tmp/vst3-spike`,
  baixado do GitHub nesta sessão: a nota soa pelo slot — pico > 0.01 — e o
  tempo de bloco cabe no callback: média 5,6–6,1 µs, pior 22–130 µs em 200
  blocos) + o teste de contenção em `orb-vst3-host/tests/spike.rs`
  (`block_time_under_meter_contention`: a thread de áudio processa 200 blocos
  enquanto a da UI martela `output_levels()` — o mesmo mutex do
  `process_audio`; média 5,8–10 µs, pior 39–861 µs, 1.069–11.831 leituras; é um
  limite superior — o desenho real não tem essa contenção, porque a UI nunca
  lê o medidor do plugin, só o pico do bus — e a média cabe nos 500 µs do
  critério do spike). Dois achados: (1) dois testes a carregar o Dexed em
  paralelo giram a 100% de CPU sem sair do lugar — as cargas de instâncias VST3
  não gostam de concorrência, como o `SERIAL` do spike já dizia; o
  `vsti_slot.rs` ganhou o seu próprio `SERIAL` (a corrida travada foi morta, e
  com o serial os 2 testes passam em 0,2–0,4 s); (2) o Dexed não é
  bit-determinístico entre cargas frescas — a primeira amostra já difere ~3e-11
  (máx. 3,7e-9–6,2e-9 em 1 s, ruído de float dentro do plugin), por isso o
  teste de determinismo afirma diferença máxima < 1e-6 em vez de igualdade
  exata (5/5 corridas verdes). Gates: fmt nightly ok; clippy wasm ok (`-p
  orb-web`); clippy nativo ok (engine/player/host/rbs + `-p orb-ui` com as 4
  flags — o `field_reassign_with_default` no `module_mix` foi corrigido para a
  sintaxe de struct update); engine ok (lib 320, 322 com `vst-host` — os 2
  unitários do `vsti.rs` — + player verde, `corpus_golden` verde, sem módulos
  byte-idêntico); spike 6/6; `cargo test -p orb-ui --no-fail-fast` exatamente
  as 9 falhas pré-existentes, sem e com as 4 flags (lib `part_textures`
  `the_textures_of_a_size_left_behind_are_dropped`, skin 2, `wired` 6 — os
  mesmos nomes das corridas anteriores); `qc.sh --ui`: fmt, clippy_wasm e
  engine ok, ui vermelho só no `part_textures` conhecido (como no main). A
  suíte pediu de novo a aprovação de rede `esaaraujo-lab.github.io` e expirou
  sem resposta (`userConfirmationStatus: timed_out`); as suítes terminaram
  offline, sem retentativa. Próximo: Passo 5 (rack dedicado de FX).

## 2026-12-04 (Standalone fit + modo rádio — Fase 3, item 5 da skin)

- **Delivered** (main, 2026-12-04, `ui: standalone fit and radio mode`): o item 5 fecha a skin — clássica e
  moderna completas e funcionais. O próximo passo é o Módulo 5 (rack modular
  UI), por ordem do dono (03/12 22:35 e 22:51), sem esperar nova ordem.
- **Standalone fit:** nenhum mecanismo novo — o `App::show` compartilhado já
  estica o painel (`Layout::stretched` + `grow_rows`, Frente B `b16b953`) na
  web, no standalone e no plugin; verificado por teste novo
  (`crates/orb-ui/tests/tall_window.rs`, 2 testes): numa janela 624×1315 o
  passo 1 da 909 moderna está no lugar esticado (o clique lá cicla o passo
  0 → 1 → 2 → 0; o lugar sem esticar não acerta nada) e a clássica não
  estica (o clique no lugar base funciona). A clássica nunca estica porque
  `Layout::stretched` devolve `None` para layouts sem 5 fileiras.
- **Modo rádio no standalone** (`crates/orb-ui/src/radio.rs`, task-339; a web
  já tinha o dela, task-338, todo em `#[cfg(wasm32)]`): Options > Radio Mode,
  o indicador na barra de menus (com o botão "Next song") e File > Open
  Random from Collection agora funcionam no nativo — antes eram no-ops
  (`menu.rs`) e itens escondidos por `cfg`. O índice é o publicado
  (`https://esaaraujo-lab.github.io/Reborn-338/web/index.json`, HTTP 200
  conferido); músicas e mods baixam dele (URLs do `raw_base` do índice,
  conferidos com `File::check`, tamanho + SHA-256) para o cache ao lado do
  arquivo de settings (`OpenRB-338/radio-cache`, teto 256 MB, os mais antigos
  saem primeiro). Sem `ureq`/`reqwest` no workspace: entrou o `ureq` 3.5.2
  (`default-features = false`, `rustls`, só fora do wasm32) — na 3.x o
  `Agent::config_builder().build()` devolve um `Config`, o agente se faz com
  `Agent::new_with_config`. O pick é o mesmo `Index::random_song` da web
  (sem repetir a música tocando; a pasta de Mods local serve de fallback
  para o mod, como na web); o mod baixado vira `Kit::Mod` do cache via
  `adopt_as` (agora `pub(crate)`); o título e o mod do que toca vão para a
  linha de status ("Radio: {título} — {mod}"); abrir uma música à mão (ou
  uma música nova) para o rádio, com status; música modificada é mantida
  com status, como na web. "Open from Collection..." (navegar na coleção)
  continua só na web — fora do escopo, anotado aqui. Downloads em threads
  com `mpsc` + geração (`index_gen`/`pick`) para ignorar respostas velhas;
  o `radio_frame` roda no fim de `App::show` (fora do plugin); o aleatório é
  um xorshift64* local (sem dependência nova de `rand`).
- **Gates:** fmt (nightly fixo) ok; clippy wasm (`-D warnings`) ok; engine
  ok (15 binários); `cargo test -p orb-ui --no-fail-fast` com as mesmas
  **9 falhas pré-existentes** do main (1 `part_textures` 188 vs 189 + 2
  `skin` + 6 `wired`, as do veredicto do Round 5) — nenhuma a mais. Testes
  novos: `radio` 5/5 (gerador, cache + poda, pick sem repetir) e
  `tall_window` 2/2.
- **Decide (para o dono, não trava nada):** o rádio baixa o índice
  publicado do GitHub Pages a cada ligar (sem cache do índice em disco por
  enquanto); se o dono quiser ouvir sem internet, o índice teria de ser
  embutido ou baixado antes — hoje, sem rede, o rádio avisa que a coleção
  não está disponível.
- **Takeaway:** a skin terminou; o Módulo 5 é o próximo passo. O rádio
  nativo é o espelho do da web — qualquer mudança de comportamento do rádio
  tem de ir aos dois (`web.rs` e `radio.rs`).

## 2026-12-04 (Flags de build — Fase 2)

- **Delivered** (main, commit a anotar): as quatro flags existem como Cargo features
  em `orb-ui` (`crates/orb-ui/Cargo.toml`): `rack-modular`, `skin-nova`,
  `fx-dedicado` (declaradas, sem nada ligado ainda) e `vst-host` (liga a dependência
  opcional `orb-vst3-host`, só fora do wasm32 — o crate do host entra na build do
  app; o módulo VSTi da T10 Fase 1 vai usá-lo). Com todas desligadas a build se
  comporta como hoje; o lock ganhou só a aresta `orb-ui` → `orb-vst3-host`.
- **CI (`ci.yml`):** job novo `experimental` (ubuntu-latest) — clippy + `cargo test
  -p orb-ui` com as quatro flags ligadas. Só ubuntu por enquanto: as flags ligam
  trabalho de UI e o job estável de 3 OS cobre as plataformas; cresce para a
  matriz completa quando uma flag ligar código de plataforma.
- **Release contínuo (`standalone.yml` + `scripts/package-standalone.sh`):** cada
  push gera as DUAS builds por target — estável
  (`Rebirth-<versão>-<target>.zip/.tar.gz`) e experimental
  (`Rebirth-<versão>-<target>-experimental.zip/.tar.gz`, `SUFFIX=-experimental`; as
  duas do mesmo run partilham um `SOURCE_DATE_EPOCH` fixado no job, então só o
  sufixo difere). Só o binário do app muda entre as duas: as flags moram em
  `orb-ui`, então `orb` e `orb-play` são os estáveis nas duas. O job de release
  agora poda o asset mais antigo de cada (target, perfil) que o run subiu —
  `standalone-latest` fica com exatamente um asset por target e perfil (6
  arquivos); um target que falhou mantém o asset anterior. A lógica da chave
  (`key_of`: tira `Rebirth-`, versão e extensão) foi testada à mão com os 4
  formatos de nome.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED pelos
  pré-existentes (a cauda do qc mostra só o primeiro alvo, `part_textures` 188 vs
  189 — o `cargo test` padrão para no primeiro alvo que falha). Quadro completo,
  conferido com `--no-fail-fast`: **9 falhas pré-existentes** — 1 `part_textures`
  + 2 `skin` + 6 `wired` (as do veredicto do Round 5) — **idênticas com e sem as
  flags** (`diff` dos dois conjuntos vazio): as flags não causam regressão. O
  `cargo check -p orb-ui` com as quatro flags ligadas passa; YAML dos dois
  workflows válido; `bash -n` no script ok. `actionlint`/`shellcheck` não
  existem nesta VM (só Homebrew) — rodar antes do merge, como manda o
  `building.md`.
- **Docs:** `docs/building.md` ganhou o job `experimental`, o workflow
  `standalone.yml` (antes sem documentação) e a seção "Build flags (ROADMAP
  §5.10)" com a tabela das flags e os dois perfis. ROADMAP §5.10 e Fase 2
  atualizados.
- **Takeaway:** a próxima flag a ligar é `rack-modular` (Módulo 5) — quando o
  trabalho dela pousar, o `cfg(feature = "rack-modular")` entra no código e o
  job experimental passa a testar comportamento de verdade, não só compilação.
  `skin-nova` e `fx-dedicado` seguem declaradas até as features pousarem.

## 2026-12-04 (303 como o mockup tema-303.webp — ticks laranja, só a moderna)

- **Delivered** (main, commit `0eeb9db`): a 303 moderna está como o mockup
  `site/img/tema-303.webp` no que o layout permite: os 11 ticks ao redor dos 6 knobs
  pretos agora são laranja (`#ff7a1c`, o mesmo do ponteiro — antes `#26282a`, quase
  pretos). O resto do §6.1 já estava feito no `cf8acb3` (títulos laranja `#c14a00`,
  knobs pretos com ponteiro laranja, DOWN/UP/ACCENT/SLIDE verdes, dígitos âmbar).
- **O que NÃO mudou (decisão registrada):** as teclas ficam piano branco/preto e os
  LEDs vermelhos — no 303 de verdade os passos são as teclas e os LEDs são vermelhos;
  os 16 botões quadrados verdes do mockup são invenção da IA (o 303 real não tem
  esses botões), e virá-los exigiria trocar o layout. Os "passos verdes" do mockup
  no layout real são os DOWN/UP/ACCENT/SLIDE verdes. Sem título "TB-303" na fileira
  (não há espaço no layout), sem knob TEMPO nem jacks (hardware, fora do plano).
  O escovado do prata foi tentado e revertido: o filtro `brush` do desk só produz
  riscos BRANCOS, invisíveis sobre a prata quase branca — para escovar a prata
  seria preciso um filtro novo de riscos escuros. Registrado em
  `memory/skin-topo-plano.md` §6.1.
- **Só a skin moderna:** a clássica fica congelada no 15b3197 (knobs de alumínio,
  títulos pretos) — a exceção do congelamento é só o wordmark (item 2).
- **Gates (`scripts/qc.sh --ui`, sobre o main com a Frente B `b16b953`):** fmt ok,
  clippy wasm ok, engine ok, ui RED por 1 teste só: o pré-existente
  `part_textures::the_textures_of_a_size_left_behind_are_dropped` (188 vs 189 no
  main novo — era 186 vs 187 antes da Frente B). `orb-ui-art -- check`: 323 parts
  x 3 escalas, 0 problemas. Preview conferido por olho (ticks laranja nos 6 knobs).
- **Correção (Frente B `b16b953`, integrada pelo pai):** o `spread` foi removido
  (`fit_spread`, `Skin::spreads` não existem mais) — as fileiras esticam
  (`Layout::stretched`, `grow_rows`) em vez de espalhar com vãos. A entrada do
  item 1 abaixo falava em `spreads=false`; o mecanismo atual é: a clássica nunca
  estica (`stretched` devolve `None`, 4 fileiras ≠ `ROW_COUNT` 5) e o teste virou
  `the_classic_skin_does_not_stretch`. O modo foco (dois toques) é da Frente B,
  não da skin.

## 2026-12-04 (Serigrafia "Reborn 338" no painel, nas duas skins)

- **Delivered** (main, commit `abec96d`): o wordmark do painel diz `REBORN 338` nas duas
  skins — REBORN em branco, 338 em âmbar, como o logo aprovado da fênix
  (`site/img/logo-reborn-338-phoenix.webp`). O subtítulo (`BASS LINE AND DRUM MACHINE`)
  e as 4 barras coloridas continuam. A marca da fênix em si NÃO foi para o painel: a
  área do logo (134x48) não comporta a fênix com legibilidade, e a fênix já marca a
  landing page e o About — decisão a confirmar com o Elton se ele quiser a fênix no
  painel (precisaria de uma fênix vetorial nova em `orb-ui-art`).
- **Como foi feito:** o wordmark é a fonte de traço de `orb-ui-art` (`font.rs`, só
  maiúsculas — `REBORN` sai como o logo aprovado escreve). Peças renomeadas:
  `logo_open` → `logo_reborn` (REBORN, desliza) e `logo_rb338` → `logo_338` (338,
  parado). O run natural de `REBORN 338` põe o 338 em x 90.6 e o travel da animação
  em 82.6 (`text_width(14, "REBORN ") + gap(14)`); a animação continua a aprovada
  (task-114): o 338 parado, o REBORN deslizando por trás dele, máscara à esquerda
  do 3. `logo_anim.rs`: `OPEN_TRAVEL` → `REBORN_TRAVEL`, `RB_X` → `X338`,
  `open_dx` → `reborn_dx`.
- **Bug achado pelo `check`:** a primeira versão punha o run do 338 em x 90.6 com os
  glifos já em coordenadas da palavra inteira (dx 35.4/40.6/45.8) — 173 px, fora do
  canvas, `logo_338` renderizava vazio (3 problemas no `check`) e o preview saía
  sem o 338. Correção: o run do 338 vai em x 8 como o da peça antiga (o dx já
  carrega a posição); `LOGO_338_X` removido. Teste temporário de render só do logo
  confirmou o vazio e o conserto, e foi apagado.
- **Set clássico:** as peças do logo são a exceção do congelamento — `logo.svg`,
  `logo_reborn.svg` e `logo_338.svg` copiados do set moderno (a arte do logo não
  usa as cores do tema que mudaram em `cf8acb3`); `logo_open.svg` e `logo_rb338.svg`
  apagados de `assets/ui-classic/`; `logo_sub`/linhas idênticos nos dois sets.
  Registrado em `assets/ui-classic/README.md`. Preview conferido por olho:
  `REBORN 338` branco/âmbar no `panel_1x.png`.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste
  só: o pré-existente `part_textures::the_textures_of_a_size_left_behind_are_dropped`
  (186 vs 187). `orb-ui-art -- check`: 323 parts x 3 escalas, 0 problemas. Logo
  3/3, animação 7/7, classic 9/9, interaction 18/18.
- **Takeaway:** as peças do logo vivem em dois lugares — o gerador (`parts.rs`) e o
  set clássico copiado à mão. Qualquer mudança futura no wordmark precisa dos dois
  (gerar + copiar + apagar as peças antigas do clássico).

## 2026-12-04 (Skins rename — a clássica é o painel congelado do 15b3197, sem o sampler)

- **Delivered** (main, commit `7bd18f7`): `?skin=classic` mostra o painel do commit
  `15b3197`, congelado — 624x625, SEM a fileira do sampler 3-M4T1C; `?skin=modern` é a
  interface atual. O rack modular vale nas duas (ainda não implementado — Módulo 5).
- **Como foi feito:** o set clássico foi gerado num worktree descartável em `15b3197` com
  um patch temporário (nunca commitado): `PANEL_H` 740→625, madeira em 2 tiles de 312.5,
  fora `ondamoler()` + `mixer(4)` e as placas `s3m_pcf`/`s3m_delay` de `effects()` (a
  primeira geração ainda tinha 18 fileiras do sampler — as placas FX do sampler vivem em
  `effects()`, não em `ondamoler()`). `gen` + `check`: 321 parts x 3 escalas, 0 problemas.
  Copiado para o main: 322 SVGs em `assets/ui-classic/` (321 parts + `panel.svg`),
  `layout.tsv` → `assets/ui/classic.tsv` (432 linhas, 0 fileiras de sampler), preview
  624x625, procedência em `assets/ui-classic/README.md`. O worktree foi removido.
- **Por que snapshot congelado, não parametrização:** o gerador do main não reproduz os
  SVGs clássicos (as cores do tema mudaram em `cf8acb3` — ex. `btn_flag_rest` →
  `btn_flag_green_rest`, `GRAY_FX`, knobs escuros) e a tabela clássica carrega tamanhos
  dos tiles de madeira das parts passadas (312.5 vs 370), então um teste de classic no
  `orb-ui-art` não seria verificável. O plano antigo (`layout_rows`) foi escrito antes
  dessa análise; o snapshot é guardado por testes em `orb-ui`. O Módulo 5 fará uma
  parametrização real da lista de fileiras quando precisar dela.
- **Áudio do sampler na clássica (decisão registrada): toca normalmente, fileira oculta.**
  O motor não depende da skin; só a fileira some. Uma música com lanes do sampler soa
  igual nas duas skins.
- **Fiação:** `build.rs` embute `assets/ui` como `PARTS` e `assets/ui-classic` como
  `PARTS_CLASSIC`; `art.rs` `PartSet::classic()`; `skin/svg.rs` `classic()` (OnceLock)
  e `SvgSkin::new(table, parts)` — o `spreads` dessa fiação foi removido depois pela
  Frente B (ver a correção na entrada do item 3 acima); URIs clássicas
  `bytes://orb-ui-classic/<name>.svg` (sem colisão com as modernas). Apagados
  `skin/classic.rs` (330 linhas) e `skin/bitmaps.rs` (426 linhas): sem mais bitmaps do
  kit, sem hi-res sets, sem `compose_panel`, sem a clássica seguir o kit. O crossfade
  pinta a clássica com `Ui::set_opacity` (`paint_over`); a clássica TEM janela de mod
  (`tr808.mod_view`), ao contrário da de bitmaps.
- **Geometria da clássica (a moderna deslocada, não a do original):** fileiras em
  165+115r; strips 808 (14, 90, 256, 20) e 909 (26, 85, 336, 18); legenda da 808
  (10, 71)..(274, 85), upper (78, 43)..(184, 55); legenda da 909 aberta à esquerda,
  name row em y 74..84, SEM a caixa AC (não é hit de seleção — o AC se seleciona pela
  legenda/name row); grid de botões discretos 14.6x14.6 (4x2 a 15.6 de pitch + 4 de
  bank), não a vista 68x40 do original; faders do PCF 54 de altura, travel 43, k 232
  como os demais; sem knob seletor da 808 (`model::SELECTOR_808` vive só no modelo).
  `tests/classic.rs` reescrito (1.337 → ~700 linhas): 9 testes, todos verdes.
- **Docs:** `docs/ui_spec.md` §21 reescrita (a tabela dos 58 bitmaps fica como registro
  de engenharia reversa do original); §6 (sem seletor na clássica), §16 (medidores),
  §18 (menu View), §19 (mixer não muda o foco de nenhuma skin), §22 (fade pinta a
  clássica, não uma textura opaca); `memory/skin-topo-plano.md` §2.4 marcada como
  desatualizada.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste
  só: `part_textures::the_textures_of_a_size_left_behind_are_dropped` (186 vs 187 — a
  mesma falha pré-existente do `ac88083`, +2 pelos tiles de madeira; no main limpo era
  184 vs 185). Todo o resto verde: 20 binários de teste ok, classic 9/9, interaction
  18/18. NÃO perseguir essa falha em commits da skin.
- **Takeaway:** a clássica é um snapshot — qualquer mudança no gerador moderno NÃO se
  propaga para ela; se a arte moderna mudar, a clássica só muda com regeneração manual
  (ver `assets/ui-classic/README.md`). O Módulo 5 vai parametrizar as fileiras de
  verdade; até lá, não mexer na tabela clássica à mão.

## 2026-12-03 (Os 6 testes de interação verdes de novo — coordenadas da faixa do topo + madeira em 2 tiles)

- **Delivered** (main, commit `ac88083`): os 6 testes de `crates/orb-ui/tests/interaction.rs`
  que falhavam no main (12 passed / 6 failed, os mesmos com e sem a Frente A) passam agora
  (18 passed / 0 failed). Causa: 5 testes usavam coordenadas da geometria antiga (painel
  624x625, antes da faixa de efeitos no topo do `cd057a5`) e 1 era um bug real do app.
- **Coordenadas atualizadas para o painel 624x740:** `master.fader` x 566.5 → 49.5 (faixa do
  topo, 15x54 em (42, 75)); `tb303_1.wave` (119, 71) → (114.65, 183.5), cliques em 117.65 /
  127.65, y 189.5; `delay.triplet` (579, 284) → (405, 75) (9x18 em (401, 72)); passos da 808
  y 379 → 493 (strip em 485); passos da 909 base 481 → 595.4 (keys em 595.4); legendas: 808
  y 358 → 473, 909 placa (90, 395) → (90, 510) — cliques (100, 560), (100, 520), (215, 520).
  Defaults confirmados: `inst808 = inst909 = 1` (`model.rs:439-440`); o clique (10, 50) local
  na 909 continua abaixo do knob de level do AC (knob em (9, 28)), sem selecionar.
- **Bug real — a madeira estourava o limite de textura:** `wood_left` 16x740 rasterizava a
  48x2220 em 3x, acima do máximo 2048 do egui (`every_part_loads_and_rasterizes_at_1x_2x_3x`).
  Cada rail agora são 2 tiles de 370 px (`wood_left_1/2`, `wood_right_1/2`, 48x1110 em 3x):
  `parts.rs` `wood()` com o grão em coordenadas do painel (`translate -ox -oy`, rect em ox oy)
  para o ruído continuar pela emenda; `layout.rs` seções + ordem do `tsv()`; o guarda
  `the_rows_leave_clean_cuts_for_the_spread` isenta os 4 tiles; `assets/ui/README.md` e
  `docs/building.md` atualizados. `gen` + `check`: 323 parts x 3 escalas, 0 problemas; o
  preview do painel sai byte-idêntico (os tiles compõem os mesmos pixels).
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste só:
  `part_textures::the_textures_of_a_size_left_behind_are_dropped` (184 vs 185 no main limpo,
  186 vs 187 com este commit — a diferença de +2 são os 2 tiles novos; a falha é a mesma).
  Verificado na base limpa (`git stash`, mesmo teste, mesma falha): é pré-existente desde as
  rondas 2/5 (o desk tile não rasteriza durante o resize), NÃO é regressão deste commit.
  ROADMAP.md: a entrada "Known red on main" virou "Fixed on main" para os 6 de interação.
- **Takeaway:** a clássica nova (item 1 da fila) usa os mesmos tiles partidos — o set
  congelado de `15b3197` precisa do mesmo split (2 tiles de 312.5 a 625 de altura).

## 2026-12-03 (Fit mobile da web — Frente B: os painéis crescem + modo foco)

- **Supersede da Frente A** (branch `web-mobile-fit`, integrada em `8592e15`):
  o spread por vãos deixou as máquinas espalhadas com vãos pretos grandes
  entre elas no celular do Elton (print 22:44) — ele rejeitou. O spread foi
  removido por completo (`fit_spread`, `Skin::spreads`, `map_top`/`map_bottom`,
  `tall_gap`/`shift_rows`); o certo, que ele já tinha pedido, é os painéis
  CRESCEREM para preencher a vertical.
- **Delivered** (branch `web-panel-fit`, worktree `Reborn-338-panel-fit`,
  o commit único da branch, sobre o main `ac88083`): as fileiras crescem em altura para
  preencher o painel alto (`Layout::stretched` + `grow_rows`,
  `crates/orb-ui/src/skin/mod.rs`): o cabeçalho (transporte + faixa, 165)
  fica fixo, cada fileira estica para `(height - 165) / 5` e os controles
  crescem junto com a placa, sem vão entre as máquinas e sem cortar nada.
  Vale em todo lugar (web + standalone + plugin), o que cobre o "standalone
  fit" da fila da skin. A clássica nunca estica (bitmaps); o fade estica as
  duas skins alike para ficarem alinhadas.
- **Números (390×844 em pé, menos a barra de menu de 24 pt → 390×820):**
  escala 0,625; painel 390×820; fileiras de 229,4 unidades = 143,4 pt (k ≈ 2);
  cabeçalho 103 pt; sem vão. Em paisagem não há estiramento (o painel já
  preenche a altura) e o desk fica nas laterais.
- **Custo conhecido, honesto:** o estiramento é anisotrópico — os knobs viram
  elipses (~2× mais altos que largos) e os rótulos esticam verticalmente,
  porque os rótulos estão DENTRO do SVG da placa. É a consequência direta de
  "cada fileira estica em altura" sem regenerar as placas. Se o Elton rejeitar
  a distorção, o follow-up é regenerar placas altas no `orb-ui-art`
  (redesenho grande, por máquina). Alternativas rejeitadas: controles com
  aspecto preservado (rótulos distorcem do mesmo jeito E se descolam dos
  rótulos — pior); bloco rígido + preenchimento liso (máquinas continuam
  pequenas — falha "crescerem").
- **Madeira:** dois tiles de 370 por rail (`wood_left_1/2`, `wood_right_1/2`,
  do `ac88083`, com o grão em coordenadas do painel para o ruído continuar
  pela emenda) — uma peça única de 740 rasterizava a 48×2220 em 3x, acima do
  limite 2048 do egui; os tiles saem a 48×1110. No painel alto cada tile
  escala por `height / 740` (`grow_rows`), então os dois juntos cobrem a
  altura cheia sem emenda visível. O teste de rasterização mantém a
  expectativa do fit do loader (`load_svg_bytes_with_size` preserva o aspecto,
  a largura manda — o que corrige a expectativa de tamanhos fracionários como
  o `sel808_CL`) e o limite do pedido, agora dormente (nenhuma peça passa do
  limite).
- **Rebase sobre o `ac88083`:** o main avançou com o mesmo conserto dos 6 testes
  de interação, feito de outro jeito (coordenadas fixas atualizadas + madeira
  em tiles, em vez das minhas posições derivadas da tabela + cap no teste).
  No rebase fiquei com a versão do main para os 5 testes (o estilo do arquivo
  é coordenada fixa com comentário) e com os tiles; o `grow_rows` foi adaptado
  para escalar os tiles por `height / base` (com `h = height` por peça, os dois
  tiles se sobreporiam) e o guarda de cortes isenta os 4 tiles.
- **Modo foco** (ordem do Elton 22:48, junto com o fit): dois toques na placa de um
  módulo, fora dos controles, abrem SÓ aquele módulo, grande
  (`Skin::focused`, `SvgSkin::focused_skin`): as seções da fileira do layout
  e de todas as camadas, rebaseadas para o seu bbox (510×115 as máquinas,
  592×115 o sampler), logo e transporte fora; a área de foco da fileira
  mantém o índice original da fileira, então o foco da fileira continua
  certo. Dois toques num controle operam o controle e não abrem nada (os
  steps do 909 continuam ciclando em cliques rápidos — sem a guarda, um
  duplo-clique neles puxava a fileira para o foco). Voltar: dois toques de
  novo ou o botão ‹ Back no topo-esquerdo do desk. O foco é só de sessão
  (`App.focus`): o rack, a música e o foco da fileira voltam como estavam.
  Sem transporte no foco v1 (a reprodução continua; o transporte fica a um
  duplo-toque) — follow-up se o Elton pedir. Nunca no plugin; a clássica não
  foca (bitmaps não dividem) e uma troca de tema com o foco aberto sai do
  foco. O `App` é compartilhado, então o APK Android (mesmo `orb-ui` via
  eframe) herda o comportamento. Detalhe do egui: cliques dentro da janela de
  duplo-clique (0,3 s) contam como um triplo, não como um duplo novo — voltar
  logo em seguida (< 0,3 s depois de entrar) não fecha; o botão ‹ Back sempre
  funciona.
- **Números do foco:** fileira 510×115 em paisagem (844×366 de área): escala
  1,65 → 844×190, centralizada. Em pé (390×820): escala 0,76 → 390×88.
- **Correções junto:** o `fade_modern` do `show()` não compilava (E0308:
  `Arc<SvgSkin>` não vira `Arc<dyn Skin>` na inferência do closure —
  anotado `Arc<dyn Skin>`). Os 6 testes de interação foram consertados no
  main (`ac88083`); este branch só acrescenta os 5 testes do foco e a
  expectativa do fit do loader no teste de rasterização.
- **Testes:** `orb-ui-art` 1 passed; layout 8 passed (paridade
  `row_of_section` + `ROW_TOP`/`ROW_H`/`ROW_COUNT`, cortes limpos para o
  crescimento); skin 12 passed (painel alto com crescimento k=2, foco com uma
  fileira); lib `orb-ui` 186 passed; interação 23 passed (foco: um clique não
  abre, duplo no cabeçalho não abre, duplo na placa abre a fileira certa com
  os controles de fora inertes e os de dentro funcionando, duplo no controle
  opera sem abrir, duplo/botão volta ao rack). Gates (`scripts/qc.sh --ui`):
  fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste só:
  `part_textures::the_textures_of_a_size_left_behind_are_dropped`, pré-existente
  (verificado falhando no main limpo, com e sem os tiles).
- **Pendente para o próximo agente:** a checagem visual é no celular do Elton
  após o deploy do Pages (não há navegador neste agente); se ele rejeitar a
  distorção dos knobs/rótulos, regenerar placas altas no `orb-ui-art`.

## 2026-12-03 (Módulo 6 — host VST3, Fase 0: o spike, GO para o `vst3-host`)

- **Delivered, Fase 0 do host VST3** (branch `vst3-host-spike`, worktree
  `OpenRB-338-vst3-host`): o crate novo `crates/orb-vst3-host` sobre o
  `vst3-host` 0.11.2 (MIT) + `vst3` 0.3.0 — `HostedVsti` (load, parâmetros,
  MIDI com `sampleOffset`, process 64 @ 44,1 kHz, save/load state, latência,
  editor) + `RealtimeVsti` (`play_realtime`) + scan por `moduleinfo.json` +
  scan seguro fora do processo. Registo no workspace `Cargo.toml` (só isso);
  nenhuma feature nova (as features são do módulo das flags); nada do motor,
  da UI ou dos workflows foi tocado. O plugin de teste é o **Dexed 1.1.1**
  (JUCE, componente duplo), em `/tmp/vst3-spike` — não vai para o git; sem
  ele os testes saltam (`ORB_VST3_TEST_PLUGIN_DIR`).
- **Números do spike (Linux x86_64):** scan sem DSP + scan seguro (1 plugin,
  0 saltados); render 1 s nota 60 pico 0.131 RMS 0.0419, primeiro som em
  64/90 (offset 32); 2264 parâmetros do controlador; estado 12694 bytes com
  volta completa; editor 866×674 sem anexar; realtime 200 blocos, **0
  alocações**, média 4–23 µs (orçamento 1,45 ms); IIDs byte a byte iguais
  aos do SDK (o `IAudioProcessor` termina em `0x3D`). Gates: fmt do crate
  limpo, clippy `-D warnings` limpo, `cargo test -p orb-vst3-host` 6/6 (3
  corridas seguidas). O `fmt --all` falha em 2 ficheiros pré-existentes fora
  do módulo (`orb-engine/.../s3m_fx.rs`, `orb-ui-art/.../layout.rs`) — não
  tocados, ficam para quem é dono deles.
- **Defeito encontrado e corrigido no probe:** o `discover_plugins_safe` do
  `vst3-host` 0.11.2 falha em plugins que escrevem no stdout ao carregar (o
  banner do Dexed): o pai lê só a primeira linha e o `println!` do probe
  entra em pânico com EPIPE (exit 101). O nosso `src/bin/probe.rs` (mesmo
  nome e protocolo do `vst3-host-probe`) desvia o stdout do plugin para
  `/dev/null` no Unix e escreve o JSON com `writeln!` no fd guardado.
- **Ressalvas para a Fase 1:** (1) o caminho realtime NÃO é totalmente
  lock-free — o `process_audio` trava o mutex do medidor de nível por bloco
  (curto, sem contenção, mas existe); medir a contenção no alvo antes do
  callback de áudio; se for preciso zero travas, o plano B é a resposta.
  (2) Abrir o editor numa janela NÃO foi provado (sem display nesta VM) —
  Fase 2, Windows/macOS. (3) O teste de integração no Windows/macOS (o
  critério de aceite original) também está por provar. Detalhe completo em
  `memory/vst3-plano.md` §5, Fase 0.
- **Next:** Fase 1 (módulo VSTi no rack) depois do trabalho "AGORA" do plano
  de interação; o Windows precisa do `SetStdHandle` no probe (o desvio de
  stdout hoje é só Unix).

## 2026-12-02 (session: T10 opened — the sampler into the rack, its own FX, the DAW arc)

- **Planned, T10** (`memory/t10-daw.md`): the owner's order — the 3-M4T1C row must sit
  INSIDE the wooden rack like the machines (it runs edge-to-edge over the wood and leaves
  the right column blank below comp), the sampler gets its own PCF (and a delay if it
  fits), interlinked to the master and out through the export, and the fork starts a plan
  toward a modular DAW. The plan holds the full coordinate re-flow (366×115 at 90,510,
  the s3m_pcf/s3m_delay plates at 526), the engine design (SamplerBusSettings + pcf::Pcf/
  delay.rs instances; Settings serde carries it over the web wire for free), the UI
  wiring, and the staged DAW arc (rack slots → per-device inserts → routing → persistence
  → shell). NOT YET IMPLEMENTED — next session starts at T10.1.

## 2026-12-02 (session: the web boots + the CI's reds were tests, not the engine)

- **Delivered, the web boots** (`9679ce7`): the page panicked on open — `App::fresh` queues the
  sampler's initial StudioSettings through the link's backlog, `Player::send` posts the studio
  commands as themselves (ddda98e's design), and the wire refused them: ddda98e's message
  promised the encoding but its diff never touched wire.rs. Now codes 34..36 carry the three
  commands (the settings box as its JSON, a lane's wave as f32 frame pairs, the audition as a
  lane byte), with a round-trip test; Load/Mod reaching write_command panic with their name.
  Verified in the browser: no panic, the song plays. Screenshots: download/preview-web-01.png
  and -full.png (the full panel, 303s, 808, 909, the 3-M4T1C row, mixer, PCF/delay/dist/comp).
- **Diagnosed, the no_alloc "failures" were the counter, not the engine**: the allocator is a
  process-wide counter and cargo runs the tests in parallel, so `the_counter_counts`'s
  deliberate allocations landed in the resampling session's armed window (its "2 events at
  48000 Hz" — unreproducible with a test filter). Both no_alloc tests (orb-plugin AND
  orb-player) now take a SERIAL mutex around the armed regions. Lesson: a test that filters to
  one test passes, the full suite fails — suspect shared state between tests before suspecting
  the code.
- **Fixed, the drum editor's row-labels test**: it set the 808's slot switches to the value the
  panel already held — `set_switch` sends no event for an unchanged value — and the engine
  synced its own (the default song's, the congas) back over the panel. The test walks
  down-up through values that change. Same lesson for any panel-mirror test.
- **Deploy**: `Rebirth-2026.1202.1501-x86_64-apple-darwin.tar.gz` on the `standalone-latest`
  release = 5308edf's mac-intel build (the run's only red was the arm64 job cancelled by
  runner capacity — rerun; macOS arm64 queue times are GitHub-side). 9679ce7's standalone
  rebuilds the artifact with the wire fix.
- Sandbox: the recycle wiped `src/` (the clone + target) but kept upload/download/work —
  reclone from GitHub (the PAT is in `upload/GITHUB PAR REBIRTH.txt`) and rebuild; ~50 min
  including the wasm release + the test forests. Disk 9.9G is the binding constraint: three
  concurrent cargo builds bus-error the linker at 0 bytes free; delete `target/debug` binaries
  over 40 MB (they relink from the rlib cache) and `~/.cargo/registry/cache`.

## 2026-12-02 (session: web LOAD + full-width row + CI repair + the memory system)

- **Delivered, the memory system + sendnow + QC skill + dashboard** (`a3e4125`):
  `MEMORY.md` (master, links to sub-files), `memory/{state,qc,t8-sampler,t9-rack,deploy}.md`,
  `SENDNOW.md` (the flow + the owner's captured needs), `scripts/qc.sh` (the gates in one
  command, writes `docs/status.json`), `docs/dashboard.html` (a single responsive page: gates,
  roadmap cards, Actions table, memory links, a sendnow composer; localStorage + optional
  fetch of status.json; works offline like on the desktop), and ROADMAP's T9 opened
  (rack slots, the note-editor rule, the Reason 1.0-inspired stages in `memory/t9-rack.md`).
  The sandbox skill `skills/qc-dev/SKILL.md` mirrors the QC loop for the agent.
- **Delivered, CI green again** (`78f7b03`): the red since the row's commits was (1) the
  layout count (402, not 382), (2) the focus-bar test (the full-width row's bar at x=0),
  (3) the classic set test (the fork's ids are modern-only), (4) the real bug: the classic
  harness clicked ~58px off because `View::fit_size` centers the 510-high classic panel in
  the 625-high window since the row — the harness now translates through the app's own view.
  Local: lib 180/180, classic 18/18, fmt, engine, wasm clippy all green. The 4702f43
  standalone "failure" was only the macOS-Intel job cancelled by concurrency (Windows, ARM
  and the rolling release passed).


## 2026-12-02 (session: web LOAD + full-width row + CI repair)

- **Delivered, web LOAD** (`76cbaf5`): the page's LOAD was a stub ("Sample import is native
  for now"), so no sample ever reached the 3-M4T1C on the web even after ddda98e made the
  wire/worklet carry the commands. Now: `Pick::Sample` (`/Samples` in the memory fs,
  `Picked::Sample`), the wasm `studio_load` opens the browser picker for the lane, dropped
  audio (wav/aiff/aif/mp3) decodes into the row's selected lane, and both paths share
  `App::studio_wave_done` (envelope → wave screen, `StudioSample` → player → worklet).
- **Delivered, full-width row** (`4702f43`): the owner asked the 3-M4T1C to be the ReBirth
  screen's width and not centered. `bg_ondamoler` is now 624×115 at x=0 (mixer5's plate still
  composes over the right part); the wave screen grew to 300, MODE at 316, CHOP at 392, LOAD
  at 240, the 16 step keys spread at 27.5 spacing. The row's focus bar sits at the plate's
  left edge; the wave paint area follows the screen. Generated via `cargo run -p orb-ui-art
  -- gen && -- check` (252 parts × 3 scales, 0 problems).
- **Diagnosed, CI red since ~e22b5af**: `cargo test --workspace` failed on ubuntu/windows/
  macOS. Causes: (1) `layout_has_every_control` expected 382 controls, the row made it 402
  (the row adds 43 + mixer5's 8; the old comment said 32 — stale); (2) three classic-skin
  tests died because `Harness::frame`'s screen is 624×625 and `View::fit_size` centers the
  classic panel (510 high) in it → every classic click was ~58 px off and hit nothing. Fix:
  the harness translates layout→screen points through `View::fit_size` (its own `at()`), the
  classic-set test filters the fork's `ondamoler.`/`mixer5.` ids. Lesson: tests that click
  panel pixels must go through the app's view, any skin.
- **Sandbox recipes (save a session)**: no sudo, no ALSA headers → build alsa-lib once into
  `work/alsa/prefix` (configure+make+install), then
  `export PKG_CONFIG_PATH=/home/z/my-project/work/alsa/prefix/lib/pkgconfig
   LD_LIBRARY_PATH=/home/z/my-project/work/alsa/prefix/lib CARGO_INCREMENTAL=0`
  and native `cargo test -p orb-ui` works. The fork is private: the PAT in
  `upload/GITHUB PAR REBIRTH.txt` (github_pat_…) feeds the credential store
  `/home/z/my-project/.git-credentials`; the repo's local `credential.helper` reads it.
  Disk: 9.9G cap — `target/debug/incremental` grows GBs; `CARGO_INCREMENTAL=0`, and remove
  superseded clones (`work/upstream`, `work/acid`, `work/fork` were deleted 2026-12-02).
- **Next**: the T8 remainder (see ROADMAP and `memory/t8-sampler.md`), then T9 (rack).
- **Delivered, T10.1 + the row's own FX** (`400eada`): the 3-M4T1C plate moved into the
  rack (366×115 at 90,510, the wood rails full-height in parts.rs — the last TSV touch-up
  done by hand was a trap, `gen` would have reverted it), the wave screen 148, MODE/CHOP at
  162/252, the step keys at 18.6, and the effects column's blank below comp now holds the
  row's own S·PCF/S·DLY plates (82×55 at 526): pattern/steps displays + arrows, knobs, on
  toggles. The engine runs them on the bus before the shared chain: `studio/s3m_fx.rs` (a
  state-variable filter with envelope + a feedback delay in sixteenths of the transport,
  48 ticks/step; `route_sampler` gained `frames_per_step`), `SamplerBusSettings` carries
  `own_pcf`/`own_delay` (serde defaults; old projects load). Count 418 (+16).
- **Diagnosed, the web LOAD dropped the first sample** (`8f8c3aa`): the boot's
  StudioSettings rides a transport whose worklet port only connects at the first gesture
  → dropped → `frame.studio` None → the player's StudioSample arm assumed "no Studio yet
  (nothing can have loaded)" and threw the wave into the garbage, silently. Fix both
  ends: the arm builds the studio (synthetic room) when a wave arrives first, and the web
  app re-sends the settings box once `audible()` flips (and after every rebuild). Test:
  `tests/studio_sample.rs` (a sample before any settings sounds).
- **Delivered, the community skins land** (`1602e7e`): the owner's four packs (909/808/
  707/303, the Script skin format) unpacked at `work/skins-src/`; the curated strips
  copied to `assets/ui/skins/` and catalogued in `docs/skins.md`. First slice: `knob_909s`
  — 65 frames of the 909 skin's small knob sliced at gen time, each a data-URI `<image>`
  part; the app's resvg gained `raster-images`, `skin/svg.rs`'s knob paint picks the
  frame by `knob_angle` when `{part}_0` exists, and the S plates' knobs are the real
  thing. Gotcha: the gen's demo knob draw must balance its `<g>`s (body+pointer opens
  two, frames one) — an unbalanced close ends the root svg early ("expected 'svg' tag").
  Resvg needs `raster-images` in BOTH the art's and the app's renderer.
- **Next**: the S plates' displays still paint their demo values (the live pattern/steps
  painting is the small T10.3 remainder); T10.2's pattern-clock for the S·PCF; then the
  T10.4 DAW arc (the plan is in `memory/t10-daw.md`).
- **Delivered, the owner's round** (`6e68633`): the S·DLY at the row's left bay (16,510)
  and the S·PCF at the effects column, both the same half-height design (display, arrows,
  on, meter, 4 knob_909s knobs — the delay gained level and damp, a one-pole LP in the
  feedback loop); the 3-M4T1C plate centers between them (358 at 98, flush to mixer5).
  The LOAD decodes EVERYTHING now: the hand decoder's refusals go to the browser's
  decode_audio_data on a throwaway offline context (no gesture needed), resampled to
  44.1k, mono doubled, the 240 MiB budget kept — m4a/aac/ogg/flac/opus/webm load. The
  wave screen paints the envelope mirrored about the center line, filled (it drew
  upward only — the owner's "a wave fica para cima"). The chop cuts by ear: a step-key
  hit auditions its slice (StudioAudition + step; the engine's auditions are
  Option<u8>), stopped or running. Count 420.
- **Deploy lesson**: the skin commit left its Cargo.lock out — every --locked job on CI
  failed until 83c60fc. The CI's fmt gate is +nightly-2026-10-18: run THAT fmt locally
  (rustup component add --toolchain nightly-2026-10-18 rustfmt), stable fmt writes
  different output. The pages site only updates when its workflow runs (release or by
  hand): the owner's "the fix doesn't work" was the stale site, not the code.
- **Next round**: a TR-707 (the owner asked; the 707 skin pack is curated in
  assets/ui/skins/707 — matrixDot/lcdLine for its LCD, buttonStep strips, the plate
  textures). The S plates' displays still paint demo values. The pages redeploy after
  the CI goes green.
- **CI round 2** (`cc81493`): the workspace test gate caught what the lib gates did not —
  the classic table's fork-id filter needed the s3m_ prefixes, the arrow wrap reaches the
  fifth row, View::fit's test assumed the 510-high panel, the reopen test sleeps on a
  loaded runner (polls now), and browser_decode never compiled on wasm32 locally (no
  clang): sample_rate is f32, get_channel_data returns Result, Wave gained Debug. Lesson:
  `cargo test --workspace` is the gate; the wasm32 code compiles only on CI (no clang in
  the sandbox) — read the CI log before trusting wasm paths. Disk: the workspace test
  build fills 9.9G; CARGO_PROFILE_DEV_DEBUG=0 halves it and is still not enough for a
  clean full build — run suites per crate instead.
- **Next round**: the TR-707 (the owner asked; the 707 skin pack is curated in
  assets/ui/skins/707). The S plates' displays still paint demo values. The pages deploy:
  run by hand (Actions > pages > Run workflow) once ci is green — it rebuilds the web app
  from main.
- **The owner's round 2** (this commit): the S plates are GONE — the ORIGINAL pcf (82x111,
  the four faders) sits at the row's right (526,510) and the ORIGINAL delay (82x93) at the
  left bay (16,510), both wired to the sampler's bus (own_pcf from pcf.freq/q/amt/dec,
  own_delay from delay.on/steps/triplet/pan/feedback — the triplet switch turns the steps
  into triplets). The 3-M4T1C name is 7.2 in its chip. The row got a BAR selector
  (display 296 + arrows 316; the step keys edit the selected bar of 32; lanes' bars: 32,
  the UI's sampler_steps 512). The wave paint buckets the envelope to the screen width
  (~600 points — the old paint walked every frame and froze the page on long files) and
  browser_decode's resample runs in 256k-frame chunks with setTimeout(0) breaths. The
  wave drag: near an edge trims, inside moves the region whole. The running light uses
  the 909's live step (p % 16) — an approximation; the honest absolute step needs a
  studio live byte (engine → frame → link), noted below.
- **Modular 338 — the next evolution, planned**: the rack becomes a list of modules in
  the song (rbs/rbm compatible: the new fields are serde(default) on a `modules` vec —
  old songs load with the default rack). Each module = { kind: Tb303|Tr808|Tr909|Pcf|
  Delay|Comp|Dist|Sampler, slot: u8 } with its own channel strip; the UI renders N
  instrument columns (the panel width grows per module, the View::fit already scales)
  and the effects column stacks per-instance plates. The engine: the instruments become
  a Vec<Device> keyed by slot (the song's devices table keyed 1..N), the mixer channels
  per module. Phase 1: two 303s (the fork already has Tb303_1/Tb303_2!) and the second
  808; phase 2: the effects instances; phase 3: the drag-and-drop rack editor. The 707
  ships as the first NEW kind.
- **Round 3** (dc0fa2a): the running light is HONEST now — the sampler publishes the
  transport's absolute sixteenth (Sampler::playing_step), the frame carries it as
  (sampler_bar, sampler_step) display-only fields in MixerState next to master_meter,
  the player's snapshot + wire carry them (2 bytes appended, parse symmetric), and the
  link feeds panel.playing_step_sampler/playing_bar_sampler. The keys lamp Some(i-1) ==
  the playing sixteenth (the 909's exact mechanism) and the edited bar CHASES the
  transport's bar while playing (Panel::chase_bar, the display follows). The arrows
  browse while stopped. Also fixed the broken build from round 2 (Panel::stored_number
  — `numbers` was private; CI caught it, the alsa-less sandbox couldn't run clippy).
  Lesson re-learned: without alsa headers the local clippy of orb-player/orb-ui cannot
  run — orb-engine/orb-ui-art CAN, and clippy there was clean.
- **The modular plan SHIPPED as a document**: download/Plano_OpenRB-338_Modular.docx
  (R4/GO-1 cover, TOC, 8 sections, 3 tables — phases 0..4 with acceptance criteria).
  The core decisions: modules live in the fork's OWN state (never in the .rbs/.rbm
  binary — serde-default empty keeps old files byte-identical); the engine spawns each
  module from the SAME device code (the Tb303_2 mold); mixer channels 4 stay exe-mirrored,
  extras ride their own structures (the sampler's path); the UI gets an exclusive MOD bay
  + an A/B selector in the existing panels; the wire appends bytes at the end. Phase 1 =
  the second 808 end-to-end. Next round starts Phase 0 on approval.
- **Round 4** (82e9cea..525eeea): the round-2 row changes' test debt came due — the S-plate
  removal left TWO orphan SVGs (bg_s3m_delay/pcf) on disk (PARTS 319 vs the generator's 317),
  a stale assets/ui/layout.tsv still referencing them (the backgrounds test's unwrap panic),
  ONE drifted svg (bg_ondamoler) and the keyboard focus wrap still on rem_euclid(5) (the
  fifth row's ghost). Fixed by regenerating from the generator itself (315/317 files
  byte-identical — deterministic art), git rm the orphans, control count 420 → 402 in the
  test, wrap over panel.rows.len(). Plus a REAL cast bug (rows.len() as i32) and the pages
  pipeline's truth: build_site.py's REPO/SITE_URL pointed at pingw33n (the original) —
  now the fork; the rolling release is the download source and the site BUILDS green.
  The ONLY thing left for pages: Settings > Pages > Source: GitHub Actions (a one-time
  owner setting the token can't set — 403) + the github-pages environment allowing the tag.
- The Actions history: ALL failed/cancelled runs deleted (57 + the round's ones) — only
  green runs remain, per the user's request. The queued dispatches vanish if cancelled
  while queued (a pages dispatch on 898c748 was silently dropped).
- **Round 5** (a997e56..de583c2): the user's verdict on round 2 — the S·PCF/S·DLY plates
  were to be DUPLICATED (exclusive to the sampler), not removed. Restored verbatim from
  3d7909e6: the parts, the layout sections (S·PCF at the column's foot 526/510, S·DLY at
  the left bay 16/510), the app wiring (own_pcf/own_delay read s3m_* again, the model's
  s3m_delay_steps field + press arm restored — round 2 had pointed them at the master's
  controls), the master stack back (PCF 148, DELAY 259 full proportion, DIST, COMP).
  Visual fixes: the bars LCD got the red displays' dark frame + framed arrows
  (display_frame/arrows_frame in bg_ondamoler — the transport LCDs' frames live in the
  bg SVGs, not in the display ctl); the LOAD pill 200→207.5 (the ONLY real overlap —
  lane8 ends 206.4; found mechanically by intersecting every ctl rect). The half-height
  plates' knobs redesigned to fit 55px (x=2.5+19.5i, y=36, the titles centred above,
  no scale text — the old design overflowed bottom and right).
  THE VISUAL LOOP: /tmp/artview renders the composed panel (orb_ui_art::generate +
  render → PNG) — headless, no alsa; /tmp/artdiff regenerates assets/ui from the
  generator. Both wiped on sandbox recycle; rebuild from memory/state.md.
  THE FOCUS WRAP: the fork has FIVE focus rows (interaction.rs's test had it right;
  keyboard.rs's old test wanted the original's four — updated to 4/2, wrap rem_euclid(5)).
  Count 423 (the plates' 18 controls; their bg rows don't parse as ctls).
  STILL OPEN: skin.rs 133/259 (transport.playing false after a click on a synthetic
  skin) and part_textures.rs 88 (the desk tile's +1 on resize) — failing since round 2's
  unverified changes; the last fully green ci was 3d7909e6. Needs a dedicated session
  with the tests runnable (alsa for linking orb-ui tests, or a stub).
- **Round 5 verdict** (8d550ea): the count/keyboard/interaction/switch_values failures FIXED
  (423, the wrap 5, the Lit fallback to the on part). THE BIG DISCOVERY: **the fork's test
  suite has NEVER been fully green** — 3d7909e6's "green" was the standalone only (the
  binaries); the ci's test gates only became effective after my rounds fixed the compile.
  The remaining failures are the fork's ORIGINAL debt: wired.rs 1180 (the loop_end 4*BAR
  init vs the test's 1-bar expectation — the LENGTH display says 16 steps, the state says
  4 bars: a real display/state mismatch to decide), wired.rs 1230/1268/1296/541 (the
  panel's knob defaults vs the engine's new-song bytes — the model's map vs the exe's
  ctor disagree per knob), skin.rs 133/259 (the synthetic-skin clicks don't reach the
  transport), part_textures.rs 88 (the desk tile's +1 on resize). NEXT SESSION: make the
  orb-ui tests runnable locally (alsa headers or a cpal stub) and align the suite with
  the fork's intended behavior, one cluster at a time. The UI asks of this round are
  done and visually verified via /tmp/artview.

## Modular Rack round (2026-12-03, commits feace3a, f504d95, 3905ab1)

- **Decisions (Elton, superseding the PDF plan).** The PDF said modules live ONLY in
  fork state, never in the .rbs binary — superseded 17:03: the module list + per-instance
  mods travel IN the .rbs, in new chunks the original ReBirth ignores, so a song opened
  in the original opens with the defaults, no error; a fork opening an old .rbs assumes
  defaults. **One canonical file `.rbse`** (17:21): a valid .rbs (same IFF CAT RB40) with
  the extra chunk; never save .rbs + .rbse side by side; the fork opens both .rbs and
  .rbse (17:22), and offers **"Exportar .rbs padrão"** (clean .rbs, no chunk, .rbse kept).
  **Assumption, unproven:** the original ignores an unknown RB40-level chunk — the spec
  fixes only DEVL/TRKL order and says RB40 order is not fixed; the fork's loader keeps
  unknown chunks. The compatibility check (open a chunked song in ReBirth 2.01) is
  required before release; fallback is the USRI spare space (ROADMAP 5.2).
- **What landed.** `feace3a` rbs: RKIT + RACK chunks under RB40 after TRKL (versioned,
  LE; RKIT = per-machine kit ref; RACK = kind byte + u32 id + drum kit ref; kit ref =
  Standard / Mod INFO name / User folder, 257 bytes). `f504d95` engine,player:
  per-instance drum kits (`rack.rs`: ModuleKind, KitSource, ModuleSpec, validate,
  build_modules, `SampleSet::composed`; `Frame.modules` + `set_modules`; player drain
  passes a no-op resolver until Phase 1 wires the mods folder). UI wiring (uncommitted
  at this writing): App.modules, `sampler_settings` carries modules, `samples_for` /
  `kit_for_ref` / `adopt_as` / `song_for_save` / `compose(modules)` in menu.rs +
  document.rs, `embed_refresh` plugin parity. **E0308 fixed 03/12:** `samples_for`
  called `SampleSet::composed(&a, &b)` where the `load` closure returns
  `Option<Option<Arc<SampleSet>>>`, so the let-else bound `Option<Arc<...>>`; fixed to
  `let (Some(Some(a)), Some(Some(b))) = ...` with a comment. **Tests:**
  `cargo test -p rbs` 31 + 4 pass; `cargo test -p orb-engine --lib` 313 pass, 2 ignored;
  corpus_golden 4 pass (bit-exact); `cargo test -p orb-ui --lib` **181 pass, 0 fail,
  1 ignored** (after the E0308 fix). Orb-ui integration tests were running when this
  entry was written. Clippy wasm not run in this sandbox yet (CI is the gate for it).
- **Docs.** memory/t9-rack.md partially updated (what landed + the .rbse format);
  still to add: the extensibility step-by-step (6.1) and the VST note. ROADMAP §5.2 /
  T9 and memory/t10-daw.md T10.8 + MIDI readiness still to update. The `.rbse` UI
  (browser filters, Save As .rbse default, Cmd::ExportRbs + Mode::ExportRbs +
  document::compose_standard, App-level open/save/export tests) is planned, not written.
- **Steer 6 (future architecture, no new delivery now).** Extensibility: adding a kind
  = ModuleKind variant + build_modules arm + RackKind byte + ModuleSpec to/from_rbs
  arms + editor/sequencing wiring + UI row + MIDI registration + tests; the mixer,
  persistence, wire and UI shell do not change per instrument. VST/VSTi: plugin is VST3
  (orb-plugin); load path keeps file bytes so chunks survive; embed_refresh now sets
  App.modules from the parsed bytes; remaining gap: divergent RKIT falls back to the
  plugin's single kit (Phase 1). MIDI (m-7): base already exists (MidiRuntime
  enumeration, Standard/Quick mapping, clock, plugin notes); open items: Options >
  MIDI device picker UI, hot-plug auto-reconnect, Windows loopback; per-module mapping
  registration is the next update's work.

## Skin / theme (Elton, 2026-12-03) — colors ONLY, vertical stack

- **17:42 skin colors** (from site/img/skin-openrb338.webp): TB-303 silver panel, green
  step buttons, amber display, black knobs, orange titles; TR-808 black panel, orange/red
  buttons, amber BPM display; TR-909 dark gray panel, amber pads, amber kit display, dark
  knobs/faders, amber/green LEDs; sampler 3-M4T1C dark panel, green waveform, dark buttons;
  rack warm wood sides, dark background, amber/green LEDs. Layout and function of every
  control unchanged — only panel colors/art. The Classic theme (original ReBirth bitmaps
  from the mod) is NOT changed; the recoloring is the modern SVG skin (orb-ui-art
  layout.rs/parts.rs + the pal palette in svg.rs; never hand-edit layout.tsv or SVGs;
  regenerate with `cargo run -p orb-ui-art -- gen && -- check`).
- **17:43 horizontal panel — SUPERSEDED 17:47.** The 17:43 order (machines side by side
  in a horizontal row) is withdrawn: it is ONLY the theme (colors) that changes; the
  arrangement stays one below the other as in the original ReBirth. No horizontal change
  was started (only the image was viewed). Free height stands: panel height may grow as
  needed, never shrink/cut controls.
- **Mockups (generated, NOT real captures — never use as screenshots).** All in
  site/img/, untracked at this writing: tela-tema-m4t1c.webp (whole screen, vertical
  stack, sampler below with PCF left / DELAY right, green waveform, REC/PLAY/LOOP/TRIM),
  tema-303.webp, tema-808.webp, tema-909.webp, tema-efeitos.webp, tema-efeitos-topo.webp.
  AI spelling errors to ignore: TB-308, TB-303 2.0, CEEO, scrambled step numbers on the
  303, "Roland" brand on the 808 (never use a brand name), garbled instrument labels
  (Low Conoa, MAucas), duplicated labels on the 909 (RIM SHOT x3, CLAP x2). The mockups'
  invented controls are NOT real: the 303's bottom hardware row (TEMPO knob, DC IN / SYNC
  / CV-GATE / AUDIO OUT jacks), the 808's TEMPO knob, the 909's 3x16 pad grid and 9
  faders, the effects mockups' 8-channel mixer (real: 4 channels), PCF with faders AND
  knobs for the same params (real PCF: 4 faders + mode switch), delay TIME/DAMP/MIX knobs
  (real: pan/feedback + triplet), SYNC/TAP, DISTORTION TONE, "EFX-338" title. Real labels
  and controls follow the ReBirth layout; the mockups are color/button/style targets only.
- **Effects rack position — CORRECTED 17:55, supersedes the 17:53 right-column order.**
  The effects rack sits in a HORIZONTAL strip at the TOP of the screen, together with the
  master: Master, Mixer, PCF, Delay, Distortion, Compressor side by side (reference:
  tema-efeitos-topo.webp). The machines (303, 808, 909, sampler 3-M4T1C, extras) stay one
  below the other BELOW that top strip, as in the original ReBirth. The sampler's own
  PCF/Delay stay in the sampler panel; the main effects rack is the top strip. The
  17:53 order (effects in the right column next to the mixer) is withdrawn. Free height
  still applies to the whole screen.
- **Per-machine color targets (from the separate mockups).** 303: brushed silver panel,
  orange TB-303 / BASS LINE title, 6 black knobs with orange ticks (TUNING / CUTOFF /
  RESONANCE / ENV MOD / DECAY / ACCENT), SAW/SQR selector, amber display "SEQ: 01
  PATTERN", PITCH / UP / ACCENT / SLIDE buttons, green square step buttons 1–16.
  808: black panel, orange titles, small per-instrument LEVEL/TUNING knobs, amber "120
  BPM" display, step buttons in a red → orange → yellow → green gradient, amber
  START/STOP and TAP. 909: dark gray textured panel, orange TR-909 / RHYTHM PROGRAMMER
  title, black knobs with orange markers, vertical faders with amber LEDs, amber pads,
  amber display "KIT: 909 STANDARD", amber "120 TEMPO". Effects strip: dark panels,
  orange titles, amber displays (PCF pattern, DELAY steps, DISTORTION gain, COMPRESSOR
  gain reduction), green/amber LED meters, orange/black knobs, wooden frame.
- **How to verify visually:** regenerate art (`-- gen && -- check`), then render the
  composed panel with orb_ui_art::generate + render into assets/ui/preview (panel_1x.png)
  and compare against the mockups above: per panel, check panel color, display color
  (amber), step/pad color (303 green, 808 red/orange/yellow/green, 909 amber), knob cap
  colors, and that no control moved or shrank. (The /tmp/artview + /tmp/artdiff helpers
  from round 5 were wiped on sandbox recycle; rebuild them from this entry.)

## Task 2 — sampler FX plates (NOT implemented yet)

- s3m_pcf: faithful copy of the original PCF, 82x111 at (526, 510), pattern display +
  arrows, mode vswitch BP/LP, FOUR faders freq/q/amt/dec (not knobs). s3m_delay: 70 wide
  x 115 at (16, 510), aligned with the pattern sections (ends 86; sampler plate
  bg_ondamoler starts x=98), steps display + arrows, triplet vswitch, exactly TWO knobs
  pan/feedback reflowed inside 70 px (original positions 12/53 do not fit: feedback at
  53 ends 71 + bleed 74; proposed pan 6, feedback 38, y=68; display (9, 23), arrows
  (29, 22), triplet switch (49, 22), triplet sign/note shifted left ~5 px). Engine:
  OwnDelay level/damp ARE used (level = wet gain, damp = feedback lowpass) — keep them
  at defaults (level 0.8, damp 0.3) and remove only the UI knobs; add `triplet: bool`
  to OwnDelaySettings (4/3 step length). model.rs: fader defaults 0/550/1000/300 for
  s3m_pcf, s3m handling in set_fader + set_switch (Studio Edit emission); app.rs reads
  faders + switch_position for mode/triplet. Counts: layout_has_every_control stays 423
  (s3m_pcf 10, s3m_delay 8); switches test 10 → 12. Master plates (PCF 148, DELAY 259,
  DIST, COMP) untouched. If a full-size plate genuinely cannot fit, stop and report
  measurements instead of shrinking.

## Dedicated FX rack per instrument (owner's decision 2026-12-03 18:01)

- **Routing (closed).** Each module instance may have its own dedicated FX rack,
  horizontal, same style as the top strip (PCF, Delay, Distortion, Compressor + each
  effect's controls), WITHOUT the Master section (no master volume, no master output).
  If the instrument has a dedicated rack it routes to it and NOT to the Master rack;
  without one it uses the Master rack (top strip) — the default. The dedicated rack has
  NO master outlet: its output goes to the Master, and the complete song is exported
  from the Master. Path: instrument → dedicated (if any) → Master → export.
- **UI.** Add/remove a dedicated rack per instrument; the rack shows clearly which
  instrument it belongs to. Proposed placement: a horizontal strip directly below its
  instrument's row — the skin planner is measuring this in memory/skin-topo-plano.md.
- **Persistence (.rbse).** Save which instruments have a dedicated rack and each
  effect's settings (RACK chunk extension or a new versioned chunk, to decide at
  implementation); absent = the instrument uses the Master. Old songs sound
  byte-identical. Recorded in memory/t9-rack.md (new section before "## Stages").
- **Engine precedent.** The sampler's own_pcf/own_delay is the mold for per-instrument
  FX; Distortion/Compressor per instrument is new work.
- **Tests required.** 808 with dedicated rack: processes only through it, then the
  Master; 808 without: directly through the Master; full export passes through the
  Master in both cases; .rbse round-trip keeps each instance's rack + settings.
- **Order.** Engine routing + model + persistence + tests first, then the UI rows
  (the UI depends on the top-strip skin layout). NOT implemented yet at this writing.
  The skin planner subagent was sent this as an addendum (placement + geometry + focus
  rows + the sampler-FX precedent) to include in memory/skin-topo-plano.md.

## Task 2 — verified details (Subagent B investigation report, 2026-12-03)

Read-only report, no files changed. It corrects two premises and pins the
implementation details; the skin planner (memory/skin-topo-plano.md §5) already
folded most of this in — this entry is the checklist to verify against when
implementing:
- Wood is **16** wide (0..16, 608..624), not 0..8; `bg_ondamoler` is **358x115
  at (98,510)**, not 366 at (90,510). No overlap exists today: s3m_delay 16..98
  meets the sampler exactly at 98; its defect is only the alignment break with
  the 70-wide pattern sections.
- s3m_delay reflow (70x115 at (16,510)): header bar 64 wide; title `S·DLY`
  centre x=35, letter-spacing 0.4; meter at local (51,3) (the 82-wide
  `fx_header` hardcodes meter x=63 — must take a meter-x param, in both
  parts.rs and layout.rs); triplet vswitch at local **(45,22)** (moved left 4
  so the glyph fits); triplet glyph arc shifted −4.6; knobs pan **(6,78)**,
  feedback **(38,78)** (`knob_gray`, y=78 not 58 — at 58 the titles end at
  89.2 and leave ~26 px dead gray at the bottom; at 78 the titles land at
  109.2, on the pattern sections' bottom rhythm; fallback y=68).
- Engine: `OwnPcf.mode` is **inverted vs the master** — master 1 = LP, OwnPcf
  0 = LP / 1 = BP. Stored switch 1 (LP) → `mode: u8::from(switch == 0)`.
  `OwnDelay` level/damp ARE used (wet gain, feedback lowpass); keep the fields,
  pin at defaults. **Divergence:** briefing says level 0.8, but today's knob
  default is **0.7** (model.rs) and `OwnDelaySettings::default()` is 0.0 with
  `sanitize()` only repairing non-finite values — writing `..Default::default()`
  would make the delay silent. Recommendation: pin **0.7** (preserve the sound),
  0.8 is a `Decide` for Elton if he wants it. Fader defaults 0/550/**999**/300
  (FADER_MAX is 999, not 1000) with `/999.0` conversion. Switch defaults:
  mode=1 (LP), triplet=1 (sixteenth) — the blanket 0 would mean BP + triplet
  at first boot. Own FX on/off default is OFF today — keep.
- UI wiring: `app.rs` reads s3m_pcf faders + `switch_position` for mode/triplet
  and writes level/damp as literals; `model.rs` needs an explicit s3m_pcf fader
  branch, an s3m arm in `set_fader` and in `set_switch` (Studio Edit emission,
  no `Set` event), removal of the s3m knob defaults, and `Panel::display()` arms
  for `s3m_pcf.pattern` / `s3m_delay.steps` (today the S displays paint only
  demo text). `behavior::switch_position` needs no change. Counts: 423 stays,
  switches 10 → 12.
- **Open questions:** (1) triplet fold formula — Round 2's `((2N+2)/3)` disagrees
  with the master's `length()` 3/4 ratio; re-derive from `delay.rs:19,49-56`
  before implementing (the skin plan §5.3 says scale the step length by 4/3);
  (2) level 0.7 vs 0.8 (Decide above); (3) fader defaults/conversion; (4) own-FX
  off default; (5) keep level/damp fields vs remove; (6) s3m header meters sit
  at 0 — wire `Bus::meter()` or accept; (7) knob height +20 vs +10, and the
  12 px seam gap 86..98 is accepted as-is (SEAM, same language as the focus
  bars).

## Interaction design: rack menus, VSTi slots, pattern editor per plugin
## (owner's decision 2026-12-03 18:12 — APPROVED, move to implementation)

1. **Add instrument / rack:** right-click on the rack (empty slot or background)
   opens "Add instrument" (303, 808, 909, 3-M4T1C, VSTi); a **+ button at the
   end of the rack** does the same (right-click alone nobody discovers).
   Right-click ON a module opens its menu: duplicate, remove, add dedicated FX
   rack, collapse, pattern editor, load mod/kit.
2. **VSTi in the rack:** the plugin occupies a slot like any instrument. Width
   adjusts to the plugin editor's width, with a limit + horizontal scroll if
   wider than the rack. Height is the editor's needed size. Collapse: button
   on the module bar; collapsed shows only the header with the name and the
   level. Collapse applies to **ALL** modules, not just plugins.
3. **Pattern editor per plugin:** via right-click, "Pattern editor" opens the
   floating editor linked to that instance (piano roll/grid, like the existing
   303/808/909 editors). Notes become MIDI and go to the plugin; the plugin's
   audio returns to the module's channel, passes through the dedicated FX rack
   if any, then to Master. Each plugin's pattern notes are saved in the .rbse,
   per instance.
4. **VST in the future:** OpenRB becomes a VST3 host — loads the .vst3, embeds
   its editor in the slot, sends the pattern editor's MIDI, receives audio.
   Focus on VST3; VST2 is out (discontinued). **What gets ready NOW:** the
   generic module slot with MIDI input and audio output (what a VSTi needs)
   and the routing (module → dedicated rack → Master). **The VST3 host itself
   is the next phase** — architecture design to be recorded in memory/t9-rack.md
   and the ROADMAP as future work (VST3 library, .vst3 loading, embedded editor
   per platform, MIDI in, audio out), not implemented now.
- A second planner subagent was spawned (read-only, no cargo) to produce the
  implementation plan in memory/rack-interaction-plano.md (menus, collapse,
  generic slot MIDI/audio, pattern editor per plugin, dedicated routing, VST3
  host design, chunk shape, tests, order of work). Implementation follows from
  that plan + the skin plan; the VST3 host stays docs-only this round.

## Rename: Reason 338 (owner's decision 2026-12-03 18:14, display name only)

- **What changed.** The product's display name is **Reason 338** (it was "Rebirth" in
  the app — window title, About, CLI usage — and "OpenRB-338" on the site). Changed
  in this round: window title + `run_native` name + start-error dialog title
  (`main.rs`, `.with_title("Reason 338")`), About `NAME` (`about.rs`), window/page
  titles (`menu.rs` `title_text`/`page_title_text`, "Reason 338 - <song>"),
  CLI usage + stderr prefixes (`main.rs`, `app.rs`), crash dialog + log header +
  stopped message (`crash.rs`, `web.rs`), VST3 plugin `NAME` + `VENDOR`
  (`orb-plugin/src/lib.rs`, shown in DAWs), web page title + loading/error screens
  (`orb-web/index.html`, `web.rs`), media-session artist (`media.rs`), MIDI client
  + virtual port names ("Reason 338", "Reason 338 Virtual In/Out",
  `midi_io.rs`/`midi.rs`), JSON song-document error (`json.rs`), the REAPER test
  fixtures (VST line + track name), README (title, prose, disclaimers), the site
  (title, og tags, alt texts, footer disclaimer), the Linux desktop `Name=`,
  macOS `CFBundleName`/`CFBundleDisplayName` (both packaging scripts), the
  standalone release title, and the package README.txt text.
- **Trademark warning (recorded).** "Reason" is a registered trademark of Reason
  Studios (formerly Propellerhead). **Elton was warned of the trademark risk and
  decided so anyway.** The disclaimers were strengthened to match: README and the
  site footer now say “Reason” is a trademark of Reason Studios and Reason 338 is
  not affiliated with or endorsed by them. The rename is display-only for now.
- **What did NOT change (internal names).** Repo `esaaraujo-lab/OpenRB-338`,
  crates `orb-*`, binaries `orb`/`orb-play`/`OpenRB-338`, `ORB_*` variables,
  `.rbs`/`.rbse` format, JSON schema URLs, config/log/temp paths
  (`OpenRB-338.toml`, `OpenRB-338.portable`, log/state folders), LRU/storage keys,
  diagnostic console/`say()` prefixes, the `with_app_id("Rebirth")` OS identifier,
  `StartupWMClass`, `CFBundleIdentifier` (`io.blacktie.rebirth`), the plugin `URL`
  const (upstream page), the `BASED_ON` attribution ("Based on OpenRB-338 by
  pingw33n"), `docs/building.md` (dev docs describing artifacts), `backlog/` history.
- **Deferred (needs Elton's call on the filename form).** Archive/folder/binary
  filenames still carry the old forms: `Rebirth-<version>-<target>.tar.gz|zip`,
  `Rebirth.app`, `Rebirth.svg`, `Rebirth.desktop`, `OpenRB-338.exe`,
  `OpenRB-338.vst3`, `OpenRB-338.clap` (removed by the installers). "Reason 338"
  has a space, so the filename form ("Reason-338"? "Reason338"?) is undecided —
  the display strings above already say Reason 338 while the files keep their
  names. Same for the release workflow globs (`Rebirth-*.zip`).
- **Silkscreen — NEXT BUILD, not this one (Elton 2026-12-03 18:15).** The name
  "Reason 338" is to be **silkscreened on the panel**, hardware-silkscreen style,
  in the **rack header / top effects strip**, in the theme's typography and colors
  (**amber on the dark panel, like the TB-303 / TR-808 / TR-909 titles**). The
  current skin build continues as-is: the panel wordmark art (`logo_anim.rs`
  `LOGO_PART`, `site/img/logo.svg`, `assets/readme/logo.webp`), the site images
  (`og.jpg`, `skin-openrb338.webp` and the theme mockups) and the About window's
  wordmark image still show the old name until that build. The silkscreen work
  belongs to the skin implementation (memory/skin-topo-plano.md), after the
  current build lands.

  **Nota (push 2026-12-03):** as mudanças de nome no
  `.github/workflows/standalone.yml` (título do release + texto das notas,
  "Rebirth" → "Reason 338") ficaram **fora** do commit `d3cc390`:
  o push foi rejeitado pelo GitHub — o token OAuth usado aqui não tem o
  escopo `workflow`, e o GitHub recusa criar/atualizar workflow sem ele. As
  mudanças estão no working tree, não commitadas; precisam de um push com
  escopo `workflow` (ou de `gh auth refresh -s workflow`).

## Rename: Reborn 338 (owner's decision 2026-12-03 20:26, display name only)

- **What changed.** The product's display name is **Reborn 338** (it was
  "Reason 338" since 18:14 today). Same scope as `d3cc390`, every "Reason 338"
  display string → "Reborn 338": window title + `run_native` name + start-error
  dialog (`main.rs`), About `NAME` (`about.rs`), window/page titles (`menu.rs`,
  "Reborn 338 - \<song\>"), CLI usage + stderr prefixes (`main.rs`, `app.rs`),
  crash dialog + log header + stopped message (`crash.rs`, `web.rs`, and the
  `crash.rs` test expectation), VST3 plugin `NAME` + `VENDOR`
  (`orb-plugin/src/lib.rs`, shown in DAWs), web page title + loading/error
  screens (`orb-web/index.html`, `web.rs`), media-session artist (`media.rs`),
  MIDI client + virtual port names ("Reborn 338", "Reborn 338 Virtual In/Out",
  `midi_io.rs`/`midi.rs`), JSON song-document error (`json.rs`), the REAPER test
  fixtures (VST line + track name), README (title, prose), the site (title, og
  tags, alt texts, footer disclaimer), the Linux desktop `Name=`, macOS
  `CFBundleName`/`CFBundleDisplayName` (both packaging scripts), the standalone
  release title, the package README.txt text, and the docs/plans
  (`docs/ui_spec.md`, `ROADMAP.md`, `memory/*.md`).
- **Why.** Elton chose **Reborn 338** from 4 suggestions (Reborn 338, Fênix 338,
  Acid Rebirth 338, Reasonix 338). "Reborn" is a generic word, so the trademark
  risk that attached to "Reason 338" is gone — the README/site-footer
  disclaimers still say "Reason" is a trademark of Reason Studios, because
  those refer to the other company's product, not ours. The approved logo is
  the phoenix plate `site/img/logo-reborn-338-phoenix.webp` (amber on dark
  metal, no subtitle).
- **What did NOT change (internal names).** Same list as the 18:14 rename, except
  the repo itself (see below): crates `orb-*`, binaries `orb`/`orb-play`/
  `OpenRB-338`, `ORB_*` variables, `.rbs`/`.rbse` format, JSON schema URLs,
  config/log/temp paths, LRU/storage keys, `with_app_id("Rebirth")`,
  `CFBundleIdentifier` (`io.blacktie.rebirth`), the plugin `URL` const (the
  upstream page), the `BASED_ON` attribution, `docs/building.md`, `backlog/`
  history. The VST suite plan's proposed bundle filenames follow the new name
  (`Reborn-338-Rack.vst3` etc., `memory/vst-plugin-suite-plano.md` §3/D4); the
  filename form ("Reborn-338"? "Reborn338"?) is still Elton's call.
- **Repo renamed too (Elton 2026-12-03 20:37).** GitHub `esaaraujo-lab/OpenRB-338`
  → `esaaraujo-lab/Reborn-338` (local remote already points at the new URL);
  the repo description is "Reborn 338 — bass line and drum machine: a modular
  ReBirth RB-338 recreation with TB-303, TR-808, TR-909 and the 3-M4T1C
  sampler". The repo + Pages URLs in code/docs/site follow the new name
  (`tools/build_site.py` `REPO`/`SITE_URL`, README releases links, `ROADMAP.md`);
  the site is now `https://esaaraujo-lab.github.io/Reborn-338/`. The local
  checkout folder, the crate/binary names and the upstream (`pingw33n/`) links
  do not change. The logo reference is now the approved phoenix plate
  `site/img/logo-reborn-338-phoenix.webp` (2736x912; + `.png` lossless and
  `-2x.png` 5472x1824), and the phoenix icon `site/img/icon-fenix.webp`
  (amber phoenix on dark) is the favicon / app icon.
- **Silkscreen — NOW, in the skin work (Elton 2026-12-03 20:23/20:26).** The
  18:15 decision ("Reason 338" silkscreened, next build) is superseded: the
  panel serigraphy is **"Reborn 338"**, in **both skins**, hardware-silkscreen
  style, in the rack header / top effects strip, theme typography and colors
  (amber on dark metal, per the logo). Nothing silkscreens "OpenRB-338" or
  "Reason 338" anywhere. The serigraphy lands in the skin implementation
  (`memory/skin-topo-plano.md`), this session, after this rename.

## Landing page logo: the phoenix (Elton 2026-12-03 20:45, priority)

- **What changed.** The landing page's header used the old `img/logo.svg` /
  `img/icon.svg`: now the header mark is the square phoenix icon
  (`img/icon-fenix.png`, the webp's white corners transparent, 512 px) and the
  header logo is the phoenix plate's metal only
  (`img/logo-reborn-338-plate.webp`, 2422x688, the photo's wood surround cut
  off). The link preview `img/og.jpg` is regenerated from the plate (1200x630,
  on the desk color), the favicon set is regenerated from the icon
  (`favicon-32.png`, `apple-touch-icon.png`, plus the `icon-fenix.png` link),
  and the "Open the web version" button's mark is the phoenix too.
- **How.** `tools/site_images.py --logo` (new mode): the plate crop box
  (158, 112, 2580, 800), found by the photo's brightness steps, asserted
  metal-grey at the corners; the icon's white corners flood-filled transparent
  (one seed per corner — the dark square touches the frame's edges, so the
  corners are four regions), alpha softened, tile 512/32/180 px. Verified by
  eye: header mock (icon + plate on the grey plate) and the og.
- **What did NOT change.** `img/logo.svg`, `img/icon.svg` and `img/favicon.svg`
  stay in the tree: the build test requires `img/logo.svg` in the output and
  the About window's wordmark is still composed from `logo.svg` — the About
  window and the desktop app icon migrate to the phoenix separately, with the
  panel serigraphy.

## CI: clippy `field_reassign_with_default` (2026-12-03 21:32)

- **What broke.** CI run 47231427966 (push `acc0287` + `c72349b`) failed the
  "clippy and test" job on all 3 platforms, at `cargo clippy --workspace
  --all-targets --locked -- -D warnings`; the test step never ran. The cause
  was NOT the rename (no "Reason 338" left in `crates/`): two rack-work tests
  built a `Settings` with `Default::default()` and then assigned its `modules`
  field (`crates/orb-player/src/wire.rs:1342`,
  `crates/orb-engine/src/rack.rs:339`), which clippy's
  `field_reassign_with_default` rejects under `-D warnings`. The local
  `cargo test -p orb-ui -p orb-plugin -p orb-player -p rbs -p orb-engine`
  was all green (29 binaries, 0 failed) — tests were never the problem.
- **Fix.** Both sites initialize the field in the struct literal
  (`Settings { modules: vec![...], ..Default::default() }`); the third site
  (`rack.rs:317`) reads the empty default first, so the lint does not fire
  there and it stays as-is. Verified with the CI's exact clippy command
  locally before pushing.

## Plano do host VST3 — T10 no ROADMAP (Elton, 2026-12-03 18:25)

- **O que pousou.** O plano completo da próxima fase — o Reason 338 como host
  VST3 — em `memory/vst3-plano.md`, com a seção T10 no `ROADMAP.md` (§4, §5.7
  e item 8 da §6) e referência cruzada entre os dois. Commit de docs (ver o
  SHA no relatório da sessão). Nada foi implementado; é só o plano.
- **Base (pesquisa `memory/vst3-host-pesquisa.md`):** crate `vst3-host` 0.11.2
  (MIT) dentro de um crate novo `orb-vst3-host`, sobre o `vst3` 0.3.0 (já na
  árvore); plano B: host na mão sobre o `vst3` 0.3.0 seguindo vibez/sonix/
  DAW-Fontelle. Fases 0–4: 0 spike fora do app (Dexed/Surge XT, Windows +
  macOS), 1 módulo VSTi no rack (pattern editor → EventList → canal → rack
  dedicado → Master), 2 editor embutido no slot (raw-window-handle/IPlugFrame;
  teste próprio no Windows — o embed do `vst3-host` só foi verificado no
  macOS), 3 persistência no `.rbse` (`RACK` v2 + `RPLG` v1 com caminho +
  class ID + blob de estado, módulo vazio se o plugin não estiver instalado),
  4 automação sample-accurate + compensação de latência.
- **Desempates registrados no plano.** A pesquisa pousou depois do plano de
  interação; onde divergem, vale o plano de interação §8 (`RACK` v2 + `RPLG`
  + `RFXD`, não "RACK/RKIT" da Fase 3 da pesquisa) e o `RPLG` v1 ganha o
  registro do plugin (caminho + class ID + nome/versão + blob em bytes crus,
  teto 16 MiB — a pesquisa dizia base64, que só valeria em JSON; no chunk
  binário, bytes crus). A nota do plano de interação §7.2 ("a pesquisa não
  existe neste checkout") está stale desde que o ficheiro pousou.
- **Pré-requisito.** O trabalho "AGORA" do plano de interação (menus, collapse,
  slot genérico, editor de pattern por plugin, rack dedicado, `RACK` v2 +
  `RPLG` + `RFXD`, dimensionamento do slot VSTi) — o host não começa antes
  dele. VST2 fora; CLAP descartado; v1 sem isolamento de processo (o
  isolamento é `Decide` do Elton antes da Fase 1); scan sempre fora do
  processo; Wayland puro documentado como "XWayland obrigatório".

## Suíte de plugins VST — T11 no ROADMAP (Elton, 2026-12-03 18:55)

- **O que pousou.** O plano completo da suíte de plugins VST em
  `memory/vst-plugin-suite-plano.md` (701 linhas), com a seção T11 no
  `ROADMAP.md` (§4 citação do pedido, §5.8, item 9 da §6) e referência
  cruzada entre os dois. Nada implementado; só o plano.
- **A suíte.** Um instalador com o rack completo + os separados (TB-303,
  TR-808, TR-909, 3-M4T1C, qualquer instrumento futuro) — todos com o rack
  Master com os efeitos. Base: crate novo `orb-plugin-single`, uma feature
  Cargo por instrumento, 4 class IDs novos (o rack mantém o atual).
  `.rbs`/`.rbse` abre no rack completo e nos separados (o módulo assume só o
  seu instrumento e preserva os outros byte a byte ao guardar). MIDI: o botão
  do rack completo gera um `.mid` tipo 1 (uma track por instrumento) e
  arrasta-o para a DAW; o Import do separado gera o clip do pattern com um
  clique; arrastar o instrumento do rack completo leva `.mid` + `.rbse` do
  módulo (patterns, kit/mod, FX dedicado colado) e o Import do separado lê-o.
- **Honestidade técnica (o ponto central).** Um VST3 não cria tracks nem
  instancia plugins na DAW — o mecanismo real é o arrastar do clip MIDI
  (`clip.rs`/`drag.rs`, task-203) + o ficheiro de estado do módulo + o botão
  Import. O fluxo C são dois gestos (arrastar + um clique no Import), não um.
- **.rbm.** Um `.rbm` por instrumento; viaja por referência (INFO name +
  SHA-256, resolvido na pasta de mods do plugin) no `.rbse` e embutido em
  base64 só no estado guardado no projeto da DAW; sem o mod, Standard +
  aviso, nunca falha o load. Risco aberto: as waves do sampler dependem do
  trabalho T8 de persistir o estado do 3-M4T1C no `.rbs` (`Decide` D5).
- **Pré-requisito.** O trabalho "AGORA" do plano de interação (editor de
  pattern por plugin, rack dedicado, `RACK` v2 + `RPLG`) + a setting de pasta
  de mods no plugin. O host T10 NÃO é pré-requisito (a suíte é o lado plugin).
- **Decides pendentes para o Elton (plano §12):** D1 fonte do Import, D2 o
  Master viaja no arrastar?, D3 os dois gestos do fluxo C, D4 forma do nome
  em ficheiros, D5 sampler sem waves?, D6 VSTi como plugin separado (só após
  T10), D7 dois 303s na song, D8 embutir o `.rbm` no estado do módulo?

## Rack modular nas duas skins (Elton, 2026-12-03 19:46)

- O rack modular é comportamento do app, independente da skin: AMBAS as
  skins (clássica e moderna) têm a opção modular de ADICIONAR mais
  instrumentos — o menu de botão direito + botão + no rack (303, 808, 909,
  3-M4T1C, VSTi) funciona nas duas, não só na moderna. O que muda entre as
  skins é o visual/layout.
- A moderna é a nova skin com o novo layout (faixa no topo, cores do tema,
  design dos mockups); a clássica é a moderna original renomeada, com o
  mesmo padrão horizontal e sem a fileira do sampler.
- Consequência para os módulos: o módulo da skin tem que existir o controle
  de adicionar instrumento (`rack.add` + menus de contexto) nas DUAS skins;
  o módulo 5 (interação do rack) tem como critério de aceite os testes de
  adicionar instrumento passando nas duas skins (clássica e moderna).

## Skin real Reborn 338 — implementada (Elton, 2026-12-03, commits cd057a5 + 15b3197 + cf8acb3)

- **O que é.** O mockup aprovado (`site/img/tela-efeitos-topo-full.webp`)
  montado de verdade como painéis vetoriais (`orb-ui-art`): painel 624 x 740,
  faixa de efeitos no topo (y 50..165) — MASTER 66 px, mixer CH1–4 reflowados
  para 44 px, PCF/DELAY/DIST/COMP 82 px — e as máquinas uma embaixo da outra
  (303, 303, 808, 909, 3-M4T1C) nas fileiras y 165/280/395/510/625. A segunda
  303 é idêntica à primeira e a 909 é a 909 certa (os erros da IA no mockup
  não entraram). O nome "Reborn 338" NÃO está serigrafado no painel ainda —
  a serigrafia entra nesta sessão (decisão 20:26), nas duas skins. Plano em
  `memory/skin-topo-plano.md`, spec em `docs/ui_spec.md` §19.1.
- **Cores.** Dígitos âmbar em tudo (`#ffb02e`); 303 prateada com títulos
  laranja escuro `#c14a00`, knobs pretos com ponteiro laranja e botões
  down/up/accent/slide verdes; 808 preta; 909 cinza escura com o hit
  principal (valor 2) âmbar `#ffb02e`; sampler escuro com onda verde; faixa
  escura com títulos laranja (`gHdrFxDark`, `gHdrMaster`).
- **Placas FX do sampler (Task 2).** S·PCF cópia fiel com os 4 faders
  (freq/q/amt/dec, 999 = cheio); S·DLY 70 px com steps, triplet e SÓ pan +
  feedback — os knobs level/damp saíram da UI, o engine mantém level 0.7 e
  damp 0.3 pinados (o som não muda). Triplet é entrada real do engine: 4/3
  de semicolcheia. Switches default: PCF em LP, delay em semicolcheias.
  Controles 423, switches 12.
- **Decisões registradas.** O nome CHn fica no pé da placa (não cabe entre o
  mute e o meter nos 44 px); o switch triplet fica em x 45 (49 cruzaria o
  glifo); os knobs do delay ficam em y 78; os 16 botões de passo continuam
  brancos (são compartilhados por todas as fileiras — verde neles é pergunta
  para o Elton); os números de lane/step do sampler continuam escondidos sob
  as teclas (desenho morto pré-existente, não tocado); a faixa fica fora das
  áreas de foco das fileiras (o clique no mixer muda o foco na skin clássica,
  mas não na moderna — o teste `classic.rs` compara o estado sem o foco e
  testa o foco à parte, por skin).
- **Screenshot.** `assets/ui/preview/panel_1x.png` (render do gerador, estado
  demo) — é o "screenshot real" desta skin; a tela viva no app (standalone)
  e na web fica para a revisão visual do Passo 6 e para os itens da fila
  (vertical, 303 igual ao mockup, web igual ao mockup).

## Fila depois da skin (Elton, 2026-12-03, ordens aprovadas, nesta ordem)

1. **Ajuste vertical (prioridade, 19:32):** a área dos instrumentos/rack
   ocupa toda a altura do viewport na web, no celular em pé, sem faixas
   vazias.
2. **303 igual ao mockup (19:32):** o TB-303 segue `site/img/tema-303.webp`
   nos painéis vetoriais; conferir no app web com print real.
3. **Web exatamente como o mockup (19:31):** o app web fica igual a
   `site/img/tela-efeitos-topo-full.webp` (layout, ordem, cores, estilo),
   menos os erros da IA; conferir com print real lado a lado com o mockup.
4. **Flags de build (18:47):** `rack-modular`, `skin-nova`, `fx-dedicado`,
   `vst-host` (desligado por padrão até o spike da Fase 0); CI com build
   estável + experimental e limpeza automática dos arquivos antigos.
5. **Fit-to-width na web (19:27) + vertical total e standalone fit
   (19:28):** o painel escala para a largura no celular em pé; o standalone
   ganha o mesmo fit. (Parte do item 1 acima; o que restar vai aqui.)
6. **Modo rádio aleatório no standalone (19:29):** autoplay aleatório da
   coleção (`Open Random from Collection`, rb-songs/rb-mods), com
   ligar/desligar, próxima música e o que está tocando; abrir uma música
   manualmente para o rádio.
7. **Skins clássica/moderna (19:41–19:46):** a moderna da build original
   vira a CLÁSSICA (mesmo padrão horizontal, sem a fileira do sampler); a
   interface nova vira a MODERNA; a clássica antiga (visual original do
   ReBirth) sai. O rack modular funciona nas DUAS skins.
8. **Deploy por instrumento (19:51):** cada novo instrumento finalizado é
   deployado na versão web para testes (deploy do Pages após pousar no main).

## Roadmap reordenado (Elton, 2026-12-03 19:48)

- **O que mudou.** A §6 do ROADMAP.md foi reescrita: a ordem antiga
  (T1 → T11) deu lugar a 9 fases — 1 Skin (em andamento), 2 Flags + limpeza
  do release (paralelo), 3 Fit web/standalone + rádio (paralelo, vitória
  visível), 4 Rack: motor (paralelo), 5 Rack: UI (depois de 1 e 4), 6 Host
  VST3 fases 1–4 (depois de 5), 7 Suíte T11 (depois de 5, paralelo com 6),
  8 Mods library + MIDI Windows + completar o sampler, 9 Android (por
  último). Cada fase com entrada e saída testáveis; o motivo de cada posição
  está escrito na §6.
- **Divisões e fusões.** A interação do rack foi dividida em motor (Fase 4,
  sem UI, paralela) e UI (Fase 5, depois da skin); o Passo 1 do plano de
  interação (layout dinâmico) foi fundido na Fase 1 (é o Passo 1 da skin).
  T2/T3 marcados como entregues; T5 (IPA) superseded; T6/T7 viraram
  disciplina permanente (§7). Referências cruzadas atualizadas
  (vst3-plano e vst-plugin-suite-plano apontavam para os itens antigos da §6).
- **Fila do agente da skin.** A ordem dentro da fila dele passa a ser: skin
  (Fase 1, com o 303) → flags (Fase 2) → fit + rádio (Fase 3). A Fase 2
  continua na fila dele (ele é dono do módulo de flags) — o "paralelo" da §6
  significa que a fase não depende da Fase 1, não que outro agente a faça.
- **Regra nova incluída (§7).** Deploy por instrumento (Elton, 19:51): cada
  novo instrumento finalizado é deployado na versão web para testes (deploy
  do Pages após o instrumento pousar no main).

## TB-303 placa larga (web-303-wide, commit 3d1c64e, 04/12/2026)

- **Feito.** `bg_tb303` 366→518 (x 90..608, largura toda do rack); knobs reespalhados (centros 122+56k, y 12); teclas brancas passo 33 (46+33i, 32,3 de largura), pretas em [78.7, 111.7, 177.7, 210.7, 243.7]; note/rest 318..378/379..439, flags 318+30.25i, back/step 447..508, display em (478, 25). Uma placa serve as duas fileiras. Só a moderna; clássica intocada (`classic.tsv` e partes congeladas fora do commit).
- **Paleta amostrada de `site/img/tema-moderno-303.jpg`.** Prata `g303top` #b9b9b9/#a7a5a6/#919193; bezel `g303bezel` #a3a3a3/#929091; verde `gPillGreen` meio #2dba54; âmbar do display fica #ffb02e (já na faixa amostrada #ebb972–#fecf77); rótulos laranja ficam #c14a00 (fora da lista de cores do brief). Rótulos da placa são os do painel real/`layout.tsv` — sub-rótulos embaralhados da imagem 8k ignorados.
- **Evidência.** `gen` exit 0 (331 arquivos); `check` 329 parts, 0 problemas; `fmt nightly-2026-10-18` exit 0; `layout.tsv` conferido (tune 197, cutoff 253, display 568, back 559, step 554.8, key0 147.65, key12 378.65, down 418.3, slide 509.05 — coordenadas do painel). Teste alto/foco atualizado (`skin/svg.rs`: `bg_tb303` 518×230).
- **Testes mortos pela VM, não por falha.** Suíte cheia `cargo test -p orb-ui --no-fail-fast` morta com SIGTERM duas vezes (drain do runtime, como a da 808); a corrida `--lib` também foi morta com SIGTERM após ~67 min, ainda compilando. As 9 falhas pré-existentes conhecidas (1 part_textures + 2 skin + 6 wired) não foram re-verificadas por uma corrida completa neste branch. Deploy da 303 autorizado pelo Elton em 04/12 13:08 com esta evidência.
- **QC `qc-reborn-338`: PARCIAL.** Verdes com evidência: gen/check/fmt, moderna só, sem SVG esticado, rótulos certos, cores amostradas, um commit, sem push ao main, sem deploy. Pendente por morte da VM: suíte completa de testes e `corpus_golden` (engine intocado).
- **Scratch.** `.qc-logs/` não commitado (a corrida `--lib` escreve lá) — apagar quando a corrida terminar.

## Decide — persistência do estado GENERATE/LFO (orb-338x-features, 04/12/2026)

- **Contexto:** Elton (20:59) mandou portar GENERATE/LFO do ORB-338X sem o formato `.rbsx`;
  o ORB guarda `GenState` (escala/key, seleções, LFO) no `.rbsx`.
- **Opções:** (a) novo chunk `RGEN` v1 no `.rbse`, corpo em linhas de texto como o
  `rbsx::encode`, restrito ao subconjunto (escala/key, sel/done/generated, LFO
  rate/amount/sync/shape); (b) estender o chunk `RACK` v2; (c) adotar `.rbsx`.
- **Decisão:** (a) `RGEN` v1, no mesmo padrão dos chunks fork `RKIT`/`RACK`/`RFXD` em
  `rbs/src/lib.rs` (tag 4 bytes, `u16` de versão, direto sob `RB40`). `gen_undo`/`gen_redo`
  e o estado do `Runner` ficam só em sessão. Detalhes em `memory/orb-338x-features-plano.md`
  §1.5/§2.5. Registrado pelo coordenador conforme o briefing da tarefa (fora do escopo:
  `.rbsx`).
- **Expansão de escopo (Elton, 04/12/2026 21:00): TODAS as funções do ORB-338X** — o que era
  fora do escopo (SOLO/MUTE, volumes, settings unificados, Inter) entra agora, com adaptações
  (abaixo); só `.rbsx` continua fora (substituído pelo `RGEN`).

## Decide — expansão ORB-338X: persistência, volumes, Inter (04/12/2026)

- **(6) Persistência GENERATE/LFO/FLIP/efeitos:** sem `.rbsx`; o estado vai no chunk `.rbse`
  `RGEN` (estendido do Decide anterior para cobrir FLIP e efeitos), mantendo `.rbs`/`.rbse` e
  a compatibilidade com o ReBirth original.
- **(8) Volumes das baterias (808 +5 dB, 909 +3,2 dB):** só em músicas NOVAS (defaults de
  música nova); músicas antigas continuam byte-idênticas.
- **(7) Fonte Inter:** já é a fonte da skin; este porte coordena com a frente da skin e NÃO
  duplica o trabalho de carregar a fonte.
- **Ordem:** GENERATE e LFO primeiro, depois LEDs/waveform/pitch preview, depois SOLO/MUTE,
  volumes e settings unificados.

## Decide — compatibilidade .rbsx (REVERSÃO, Elton 04/12/2026 22:08)

- **Ordem:** "nosso sistema deve ser compatível com rbsx tambem" — o Reborn abre e
  salva `.rbsx` (formato do ORB-338X: `.rbs` + chunk `OGEN`), além de `.rbs`/`.rbse`.
- **Revoga:** o Decide "persistência do estado GENERATE/LFO" (sem `.rbsx`, só `RGEN`)
  e o item (6) do Decide "expansão ORB-338X" (21:17, "sem `.rbsx`"). O `RGEN`
  continua valendo para `.rbse`; o `.rbsx` usa o `OGEN` do ORB. Os dois formatos
  valem agora.
- **Formato (lido em `~/workspace/src/ORB-338X/crates/orb-ui/src/rbsx.rs`, só leitura):**
  `HEADER="ORB-338X GENERATE 2"`, `TAG="OGEN"`, `EXTENSION="rbsx"`; chunk `OGEN`
  direto sob `RB40`, depois dos chunks da song; estado vazio não escreve chunk; song
  sem chunk abre com defaults; corpo em linhas `name=value` (`baze{n}.scale/key/
  random/alter/move/*.done/generated`, `baze{n}.{param}.lfo/amount/sync/shape`, `sub`,
  `limit`, `mixer_fx`, `mix_solo/mute`, `FLIP {dev}.flip/pan/lamps/solo/mute/kit/
  own{p}`, lanes `auto.<device>.<ctrl>` + points); decode tolerante (nomes
  desconhecidos ignorados, valores clampados, tracks fora da grade descartadas);
  migração v1→v2 `move_comp_to_channels` (compressor dos slots → COMP próprio de
  cada canal, `comp_in_slots = version < 2`).

## Plano — .rbsx (análise 04/12/2026 22:15, antes de codar)

- **Novo `crates/orb-ui/src/rbsx.rs`** (espelho do ORB, adaptado; sem mudança no
  crate `rbs` — o `Song.unknown` já mantém o chunk desconhecido): `TAG`, `HEADER`,
  `EXTENSION`, `is_rbsx(path)`, `Ogen { version, extra: Vec<String> }`, `decode`
  (header + `rgen::decode` no corpo, que já ignora linhas desconhecidas; as chaves
  GENERATE vão para o `GenState`, o resto — LFO, sub, limit, mixer_fx, FLIP, lanes,
  solo/mute — fica em `extra` como linhas verbatim), `encode` (header da versão
  guardada, 2 quando novo, + linhas `rgen::encode` + `extra`, pad par),
  `split`/`attach` sobre `rbs::Song.unknown`.
- **Sem migração v1→v2 no Reborn:** arquivo v1 re-salvo como `.rbsx` mantém o header
  v1 e as linhas intactas; o ORB migra ao ler. O Reborn ainda não possui o estado
  que a migração move (mixer_fx/FLIP), então não há nada para migrar aqui.
- **Carga (`App::adopt_as`, junto ao `RGEN`):** `split` tira o `OGEN` do
  `doc.source`; se presente, seu `GenState` vence o `RGEN` e o `extra` fica em
  `App::ogen`; `fresh()` limpa. Sem `OGEN`, comportamento atual.
- **Salvamento:** `song_for_save(rbsx: bool)`; `save_to_inner` passa
  `is_rbsx(path)`; `.rbsx` → attach `OGEN` (estado atual + `extra`) e `s.rgen =
  None` (uma só fonte de verdade no arquivo); `.rbs`/`.rbse` → como hoje (`RGEN`),
  `OGEN` removido do `unknown`. Export (`song_bytes`) e `web_restore_audio`
  passam `false`.
- **Browser:** `OpenSong`/`SaveSong` listam `rbs` e `rbsx`; `SaveSong` aceita nome
  `.rbsx` sem forçar `.rbs`. Sem prompt de formato nesta v1 (o `.rbs` do Reborn já
  guarda o GENERATE via `RGEN`).
- **Limitação conhecida:** ao salvar `.rbsx` → `.rbs`/`.rbse`, os campos só-ORB
  (FLIP, lanes, mixer_fx...) são descartados — igual ao ORB ao salvar `.rbs`.
- **Testes:** round-trip gen+extra+versão; v1 preservado; `split`/`attach` no
  `Song`; decode de corpo ORB real (amostra de `rbsx.rs::tests` do ORB).

## .rbsx — implementação (04/12/2026 23:00, branch orb-338x-features)

- **Feito:** `crates/orb-ui/src/rbsx.rs` (novo: `TAG OGEN`, `HEADER "ORB-338X
  GENERATE {v}"`, `is_rbsx`, `Ogen { version, extra }`, `decode`/`encode`/
  `split`/`attach`); `App::ogen` (`app.rs`); carga em `adopt_as` (OGEN vence o
  RGEN, `extra` guardado; `fresh()` limpa); `song_for_save(rbsx: bool)` —
  `.rbsx` escreve `OGEN` (estado atual + `extra`) e tira o `RGEN`, `.rbs`/`.rbse`
  como antes e sem `OGEN`; `song_bytes`/export e `web_restore_audio` passam
  `false`; browser `OpenSong`/`SaveSong` listam `rbs`+`rbsx` e `SaveSong` aceita
  nome `.rbsx`. Sem mudança no crate `rbs` (o `unknown` já mantém o chunk).
- **Testes:** `rbsx.rs` lib 8/8 (round-trip gen+extra+versão, v1 preservado,
  só-linhas-guardadas, formato inválido, `split`/`attach` via `Song::parse`/
  `write`, `is_rbsx`); integração `tests/rbsx.rs` 2/2 (abre `.rbsx` e salva
  `.rbsx` com o chunk intacto, abre `.rbs` e salva `.rbsx`, `.rbsx`→`.rbs` tira
  o `OGEN` e põe o `RGEN`).
- **QC `qc-reborn-338`:** fmt nightly pinado ok; clippy `-p orb-ui --all-targets`
  com as 4 flags do CI ok; lib `cargo test -p orb-ui --lib`: 222 passed, 5
  failed (`model::tests::every_switch_value...`, 3 `rack_layout`, 1
  `skin::svg`) — todos em módulos que nem o GENERATE nem o `.rbsx` tocam
  (o diff do GENERATE em `model.rs` é só adição, 97 linhas, sem deleção;
  `rack_layout`/`skin` intocados) — pré-existentes no main, não regressão.
  `cargo test -p orb-ui` completo (integração) NÃO rodado nesta sessão
  (build longo); o parent roda `scripts/qc.sh --ui`.
- **Quebra pré-existente encontrada e corrigida (o commit GENERATE 098de50 nunca
  compilou):** `scale.rs` dois testes `fn 303_2_...` (identificador inválido);
  `rng.rs` usava `web_time` (só existe no wasm32) — agora `std::time` no nativo;
  `menu.rs::song_for_save` E0502 (`rgen_of(&self.gen_state())` dentro da chamada
  com `link` mutável — estado calculado antes); `tests/menu.rs` 4 chamadas a
  `compose` sem os args `dedicated`/`rgen` (quebrado desde 1d0cfc5 no main: o
  target de teste `menu` não compilava); clippy `clone_on_copy` em
  `document.rs` teste (1d0cfc5). Tudo no mesmo commit do `.rbsx`, anotado na
  mensagem.
- **Limitação conhecida:** salvar `.rbsx` → `.rbs`/`.rbse` descarta os campos
  só-ORB (FLIP, lanes, mixer_fx...) — igual ao ORB ao salvar `.rbs`. Arquivo v1
  re-salvo como `.rbsx` mantém header v1 (sem migração no Reborn; o ORB migra
  ao ler). Reabertura no ORB verificada por identidade de formato (mesmo header,
  linhas e pad par do `encode` do ORB, com asserts nos testes), não rodando o ORB.
## Clonar a 303 do ORB-338X (orb-303-clone, 04/12/2026)

- **Ordem do Elton (21:24).** O desenho Pillow da 303 "ficou horrível" — clonar a 303
  REAL do ORB-338X (arte + layout + fiação de UI) e colocar no nosso projeto. Não
  desenhar nada. Este branch substitui o painel da 303 do `web-303-mockup-fix`
  (pausado; não tocar no worktree dele).
- **Mapeamento.** Plano completo em `memory/orb-303-clone-plano.md`: fonte
  `~/workspace/src/ORB-338X` (só leitura, HEAD `a48b117`); 79 entradas por 303 no
  `layout.tsv` dele + coluna MIX (`mixer1`); nosso painel 624×740 com fileiras da
  303 em y 165/280 e placa 518 de largura. Decisões: placa continua 518 (arte do
  ORB redesenhada a 518, nunca esticada); fileiras em y 165/280; coluna PATTERN
  não muda; sem marca ORB-338X; sem display por fileira; persistência via chunk
  `RGEN` (frente de funções); lógica GENERATE/LFO fora deste branch.
- **Estado.** Worktree `~/workspace/src/Reborn-338-orb-303-clone`, branch
  `orb-303-clone`, base `ad31989`. Mapeamento commitado; Worker 1 (arte + layout)
  lançado.
- **Adendo vertical (Elton, 21:42).** A única mudança no clone: tudo NA VERTICAL —
  fileiras 303 empilhadas como no nosso rack (tela de celular, fit-to-width), não
  no grid largo de desktop do ORB. Painel da 303 fica como no ORB. Decisão 11 no
  plano; Worker 1 avisado.
- **Adendo metálico com redes (Elton, 21:55).** Painel da 303 clonada metálico com
  redes metálicas — metal escovado + textura de grade/malha (tipo grelha de
  alto-falante, discreta e sóbria) na arte SVG do `bg_tb303`; layout e controles
  como no ORB, rótulos legíveis, preview a conferir. Decisão 12 no plano;
  Worker 1 avisado.
- **Fundo do painel aprovado (Elton, 22:05).** Usar
  `~/workspace/your_files/fundo-painel-303.svg` (366×115) como o fundo da 303
  clonada, no lugar do `bg_tb303.svg` do ORB; script reprodutível em
  `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py`, preview
  `fundo-painel-303.jpg`. Adaptar para 518 via o script; `<text>` → caminhos se
  o build exigir. PATTERN (`bg_pattern`) e MIX (`bg_mixer`) são SVGs separados.
  DEFEITO visto no preview: "EDIT STEP" colide com o 4º "RATE SYN WF AMT" —
  corrigir na portagem. Decisão 13 no plano; Worker 1 avisado.
- **Fundos 808/909/moderno aprovados (Elton, 22:11).** Os quatro fundos juntos são
  o conjunto do clone. `fundo-painel-808.svg` (preto metálico brilhante) no lugar
  do `bg_tr808.svg` do ORB; `fundo-painel-909.svg` (cores originais creme/laranja)
  no lugar do `bg_tr909.svg`; `fundo-painel-moderno.svg` (624×740, teal REBORN 338)
  como fundo do painel moderno. Script `fundos_808_909_moderno.py`. Conferir na
  portagem: 12 colunas do fundo da 909 (padrão ORB) vs 11 da nossa 909; 4 faixas
  de grade do moderno vs posições das fileiras. Decisão 14 no plano; Worker 1 avisado.
- **Reversão .rbsx (Elton, 22:08, registrada no plano).** "Nosso sistema deve ser
  compatível com rbsx tambem" — abrir e salvar `.rbsx` além de `.rbs`/`.rbse`.
  Reverte a decisão 6 (só `RGEN`, nunca `.rbsx`); a persistência é da frente de
  compatibilidade `.rbsx` (agente lançado em 22:08). O clone só guarda estado de UI.

## Merge orb-303-clone no main (05/12/2026, ordem do Elton)

- **Merge.** `orb-303-clone` (2b83396, 9 commits) no main (f2315ee), `--no-ff`.
  Conflitos resolvidos: `model.rs` (família `pattern_303` do HEAD +
  `step_led`/`channel_active`/`press_lfo_mode` do branch), `tests/menu.rs`
  (4 chamadas a `compose` com o `None` do HEAD), `state.md` (seções
  Decide/.rbsx do HEAD + seção do clone do branch).
- **Unificação do GENERATE (ponto 1).** As duas frentes tinham o mesmo gancho em
  paralelo: campo `generate_open` duplicado em `app.rs` e `toggle_generate`
  duplicado (`app.rs`, `Option<usize>`, sem limpar a lista; `generate.rs`,
  `usize`, limpando). Ficou um só campo (`pub`, `app.rs`) e um só
  `toggle_generate(&mut self, synth: Option<usize>)` (o dos chamadores do
  `controller.rs`, mais `generate_list = None` do outro); os 4 testes do
  `generate.rs` e o `controller.rs:308` passaram a `Some(k)`. O menu
  (`generate_ui`) já lia `App::generate_open` — agora é o único.
- **OGEN persiste LFO + SOLO (ponto 2).** A frente `.rbsx` NÃO tinha estado de
  LFO próprio: `GenState` só tinha escala/key/sel/done/generated e o `extra`
  só repassava as linhas do ORB. Ligado no ponto de extensão do próprio `rgen`
  (sem duplicar chunk/campos): `GenState` ganhou `lfo: [[LfoState; 5]; 2]`
  (rate/amount/mode, defaults 64/0/sem sync/sine — os do painel novo e do ORB)
  e `solo: [bool; 4]`; `rgen::encode`/`decode` escrevem/lêem as linhas no
  formato do ORB (`baze{n}.{param}.lfo/amount/sync/shape`, `mixer{n}.solo`);
  `rbsx::is_gen_key` inclui as novas linhas (sem elas duplicariam no `extra`);
  `gen_state()` lê do painel (`panel.value` dos knobs `_lfo`/`_amt`,
  `lfo_mode`, `solo`) e `set_gen_state()` devolve (`set_knob` com
  `knob_from_engine`; knob LFO só guarda estado de UI, não envia). Vale para
  `RGEN` e `OGEN` ao mesmo tempo. Testes novos: round-trip LFO/solo em
  `rgen.rs`, painel novo sem chunk em `generate.rs`, `state()`/`extra()` do
  `rbsx.rs` atualizados (as linhas LFO/solo saíram do `extra`).
- **Gaps do clone (NÃO corrigidos, para o Elton):** sem arco de valor nos knobs;
  sem números sobre os LEDs; `rvrb`/`cho`/`fla`/`pha` + `*_b` sobrepostos na
  MIX; tecla C ligar o comp e delay→feedback são adaptações desta frente
  (não são do ORB).
- **Gates (merge, 05/12/2026 ~01:30):** fmt nightly pinado ok; `cargo check
  -p orb-ui` ok; lib 230 passed 0 failed 1 ignored; rbsx 2/2; menu 78/78;
  interaction 23/23; song_mode_save 3/3; wired 39 passed 6 failed — OS MESMOS
  6 da lista dos 9 conhecidos (`~/workspace/ui-known9.log`, 39/6 idênticos),
  confirmados iguais no branch (`Reborn-338-orb-303-clone`) e no main: a lista
  não cresceu. (O "wired 12/12" do relatório do clone era uma corrida filtrada;
  o alvo cheio falha os mesmos 6 no branch e no main.) Suíte completa do
  `orb-ui` não rodada (VM); `scripts/qc.sh --ui` fica para o parent.

## Sampler MIX + clone da 909 com janela de wave (branch `sampler-mix-column`)

Ordem do Elton 05/12 12:46 (sampler = clone da 909, toda a extensão do rack, Mixer
na faixa) + refinamento 12:53 (sampler É a 909 com uma JANELA de wave para
manipular o sample; clone COM MAIS FUNÇÕES que a 909; pattern igual ao da 909
padrão; LOAD de sample por botão/lane, direto no botão do instrumento). Plano em
`memory/sampler-mix-plano.md`. Deploy da correção pré-autorizado pelo Elton em
12:54 ("Pode deployar") — quando integrar, deployar sem pedir de novo (a
integração e o deploy ficam com o agente principal; esta frente NÃO empurra para
o main nem deploya).

- **Decisões.** D1: a janela de wave NÃO cabe no painel sem quebrar o layout da
  909 → janela/painel próprio (duplo-clique no display de wave + Edit > 3-M4T1C
  Wave Editor...). D2: trim não-destrutivo no motor (`Settings.sampler_trim`,
  start/end em frames; a voz começa em `start` e para em `end`). D3: SMPL v2
  persiste o trim e o on da coluna; v1 continua lendo (trim = faixa total, on = ligado). D4: pattern sai de
  dentro do painel e vira a coluna `pattern_s3m` à esquerda (igual à `pattern4`
  da 909). D5: LOAD por lane = duplo-clique no pad da lane. D6: `mixs3m` só com
  o conjunto primário (sem variantes `*_b`/`rvrb`/`cho`/`fla`/`pha` — o sampler
  não tem faces FLIP) e SEM delay nem PCF (o sampler não tem nenhum dos dois: o padrão da 909, Elton 05/12 13:39 — a MIX tem só dist/comp). D7: fileira = `["pattern_s3m", "ondamoler", "mixs3m"]`;
  `mixer5`/`s3m_pcf`/`s3m_delay` saem da fileira (só na banda de FX dedicado).
  D8: `solo` → 5 entradas. D9: o medidor da MIX fica escuro (0) — o player só
  reporta 4 channel meters; estender para 5 é outra frente. D10: identidade do
  sampler mantida (dark + onda verde). D11: `frame_cost` fora de escopo (o Elton
  ainda não decidiu: subir o teto ou reduzir shapes). D12: sem delay nem PCF no
  sampler (Elton 05/12 13:39) — a MIX perde os knobs (só dist/comp) e as placas
  próprias `s3m_pcf`/`s3m_delay` saíram da fileira; elas seguem como templates da
  banda de FX dedicado (Módulo 5) — PROPOSTA, não decisão: tirar o delay e o PCF
  também do rack dedicado do sampler é mudança no sistema de rack dedicado e fica
  para o Elton confirmar (o agente não decide sozinho).

- **Progresso (passos 2–4).** Arte refeita e verificada: `ondamoler` 366→518×115
  (wave 428 de largura, sem grade de pattern), `bg_mixs3m` e `bg_pattern_5`
  novos; `orb-ui-art check` 386 parts × 3 scales, 0 problemas. Fiação: `mix_target`/
  `mix_channel` generalizados (303s + `mixs3m`→canal 4, alvos `mixer5.*`/`s3m_*`);
  `solo` → 5 entradas; fileira 4 = `["pattern_s3m", "ondamoler", "mixs3m"]`;
  `press_sampler_pattern`/`sampler_enabled` (on da coluna) + `sampler_settings`
  (bus mudo quando off); testes `interaction`/`classic` atualizados. `cargo check
  -p orb-ui` em andamento (VM carregada — o parent roda os gates do main em
  paralelo). Commits c79bfe9 (arte) + 91ae113 (fiação), push do branch feito. Sem delay nem PCF na
  MIX (D12, Elton 05/12 13:39).

- **Progresso (passos 5-6).** Janela de wave (`wave_editor.rs`: lane BD..RC, envelope
  grande, START/END em frames, LOAD/Clear; abre por duplo-clique no display de
  wave e por Edit > 3-M4T1C Wave Editor...); trim nao-destrutivo no motor
  (`Settings.sampler_trim`, voz com start/end, `default_trim`); SMPL v2 (trim +
  enabled, v1 ainda parseia); `Frame.wave_region` escurece fora do trim no display;
  LOAD por duplo-clique no pad da lane (`focus_toggle`). Testes novos: trim no motor,
  SMPL v2 no `rbs`, `tests/wave_editor.rs` (abre/troca lane/menu/fecha). `docs/ui_spec.md`
  paragrafo 19. Falta: gates + QC (passo 7), revisor independente.

## Layout review — espalhamento 909/sampler, zero vãos (branch `layout-review-sampler-909`)

Ordem do Elton 05/12 14:38 (espaços vazios; sampler no modelo antigo, cópia fiel
da 909 com os botões; S·DLY/S·PCF laterais fora; visual interligado) + reforço
14:50 (zero vãos no rack inteiro; o que sobrar depois de espalhar, preencher no
mesmo padrão, não deixar vazio) + 14:51 (seguir o padrão da 808: a fileira da
808 é a referência de preenchimento, controles até o MIX; NÃO tocar na 808) +
14:56 (o sampler NÃO precisa da janela de Wave: sem display de wave no painel e
sem janela do editor; o espaço fica com os botões) + 15:03 (KNOBS: o sampler é
réplica fiel da 909 — as duas fileiras de knobs por lane, TUNE/LEVEL + DEC,
cabem junto com os 16 steps, PATTERN e MIX; nada de cortar os knobs; LOAD por
botão/lane continua, cada sample no seu lugar).

- **Merge de `origin/sampler-mix-column` @ b4831c5 + @ 0886ddf.** Mergeado
  nesta branch (base main 197b566; commits 28273fc e 73cc8d4); 12 arquivos em
  conflito no primeiro merge, resolvidos como união dos dois lados (clone
  808/909 + sampler-mix): `row_of_section` (arte + skin) com `mix808`/
  `mix909`/`tr808f`/`tr909f` e `pattern_s3m`/`mixs3m`; `mix_channel` 0..=4
  (`mixs3m` = canal 4) com `mix_target` especial para o sampler (só
  PAN/level/DIST/COMP, sem DELAY/PCF); `solo: [bool; 5]` + `drum_mute`/
  `drum_solo`/`flip`/`pan`/`lamps` no `Panel` e no `GenState`; `bg_mixs3m` na
  face partilhada `mix_column_bg`. O segundo merge traz o 0886ddf (rack
  dedicado do sampler só DIST/COMP — `s3m_pcf`/`s3m_delay` fora da banda e
  das branches de `press`); resolveu 2 conflitos (o teste de contagem e o
  doc de `mix_target`, ambos mantidos do lado do clone). Bug achado na
  resolução do primeiro merge e corrigido no segundo: `layout()` chamava
  `tr909()` duas vezes e duplicava 69 controles no `layout.tsv`; o teste de
  contagem foi corrigido para o número verdadeiro, 840. Arte regenerada pelo
  `gen` (nunca editada à mão). Integração final: sampler-mix primeiro,
  depois esta branch — ou só esta, pois ela já contém o sampler-mix até
  0886ddf; decisão do supervisor.
- **Vazio 1 — a 909 (frente).** `tr909`: conteúdo até x=452 (último step
  450,4; `rc_level`/`rc_tune` até 446), MIX em 538: ~86 px de painel
  perfurado vazio à direita da lane RC. Causa: o clone alargou o painel para
  518 e manteve as coordenadas de conteúdo do ORB (painel 366).
- **Vazio 2 — a face FLIP/KIT da 909 (`tr909f`).** Conteúdo até x=452
  (`pan11` 446, `fx11_*` 452), MIX em 538: os mesmos ~86 px vazios, mesma
  causa, face distinta não nomeada na revisão (o briefing mandava conferir as
  duas faces). O mesmo espalhamento corrige as duas faces de uma vez
  (`FLIP_X_909` move os pares MUTE/SOLO da frente e os PAN/lamps do FLIP).
  Medido em `assets/ui/layout.tsv` do main 197b566; as 303s foram medidas e
  NÃO são o segundo vazio (conteúdo até 517, banda do teclado até 526 abs,
  MIX em 538: 12 px de margem com parafuso, não vão); a 808 está fora por
  ordem (14:51) — sua face FLIP (`tr808f`, até 364,5) não se toca.
- **Espalhamento canônico (padrão da 808) — FEITO (commit do espalhamento).**
  No ORB as fileiras de bateria preenchem o painel: as colunas e os step keys
  se espalham por toda a largura até o MIX. O clone manteve as coordenadas do
  ORB (painel 366) no painel de 518. Correção aplicada: escala uniforme
  448/366 = 1,224 em todas as coordenadas x do conteúdo da 909 e do sampler
  (448 = início do MIX em coords relativas; 366 = largura do painel do ORB):
  `KNOBS_909`, `FLIP_X_909`, `chip_909`, `led_909`, chips/nomes/faixas do
  `bg_909_face`, `STRIP_909` (31,8; 411,2 = 16 × 25,7), segmentos
  `tr909.legend`/`names`, `STEP_X0_909`/`STEP_DX_909` (29→35,5; 21→25,7),
  `LEVEL_S3M`/`TUNE_S3M`, pads e LOAD do sampler. Medido no `layout.tsv`
  regenerado (commit 1a4f2c3): último knob (RC) termina em 523,1 abs; último
  step em 527,4 abs; face FLIP em 530,4; MIX em 538; 840 controles. Nenhum
  preenchimento avulso foi preciso: o
  espalhamento bastou nas duas fileiras (nenhum painel/controle de
  preenchimento adicionado). Testes de hit atualizados junto (`behavior.rs`
  `before::tr909_hit`/`tr909_step` com a mesma matemática float dos
  segmentos, `instrument_selection`, `interaction.rs`, `wired.rs`) e
  `docs/ui_spec.md`.
- **Sampler sem wave (Elton 14:56 — reverte o refinamento de 12:53 e o D1 do
  plano sampler-mix).** Removidos: `crates/orb-ui/src/wave_editor.rs` e
  `crates/orb-ui/tests/wave_editor.rs` (módulo + testes), `pub mod
  wave_editor`, o campo `App::wave_editor`, o item Edit > 3-M4T1C Wave
  Editor... (`Cmd::WaveEditor`), o duplo-clique no display de wave, o
  controle `ondamoler.wave` do `layout.tsv`, o inset da wave no `bg_ondamoler`,
  `paint_wave` + os campos `Frame::{wave, wave_slices, wave_region}` +
  `wave_for_paint`/`wave_region`/`envelope_of` + `sampler_waves`/
  `sampler_wave_len`, e o parágrafo "The wave editor" de `docs/ui_spec.md`
  §19. Nenhum menu/botão abre a janela removida. O Clear de lane vivia só na
  janela (sem outra UI de Clear): uma lane agora só é substituída por LOAD.
- **Trim (SMPL v2) sem UI — Decide para o Elton.** O trim não-destrutivo
  (`Settings.sampler_trim`, voz com start/end, SMPL v2 com trim + on da
  coluna, leitor v1 compatível) foi feito para o editor de wave e ficou sem
  nenhuma UI que o ajuste (nada o altera; o padrão é a faixa total). NÃO
  removido aqui: manter a persistência ou remover o trim é decisão do Elton.
  Divergência a reconciliar na integração: o agente do sampler-mix está
  removendo a wave POR COMPLETO no trabalho não commitado dele (inclui o trim
  e o SMPL v2 no motor/`rbs`); esta branch mantém trim + SMPL v2 por ordem
  (Decide) — se a remoção completa dele entrar primeiro, esta branch conflita
  nesse ponto e o supervisor decide.
- **KNOBS por lane (Elton 15:03) — FEITO, junto com o espalhamento.** As
  fileiras LEVEL (y 28) e TUNE/DECAY (y 49) do plano sampler-mix NÃO estavam no
  resultado do merge como planejado: o emissor mergeado as tinha em y 64/84
  (para desviar da wave). Com a wave fora, voltaram para y 28/49 (plano) e os
  steps para y 85,4 (o da 909); nada foi cortado: knobs + 16 steps + PATTERN +
  MIX cabem juntos. LOAD por botão/lane continua (duplo-clique no pad + pill
  LOAD, agora em x 374,6 com o rótulo em 401,5).
- **Decide — PATTERN à esquerda ou à direita.** O Elton disse "os paterns
  ficam no painel direito" (14:38), ambíguo. A 909 clonada e a ordem dele de
  04/12 põem o PATTERN na coluna ESQUERDA de cada fileira, inclusive o
  sampler — mantido à esquerda (`pattern_s3m` 16..86). Fica como Decide para
  ele confirmar.
- **Pendente (fora desta frente).** As placas `s3m_pcf`/`s3m_delay` saíram
  da BANDA de FX dedicado com o merge do 0886ddf (`emit_fx_band` agora clona
  só `s3m_dist`/`s3m_comp` para a banda do sampler): a fileira do sampler é
  só `pattern_s3m` + `ondamoler` + `mixs3m` e nenhum `s3m_delay`/`s3m_pcf`
  renderiza no nível da fileira nem na banda. As seções-template `mixer5`/
  `s3m_pcf`/`s3m_delay` seguem no `layout.tsv` (a fiação da MIX aponta para
  elas); o `rack_layout` já as exclui do painel-base do rack.
- **Não tocado.** 808 (placa de outro agente), 303s (só leitura como
  referência; medidas: sem vão), rack de efeitos superior, motor (só
  layout/arte/fiação de UI).
