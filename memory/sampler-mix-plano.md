# Sampler 3-M4T1C — clone da 909 com MIX + janela de wave — plano

Ordem do Elton: 05/12 12:46 (sampler = clone da 909, toda a extensão do rack, Mixer
na faixa) + refinamento 12:53 (sampler É a 909 com uma JANELA de wave para manipular
o sample; clone COM MAIS FUNÇÕES que a 909; pattern igual ao da 909 padrão; LOAD de
sample por botão/lane, direto no botão do instrumento). Base: main `2c919a1`.
Branch: `sampler-mix-column`. Deploy da correção pré-autorizado pelo Elton em 12:54
("Pode deployar") — quando integrar, deployar sem pedir de novo (a integração e o
deploy ficam com o agente principal; esta frente NÃO empurra para o main nem deploya).

## Decisões

- **D1 — janela de wave separada.** O editor de wave NÃO cabe no painel (518×115)
  sem quebrar o layout da 909 (2 fileiras de knobs + 16 steps + lanes + nomes).
  É uma janela/painel próprio que abre do sampler: duplo-clique no display de wave
  do painel + Edit > 3-M4T1C Wave Editor... (mesmo padrão das janelas de pattern
  editor: `App::open_wave_editor`, módulo `wave_editor`, `Editor` com `open`).
- **D2 — trim não-destrutivo no motor.** `Settings.sampler_trim: [(u32, u32); 11]`
  (start/end em frames; `end = u32::MAX` = até o fim); a voz começa em `start` e
  para em `end`. O trim chega ao motor pela caixa de Settings (re-enviada a cada
  `StudioUiEvent::Edit`, como os outros parâmetros do sampler) — nenhum comando novo.
- **D3 — SMPL v2.** O trim persiste no chunk `SMPL` (versão 2: após as lanes,
  11 × (u32 start + u32 end)) e mais 1 byte com o on da coluna de pattern (o
  sampler ligado/desligado). Leitor v2 lê v1 (trim = faixa total, on = ligado).
  Arquivos v1 nunca foram lançados (o chunk nasceu no rework, mergeado há horas),
  então a quebra de leitura por leitores v1 é aceitável — registrada aqui.
- **D4 — pattern igual ao da 909 padrão.** O controle de pattern sai de dentro do
  painel e vira a coluna `pattern_s3m` à esquerda da fileira (70×115, igual à
  `pattern4` da 909: 1–8, BANK A–D, SHUFFLE, STEPS com ▲▼). Os controles in-panel
  (pattern1-8, bankA-D, shuffle, steps) saem do `ondamoler`. O estado é o mesmo
  (`sampler_pattern` 0–31, `sampler_bank`, `sampler_patterns` 32×194) — só muda o
  lugar; o `press`/`look` do sampler passam para a seção `pattern_s3m`.
  O nome é `pattern_s3m` e não `pattern5`: as bandas de módulo já usam
  `pattern5` para a primeira barra extra, e `Panel::press` rejeita
  `patternN` com N ≥ 4 por essa razão — a coluna fixa do sampler não pode
  colidir com ela. O on da coluna (`pattern_s3m.on`) é o `sampler_enabled`
  do painel (o equivalente ao row enabled da 909): desligado, o bus do
  sampler fica mudo (`sampler_settings`); persiste no SMPL v2 (D3).
- **D5 — LOAD por botão/lane.** Duplo-clique no pad da lane abre o picker para
  aquela lane (o pad já seleciona + audiciona com um clique). O pill LOAD (lane
  selecionada) continua; a janela de wave também tem LOAD/Clear para a lane
  selecionada.
- **D6 — coluna MIX do sampler (`mixs3m`) só com o conjunto primário** (activity,
  solo, meter, pan, level, dist/comp + labels, eq_hi/mid/lo, `c`) — sem as
  variantes `*_b`/`rvrb`/`cho`/`fla`/`pha` (o sampler não tem faces FLIP; as
  variantes sobrepostas foram gap do clone da 909) e SEM delay nem PCF (o sampler
  não tem nenhum dos dois: o padrão da 909, Elton 05/12 13:39).
- **D7 — fileira = pattern_s3m + ondamoler + mixs3m.** `mixer5` sai da fileira
  (substituída pela `mixs3m`; os ids `mixer5.*` continuam como alvos canónicos via
  aliasing, `app.rs` não muda). `s3m_pcf` e `s3m_delay` saem da fileira (só na
  banda de FX dedicado, como as placas da 909). A MIX não tem knob de delay nem
  de PCF (D6, Elton 05/12 13:39).
- **D8 — solo do sampler.** `solo: [bool; 4]` → `[bool; 5]`; `channel_active(4)`
  usa `mixer5.mute` + `solo[4]` (o bus do sampler já é o canal 5 do mixer).
