# Sampler 3-M4T1C — clone da 909 com MIX — plano

Ordem do Elton: 05/12 12:46 (sampler = clone da 909, toda a extensão do rack, Mixer
na faixa) + refinamento 12:53 (sampler É a 909, clone COM MAIS FUNÇÕES que a 909;
pattern igual ao da 909 padrão; LOAD de sample por botão/lane, direto no botão do
instrumento) + 13:39 (SEM delay nem PCF no sampler) + 14:56 (SEM janela de wave —
sem ela os botões não cabem; o espaço fica com os botões) + 15:03 (KNOBS por lane
como a 909 — TUNE/LEVEL e DEC por lane — COM LOAD de sample por lane). Base: main
`2c919a1`. Branch: `sampler-mix-column`. Deploy da correção pré-autorizado pelo
Elton em 12:54 ("Pode deployar") — quando integrar, deployar sem pedir de novo (a
integração e o deploy ficam com o agente principal; esta frente NÃO empurra para o
main nem deploya).

## Decisões

- **D1 — SEM janela de wave (Elton 05/12 14:56, SUPERSEDE a D1 original).** A
  janela de wave saiu do projeto: sem ela os botões não cabem; o espaço fica com
  os botões. Não há display de wave no painel nem editor de wave (módulo
  `wave_editor`, menu Edit, duplo-clique) — removidos; o sample sempre toca
  inteiro. A D1 original (janela separada porque não cabia no painel) está
  revogada pela ordem do Elton.
- **D2 — SEM trim (Elton 05/12 14:56, SUPERSEDE a D2 original).** O trim
  não-destrutivo morreu com a janela: `Settings.sampler_trim`, `Panel.sampler_trim`,
  `Voice.end` e o teste de trim foram removidos; a voz toca o sample inteiro.
- **D3 — SMPL volta a v1 (Elton 05/12 14:56, SUPERSEDE a D3 original).** Sem trim
  e sem on persistido, o chunk volta à versão 1 (patterns + params + lanes); v2
  nunca foi lançada (só existiu neste branch), então não há compat a preservar.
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
  selecionada) continua. É o caminho para a biblioteca própria de samples do Elton
  (15:07 — one-shots ainda não localizados; possível navegador de biblioteca depois,
  fora deste branch).
- **D6 — coluna MIX do sampler (`mixs3m`) só com o conjunto primário** (activity,
  solo, meter, pan, level, dist/comp + labels, eq_hi/mid/lo, `c`) — sem as
  variantes `*_b`/`rvrb`/`cho`/`fla`/`pha` (o sampler não tem faces FLIP; as
  variantes sobrepostas foram gap do clone da 909) e SEM delay nem PCF (o sampler
  não tem nenhum dos dois: o padrão da 909, Elton 05/12 13:39).
- **D7 — fileira = pattern_s3m + ondamoler + mixs3m.** `mixer5` sai da fileira
  (substituída pela `mixs3m`; os ids `mixer5.*` continuam como alvos canónicos via
  aliasing, `app.rs` não muda). `s3m_pcf` e `s3m_delay` saem da fileira E do rack
  dedicado do sampler (D12, 0886ddf): o sampler não tem delay nem PCF em lugar
  nenhum; as seções no TSV ficam como templates mortos, nunca desenhados. A MIX
  não tem knob de delay nem de PCF (D6, Elton 05/12 13:39).
- **D8 — solo do sampler.** `solo: [bool; 4]` → `[bool; 5]`; `channel_active(4)`
  usa `mixer5.mute` + `solo[4]` (o bus do sampler já é o canal 5 do mixer).
- **D9 — medidor da MIX.** A coluna `mixs3m.meter` aponta para `mixer5.meter`
  (aliasing), mas o player só reporta 4 channel meters (`channel_meters: [u8; 4]`,
  `link.rs:1328`) — o medidor fica escuro (0) até uma frente estender os medidores
  do player para 5 canais. Gap registrado, não corrigido aqui.
