# Plano — 3-M4T1C como bateria de samples com o motor da TR-909

Ordem do Elton 05/12/2026 03:23, aprovada 03:25 ("Se for possível clona e já
implementar"). Base: main `0d7d8ea` (merge do clone da 303). Branch:
`sampler-909-engine`, worktree `~/workspace/src/Reborn-338-sampler-909`.

O 3-M4T1C deixa de ser o sampler por slices e passa a ser uma bateria de
samples com o MESMO MOTOR da TR-909: cada instrumento (lane) carrega um
sample (kick, snare...), comporta-se exatamente como a 909 (patterns de 16
steps, mesmos controles), com identidade visual própria, sem adição de novas
máquinas no rack, e salva a track com os samples embutidos no nosso `.rbse`.

## 0. Fatos verificados no código (não re-derivar)

- **Motor da 909** (`crates/orb-engine/src/tr909.rs`, 1005 linhas): params 33
  bytes (`Params = [u8; 33]`, `DEFAULT_PARAMS`); 1 pattern = 194 bytes
  (shuffle, length, 16 steps × 12 colunas: AC + 11 instrumentos BD SD LT MT
  HT RS CP CH OH CC RC, `PATTERN_LEN = 194`, `PATTERNS = 32`); step function
  dispara as colunas em ordem decrescente com accent 0.8 (valor 1/3) ou 2.0
  (valor 2/4) e flam que re-dispara valores > 2 a 1.5; vozes nas classes de
  `crate::drums` (`DrumOutput, Dual, Filter, Pitched, Simple, VoiceMut`,
  `render_split`); samples do kit via `crate::samples::SampleSet`.
- **Sampler atual** (`crates/orb-engine/src/studio/sampler.rs`, 663 linhas;
  `studio/sampler/{markers,warp}.rs`; `studio/mod.rs`): 8 lanes (`LANES = 8`),
  cada lane com `steps: Vec<u8>` de `STEPS = 64*16` (1024 steps), `Mode`
  (OneShot/AutoCut/Gate/Loop), `slices` 0/8/16/32/64, warp, gater, sidechain;
  1 `Wave` por lane (`waves: [Option<Box<Wave>>; LANES]`), 4 vozes por lane.
  O `Studio` (bus, sends, convolver, `sampler_bus`) é o caminho de áudio da
  fileira — o `Sampler` é só o sequenciador + vozes dentro dele. A UI é a
  fonte da verdade: `Panel::sampler_settings()` (`crates/orb-ui/src/app.rs`
  ~1283) monta o `studio::Settings` inteiro a cada Edit e a parte de áudio
  troca-o por inteiro (`replace_settings`).
- **O sampler NÃO persiste hoje.** `memory/t8-sampler.md`: "the RBS
  persistence of the row's state ... [is] what remains in T8". O estado da
  fileira vive só na sessão (UI → Settings JSON). Não há nada do sampler no
  `.rbs` nem no `.rbse`.
- **O formato `.rbs` tem 4 dispositivos, sem slot para um 5º.**
  `docs/RBS42.txt` (linhas 56–71, 93–131): `DEVL` tem ordem fixa de 9 chunks
  (Mixer, Delay, PCF, Dist, Comp, 303, 303, 808, 909) e `TRKL` tem ordem fixa
  de 9 tracks (mixer, tb303_1, tb303_2, tr808, tr909, delay, dist, pcf,
  comp). `crates/rbs/src/lib.rs`: `TRACK_NAMES` (9), `CHANNELS` (4),
  `Song { tb303: [Tb303; 2], tr808: Drums, tr909: Drums, tracks: [Track; 9],
  rkit, rack, rfxd, rgen, unknown }`. O chunk `909 ` tem 6239 bytes
  (`DrumKind::Tr909::size()`), 32 patterns. Não existe onde guardar um 5º
  dispositivo no `.rbs` padrão. Ver §1 — isto muda a leitura da
  compatibilidade pedida.
- **Chunks próprios do fork** (`crates/rbs/src/lib.rs` ~862–1280): vivem
  direto sob `RB40` com `u16` de versão no início do corpo; `Song::parse`
  lê-os, `Song::write` escreve-os só quando presentes; chunks desconhecidos
  sob `RB40` são guardados como lidos (`Unknown`). Precedente: `RKIT` (kits),
  `RACK` v2 (módulos), `RFXD` (FX dedicado), `RGEN` (GENERATE). O original
  ReBirth ignorar chunk desconhecido em nível `RB40` é uma SUPOSIÇÃO
  registrada em `memory/state.md` (via `crates/orb-engine/src/rack.rs`),
  ainda não vista no original — o plano não depende dela para abrir no
  ORB/OpenRB (eles usam o mesmo leitor de chunks), mas o teste de abrir no
  ReBirth comum continua devendo essa confirmação.
- **Carregador de samples NÃO está no main.** O trabalho `sampler-formats`
  (branch `origin/sampler-formats`, commit `72c4c99`: FLAC, OGG Vorbis,
  AIFF-C + WAV/AIFF/MP3; `crates/orb-engine/src/studio/symphonia.rs` novo +
  `crates/orb-engine/tests/sampler_formats.rs` + bits de UI) nunca foi
  integrado — está 7 commits atrás do main. Passo 0 é rebasá-lo.
- **Adicionar máquinas** (o que sai): `App::add_module`
  (`crates/orb-ui/src/app.rs:613`), controle `rack.add`
  (`crates/orb-ui/src/embed.rs:517`, `rack_layout.rs:338,701,714,727,890`),
  menu "Add instrument" (`crates/orb-ui/src/rack_menu.rs`, `menu.rs:1623`,
  `controller.rs:266`). Duplicar/remover/recolher ficam. O slot genérico
  (Passo 4, `ModuleSlot` + `Command::ModuleMidi`) fica para os módulos já
  presentes — só some a UI de adicionar.
- **Decide D5 (plano T11 §12, `memory/state.md`): "sampler sem waves?"** —
  a pergunta aberta sobre as waves do sampler no estado guardado. Este
  trabalho responde-a: as waves vão embutidas no chunk `SMPL` (§4).
- **Identidade visual atual do sampler:** painel `bg_ondamoler` 358×115
  (`crates/orb-ui-art/src/parts.rs:3015`, `ondamoler_bg`), escuro com onda
  verde; placas próprias `bg_s3m_pcf` (82×111) e `bg_s3m_delay` (70×115);
  `bar_s3m` "3-M4T1C". A 909 clonada agora é industrial (gunmetal + laranja,
  fundos `fundo-painel-909-industrial.svg`, frente de clone 808/909 em
  andamento) — a identidade nova do sampler tem de ser OUTRA cor/linguagem.
- **Rack fixo hoje:** 5 fileiras (303, 303, 808, 909, sampler). O `RACK`
  chunk já guarda a lista de módulos; sem o `+`, músicas antigas com módulos
  extras continuam a carregar (só não se adicionam novos).

## 1. A compatibilidade — o achado que muda o plano (ler primeiro)

O brief dizia "os dados de pattern vão no `.rbs` padrão; [ORB/OpenRB]
ignoram o chunk `.rbse` e tocam os sons sintetizados da 909". **Isto não é
implementável como um 5º dispositivo:** o `.rbs` não tem onde guardar os
patterns de um 5º dispositivo (§0: `DEVL`/`TRKL` de ordem fixa, 9 chunks).
As duas leituras possíveis:

- **Opção A (recomendada, a implementar):** os patterns do 3-M4T1C (em
  forma 909: 32 × 194 bytes) + os samples embutidos vivem SÓ no chunk
  próprio `.rbse` (`SMPL`, §4). O `.rbs` continua um song normal de 4
  dispositivos. No ORB-338X / OpenRB / ReBirth comum, a música abre sem
  erro e toca os 4 dispositivos padrão byte-idênticos; **a parte do 3-M4T1C
  fica silenciosa/ausente nessas versões** (os samples e os patterns dela
  só existem no Reborn). "Compatível" = abre sem erro e nada do padrão se
  perde. É a única leitura sem perda.
- **Opção B (espelho com perda, NÃO recomendada):** ao exportar `.rbs`
  padrão, dobrar os patterns do 3-M4T1C dentro do slot da 909 (OU dos steps
  por coluna) para que outras versões ouçam o ritmo do sampler como 909
  sintetizada — ao custo de PERDER os patterns da 909 verdadeira no ficheiro
  exportado. Só se o Elton pedir explicitamente.

**Decide para o Elton (registar em `memory/state.md`):** A (o `.rbse` leva
tudo do sampler; fora do Reborn a parte dele some, o resto toca igual) ou B
(o `.rbs` padrão sacrifica a 909 para o sampler soar). A implementação segue
com A; se ele escolher B, só o Passo 5 (exportar) muda. Nada no motor, na
UI ou no chunk depende desta escolha até ao Passo 5.

## 2. Motor — o 3-M4T1C vira um segundo 909 de samples

Princípio: **não duplicar o sequenciador da 909.** O 3-M4T1C reutiliza a
máquina de patterns da 909 e troca só a voz (síntese → sample).

- **Passo 0 — rebase do `sampler-formats`.** Rebasar `72c4c99` sobre o main
  actual (ou cherry-pick `studio/symphonia.rs` + `tests/sampler_formats.rs`
  + os bits de UI de LOAD) e integrá-lo como base deste branch, com os
  testes `sampler_formats` verdes. Sem o carregador não há LOAD por lane.
- **Novo núcleo** (`crates/orb-engine/src/studio/sampler.rs`, reescrito;
  apagar `studio/sampler/markers.rs` e `warp.rs` e os testes do modelo
  antigo):
  - Banco de patterns em forma 909: 32 patterns × 194 bytes (shuffle,
    length, 16 steps × 12 colunas AC + 11 instrumentos). Reutilizar os tipos
    e as constantes de `tr909.rs` (`PATTERN_LEN`, `PATTERNS`, colunas
    `AC..RC`, `sound::`) em vez de copiar — se a 909 mudar, o sampler muda
    junto. Lanes: **11** (BD SD LT MT HT RS CP CH OH CC RC) + coluna AC —
    confirmação do Decide §9.3 (o sampler actual tem 8 lanes; a 909 tem 11
    instrumentos).
  - Step engine com a semântica da 909 (`tr909.rs` doc): a cada step novo,
    accent (0.8 / 2.0) e disparo das colunas em ordem decrescente; flam
    re-dispara valores > 2 a 1.5. Implementar chamando/partilhando a lógica
    da 909 (extrair para uma função comum se o custo for baixo; se não,
    espelhar com teste de igualdade contra a 909).
  - Vozes: 1 sample por coluna (`Wave` por lane, como hoje), pool de vozes
    por coluna (manter 4 como hoje, ou 2 como a alternância BD da 909 —
    medir; o comportamento audível é o mesmo). Sem warp, sem slices, sem
    gater, sem sidechain por lane (o sidechain global do `Studio` fica).
    Params por instrumento no layout de 33 bytes da 909
    (`LEVEL/TUNE/DECAY`, `FLAM`, `ACCENT`): LEVEL → ganho do sample, TUNE
    → pitch (resample), DECAY → envelope de fim. Sem sample na lane, a
    coluna toca silêncio (nunca cai para síntese — o sampler não é uma 909).
  - Manter o caminho de áudio do `Studio`: `sampler_bus` (PCF/Delay
    próprios, sends, meters), `dedicated` FX (Passo 5), `replace_settings`
    por troca inteira. O `Sampler` novo continua a ser o campo
    `Studio.sampler`; nada muda em `frame`/`process` para os 4 canais
    fixos. O `drum_patterns`/`drum_gain_db` de `Settings` não mexe (é dos
    808/909 nativos).
  - `Lane` antigo morre: `Mode`, `slices`, `warp_*`, `gater_*`,
    `sidechain_*` por lane somem (o `sanitize` e os testes do modelo antigo
    vão com eles). `audio_file::Wave` fica (é o que o carregador devolve).
- **Testes do motor** (novos, `crates/orb-engine/src/studio/sampler/tests.rs`
  reescrito): pattern de 16 steps dispara o sample certo na coluna certa;
  accent 0.8/2.0 e flam iguais aos da 909 (teste de igualdade contra
  `Tr909`); lane sem sample = silêncio; `corpus_golden` verde (músicas
  antigas byte-idênticas — o sampler antigo não persistia, por isso nenhuma
  música antiga carrega estado dele).

## 3. UI — identidade visual própria (não confundir com a 909)

- **Painel novo** em `crates/orb-ui-art` (`parts.rs`/`layout.rs`, `gen` +
  `check`; nunca editar `layout.tsv`/SVG à mão): mesma geometria da 909
  (366×115, 16 botões de step, bloco PATTERN 1–8/BANK/SHUFFLE/STEPS, 2
  fileiras de knobs pequenos) mas **outra cor/linguagem**: manter a língua
  do sampler actual (escuro + onda verde — o verde é o marcador do 3-M4T1C
  desde o mockup v2) e NUNCA o gunmetal+laranja da 909 industrial. O
  `bg_ondamoler` é redesenhado nesta língua; a wave screen pinta o sample
  da lane seleccionada (`ondamoler.wave`); LOAD por lane (picker/drag, como
  hoje); 11 pads de lane + AC; knobs LEVEL/TUNE/DECAY por instrumento;
  PCF à esquerda e DELAY à direita ficam (mockup v2 do sampler).
- **Dono do estado muda:** hoje `Panel::sampler_settings()` monta o
  `Settings` inteiro a cada Edit. Os patterns (32 × 194 bytes) e o mapa
  lane→sample passam a viver no documento/modelo (`model.rs` /
  `document.rs` — o plano de implementação nomeia o sítio exacto) e a serem
  a fonte da verdade; o `Settings` continua a ser a caixa que viaja para o
  áudio, montada a partir do documento. Sem isto não há o que guardar no
  `SMPL`.
- **Clássica congelada** (`15b3197`, sem fileira de sampler): só a moderna
  muda, como manda o QC.

## 4. Persistência — chunk `SMPL` no `.rbse`

- **Chunk novo** em `crates/rbs/src/lib.rs`, no padrão `RACK`/`RGEN`:
  tag `SMPL`, corpo a começar por `u16` versão (v1), `Song.smpl:
  Option<Smpl>`, parse tolerante a versão (v1 lida; versão desconhecida =
  erro como nos outros chunks do fork), `Song::write` escreve-o só quando
  presente. Conteúdo v1: 32 patterns em forma 909 (32 × 194 bytes) + params
  33 bytes (layout da 909) + por lane: nome do ficheiro, formato e os bytes
  originais do sample embutidos. Músicas antigas (sem `SMPL`) carregam o
  sampler vazio (patterns vazios, sem samples) e escrevem de volta
  byte-idênticas.
- **Tamanho (Decide §9.2):** tecto total de samples embutidos (recomendado
  16 MiB, precedente do T10) — acima disso, aviso e a lane fica sem sample;
  nunca falhar o load. Guardar os bytes originais (FLAC/OGG/WAV/MP3 como
  vieram), não re-encodar.
- **Exportar `.rbs` padrão:** tira o `SMPL` (a acção já existe no plano;
  confirmar que existe no código — QC item 4). Com a Opção A (§1) nada mais
  muda; com a Opção B, o exportar dobra os patterns no slot da 909.
- **Testes de formato** (`crates/rbs`, `crates/orb-ui/tests/`):
  round-trip `.rbse` (patterns + samples idênticos); `.rbse` → `.rbs`
  tira o `SMPL` e os 4 dispositivos ficam byte-idênticos; `.rbs` antigo
  abre sem `SMPL` e escreve igual; abrir o `.rbse` no leitor de chunks
  confirma que os chunks padrão não mudam.

## 5. Remover a adição de novas máquinas

- Some: o botão `+` (`rack.add`), o menu "Add instrument" (contexto do
  espaço vazio + barra de menu), `App::add_module` e os itens de menu que o
  chamam (`menu.rs:1623`). Os testes que esperam `rack.add`
  (`rack_layout.rs` ~701–891) são actualizados/removidos.
- Ficam: duplicar/remover/recolher, o slot genérico e o `RACK` chunk (as
  músicas antigas com módulos extras continuam a carregar; só não se
  adicionam novos). A remoção vale para TODOS os kinds (303/808/909/
  sampler/VSTi) — o rack é fixo.
- Avisar a frente do VST (`vst-plugin-4-canais`, coordenador a correr): os
  4 canais dela já são fixos, por isso nada muda lá; só confirmar que nada
  no plugin dependia do `+`.

## 6. Interacções com as outras frentes

- **VST melhorado** (coordenador a correr, branch `vst-plugin-4-canais`):
  avisar da mudança do sampler e da remoção do `+`; o canal do sampler no
  VST é a máquina nova (909 de samples), não o de slices.
- **Clone 808/909** (frente a correr, fundos industriais já criados):
  a identidade nova do sampler tem de ser diferente da 909 industrial —
  coordenar a cor antes de fechar o painel.
- **303-fix** (`web-303-mockup-fix`, pausado, substituído pelo clone):
  não tocar. **sampler-load** (`web-sampler-load`, pausado): o trabalho de
  LOAD+skin dele é substituído por este — avisar o principal quando este
  branch avançar, para não haver duas frentes no mesmo painel.

## 7. Passos, por ordem

0. Rebase/integração do `sampler-formats` (`72c4c99`) — o carregador.
1. Motor: núcleo novo do sampler (§2) + testes do motor.
2. UI: painel novo + controlos + dono do estado (§3).
3. Remover `rack.add` (§5).
4. Chunk `SMPL` + guardar/carregar (§4).
5. Exportar `.rbs` padrão (segundo o Decide §1).
6. Docs: `memory/t8-sampler.md` actualizado, `docs/ui_spec.md` § de
   formatos, `memory/state.md` (Decides + estado).
7. Gates + QC (`scripts/qc.sh --ui` quando a VM deixar; senão os gates
   direccionados + o relatório honesto do que não correu).

## 8. Critérios de aceitação

1. O 3-M4T1C toca como a 909: mesmos 16 steps, accent e flam iguais
   (teste de igualdade contra `Tr909`).
2. Cada lane carrega um sample (FLAC/OGG/AIFF/WAV/MP3) e toca-o no step;
   lane sem sample = silêncio.
3. O sampler por slices morreu: nenhum `Mode`/`slices`/`warp`/`gater` no
   código nem na UI.
4. Visual distinto da 909 (painel próprio, onda verde, `bar_s3m`
   "3-M4T1C"); clássica intacta.
5. Sem `rack.add` em lado nenhum (botão, menus, `add_module`); duplicar/
   remover/recolher funcionam; músicas com módulos extras carregam.
6. A track guarda com os samples embutidos (`.rbse` + `SMPL`) e reabre
   idêntica; `.rbs` padrão exportado tira o `SMPL` e os 4 dispositivos
   ficam byte-idênticos; músicas antigas byte-idênticas (`corpus_golden`).
7. Uma música guardada no Reborn abre no ORB-338X/OpenRB sem erro
   (verificado por identidade de formato + leitor de chunks; sem binário
   do ORB aqui).
8. Gates: fmt pinado, clippy wasm, engine + orb-ui verdes excepto as 9
   falhas pré-existentes (a lista não cresce).

## 9. Decides (para o Elton, registar em `memory/state.md`)

1. **Compatibilidade (§1):** A (recomendada) ou B (espelho com perda).
2. **Tecto do `SMPL`:** 16 MiB totais (recomendado, precedente T10),
   aviso acima disso, nunca falhar o load.
3. **Lanes: 11 + AC** (a forma da 909) em vez das 8 actuais. Se ele quiser
   8, o banco de patterns continua em forma 909 com 3 colunas vazias.

## 10. Riscos

- **VM:** os gates do `orb-ui` morrem por SIGTERM/OOM nesta VM; os
  passos correm com `CARGO_BUILD_JOBS=1` e a certificação completa fica
  para a VM quieta (o relatório diz o que não correu, sem declarar verde
  o que não foi verificado).
- **Migração do dono do estado (§3):** é o passo mais propenso a regressão
  na UI; os testes de `document.rs`/`model.rs` têm de cobrir o
  round-trip documento → Settings → áudio.
- **Tamanho do `.rbse`:** samples embutidos crescem o ficheiro (um kit de
  11 samples pode passar 10 MiB); o tecto do Decide §9.2 existe para isto.
- **O original ignorar chunk desconhecido** é suposição (ver §0); se um
  dia se provar falsa, o `.rbse` deixa de abrir no ReBirth comum — o
  `.rbs` padrão exportado continua a ser a saída segura.