- **D9 — medidor da MIX.** A coluna `mixs3m.meter` aponta para `mixer5.meter`
  (aliasing), mas o player só reporta 4 channel meters (`channel_meters: [u8; 4]`,
  `link.rs:1328`) — o medidor fica escuro (0) até uma frente estender os medidores
  do player para 5 canais. Gap registrado, não corrigido aqui.
- **D10 — identidade do sampler mantida.** Painel dark + onda verde, nunca o
  gunmetal+laranja da 909. Motor inalterado (11 lanes + AC, LOAD por lane, SMPL).
- **D11 — `frame_cost` fora de escopo.** A fileira ganha ~16 controles; o teto
  (805 shapes vs 680/650) é pré-existente e o Elton ainda não decidiu (subir o
  teto ou reduzir shapes). Registrar em `state.md`, não corrigir aqui.

## Geometria (fileira 4, y 625–740)

- `pattern_s3m.bg` (16, 625, 70, 115) + `ondamoler.bg` (90, 625, 518, 115)
  + `mixs3m.bg` (538, 625, 70, 115). Fileira 624 de largura, igual às outras.
- Painel 518: nomes das lanes + LOAD pill no topo; fileiras LEVEL (y 28) e
  TUNE/DECAY (y 49) re-espalhadas nas colunas da 909 (x 9/30/50, 72/92, 114/134,
  156/176, 198/218, 240, 260, 282, 302, 324, 344); wave screen alargada
  (6–206, y 18–58); steps em x0=29, dx=21, y 98.

## Passos

1. **Plano** (este arquivo + `state.md`). Commit. FEITO (03f88fd).
2. **Arte**: `bg_ondamoler` 366→518 (re-lay out, sem títulos de pattern);
   `bg_mixs3m` (na lista partilhada `mix_column_bg`); `bg_pattern_5`;
   emissores `ondamoler` (re-espalhar, sem grade de pattern), `pattern_s3m`
   (espelho de `pattern4`), `mixs3m` (espelho de `mix303`, só o primário);
   `gen` + `check`. FEITO (c79bfe9; check 386 parts x 3 escalas, 0 problemas).
3. **Fiação MIX + fileira**: `mix_channel`/`mix_target`/`is_mix_section` para
   `mixs3m` (pan/level → `mixer5.pan`/`mixer5.level`; dist/comp →
   `s3m_dist.amount` / `s3m_comp.ratio` — sem delay nem PCF, D6);
   `row_of_section` + `app.rs:673` (pattern_s3m/mixs3m → fileira 4);
   `rack_layout.rs` fileira 4 = `["pattern_s3m", "ondamoler", "mixs3m"]`;
   `solo` → 5 entradas.
4. **Coluna de pattern**: `press`/`toggle_on`/`look` de `pattern_s3m` no estado do
   sampler; remover a grade in-panel do `ondamoler` (emissor + `press` +
   `look` + `toggle_on`). FEITO (91ae113, com o passo 3; check -p orb-ui + fmt pinado OK).
5. **Janela de wave + trim**: módulo `wave_editor` (janela egui, padrão dos
   pattern editors); abre por duplo-clique no display de wave e por
   Edit > 3-M4T1C Wave Editor...; mostra o envelope da lane selecionada em
   grande + START/END (corte) + LOAD/Clear; `Panel.sampler_trim` +
   `Settings.sampler_trim` + voz com start/end no motor; SMPL v2 +
   `document.rs` (`smpl_of`/`apply_smpl`); `docs/ui_spec.md` §19. EM CURSO (módulo
   `wave_editor` + trim no motor + SMPL v2 escritos; gates rodando).
6. **LOAD por lane**: duplo-clique no pad da lane → picker para aquela lane
   (web `Pick::Sample` com a lane; nativo `rfd`). FEITO: `focus_toggle` abre o
   picker da lane do pad (`studio_load`); o botão LOAD do painel continua
   carregando na lane selecionada.
7. **Gates + QC**: `orb-ui-art check`, fmt pinado, `cargo check -p orb-ui`,
   `cargo test -p orb-ui --lib` (alvos: model/menu/interaction/rbsx), testes
   novos (mixs3m, pattern_s3m, trim, SMPL v2), skill de QC, push do branch.

## Verificação

- `cargo run -p orb-ui-art -- check` (partes × 3 escalas, 0 problemas).
- Painel do sampler com 624 de largura, pattern_s3m à esquerda, MIX à direita,
  wave alargada; duplo-clique na wave abre o editor; trim corta o sample e
  persiste no `.rbse` (reabrir a música mantém o corte); duplo-clique num pad
  carrega sample naquela lane; `.rbs` padrão continua sem o sampler (Opção A).