- **D10 — identidade do sampler mantida.** Painel dark + verde, nunca o
  gunmetal+laranja da 909. Motor inalterado (11 lanes + AC, LOAD por lane, SMPL).
- **D11 — `frame_cost` fora de escopo.** A fileira ganha ~16 controles; o teto
  (805 shapes vs 680/650) é pré-existente e o Elton ainda não decidiu (subir o
  teto ou reduzir shapes). Registrar em `state.md`, não corrigir aqui.
- **D12 — sem delay nem PCF no sampler, em lugar nenhum (Elton 05/12 13:39).**
  A D12 original (proposta: placas como templates do rack dedicado, pendente do
  Elton) está SUPERSEDEDA: o revisor independente devolveu o branch por isso
  (1 defeito) e a remoção foi feita (0886ddf) — o rack dedicado do sampler é
  DIST e COMP só; `s3m_pcf`/`s3m_delay` não chegam ao rack, ao menu nem ao motor.
- **D13 — sem janela de wave (Elton 05/12 14:56).** Ver D1/D2/D3.
- **D14 — KNOBS por lane como a 909 (Elton 05/12 15:03).** Já atendido pelo desenho:
  LEVEL por lane na fileira 1 da 909 (y 28) e TUNE/DEC por lane na fileira 2 (y 54,
  flam em 76) — 11 LEVEL + 14 TUNE/DEC, os mesmos controles por lane que a 909
  (sem ATTACK/TONE/SNAPPY, que são síntese da 909 e não existem para samples) —
  COM LOAD por lane (D5). Nada a construir; só registrar.

## Geometria (fileira 4, y 625–740)

- `pattern_s3m.bg` (16, 625, 70, 115) + `ondamoler.bg` (90, 625, 518, 115)
  + `mixs3m.bg` (538, 625, 70, 115). Fileira 624 de largura, igual às outras.
- Painel 518: nomes das lanes + LOAD pill no topo; fileiras LEVEL (y 28) e
  TUNE/DECAY (y 54, flam em 76) nas colunas da 909 (x 9/30/50, 72/92, 114/134,
  156/176, 198/218, 240, 260, 282, 302, 324, 344); sem wave screen (Elton 05/12
  14:56 — a faixa virou botões); steps em x0=29, dx=21, y 85.4, com a faixa de
  números 1–16 abaixo (y 103.6), como a 909.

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
5. **Janela de wave + trim: REMOVIDO (Elton 05/12 14:56).** O passo foi feito
   (b4831c5: `wave_editor` + trim + SMPL v2) e depois REVERTIDO: sem janela de
   wave, sem trim, SMPL de volta a v1 (D1/D2/D3). O painel voltou a ser a cópia
   fiel da 909: LEVEL em y 28, TUNE/DECAY em y 54 (flam 76), steps em y 85.4 com
   números, sem wave screen.
6. **LOAD por lane**: duplo-clique no pad da lane → picker para aquela lane
   (web `Pick::Sample` com a lane; nativo `rfd`). FEITO: `focus_toggle` abre o
   picker da lane do pad (`studio_load`); o botão LOAD do painel continua
   carregando na lane selecionada.
7. **Gates + QC**: `orb-ui-art check`, fmt pinado, `cargo check -p orb-ui`,
   `cargo test -p orb-ui --lib` (alvos: model/menu/interaction/rbsx), testes
   novos (mixs3m, pattern_s3m), skill de QC, push do branch.

## Verificação

- `cargo run -p orb-ui-art -- check` (partes × 3 escalas, 0 problemas).
- Painel do sampler com 624 de largura, pattern_s3m à esquerda, MIX à direita,
  knobs LEVEL/TUNE/DEC nas fileiras da 909, 16 steps com números; sem wave screen
  e sem editor de wave; duplo-clique num pad carrega sample naquela lane; `.rbs`
  padrão continua sem o sampler (Opção A).
