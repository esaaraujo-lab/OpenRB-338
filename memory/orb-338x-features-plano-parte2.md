# Plano de porte ORB-338X → Reborn 338 — PARTE 2: itens 6–10 da expansão

- **Fonte:** `~/workspace/src/ORB-338X`, HEAD `a48b117`.
- **Destino:** `~/workspace/src/Reborn-338-orb-338x-features`, branch `orb-338x-features`.
- **Natureza:** somente leitura/análise. Nenhum código foi modificado, nenhum commit feito.
- **Complementa:** `memory/orb-338x-features-plano.md` (parte 1: GENERATE, LFO, LEDs, waveform,
  pitch-audition). Não repete a parte 1; cita-a por seção.
- **Escopo desta parte (ordem do Elton, 04/12/2026 21:17):** persistência de GENERATE/LFO/FLIP/
  efeitos junto com a música (6), fonte Inter (7), baterias no volume das 303 em música nova
  (8), SOLO/MUTE por canal do mixer (9), um só conjunto de configurações para pattern e song
  mode (10).
- **Adendo (Elton, 04/12/2026 21:15):** "copia o 303 completo do ORB" — as fileiras 303 copiam
  a fileira inteira do ORB-338X, **incluindo a coluna MIX à direita** (teal, PAN, fader,
  EQ/DELAY/DIST/PCF/COMP). Mantidos: paleta sóbria, camada metálica, nome Reborn 338,
  empilhamento vertical, faixa de efeitos no topo sem mudança. **Correção importante apurada
  nesta análise (§9.1):** no ORB a coluna MIX **não** fica dentro da fileira 303 — é a coluna
  do canal do mixer (`mixer1`/`mixer2`, x=456) alinhada com a fileira; e os botões SOLO/MUTE
  ficam no **cabeçalho dessa coluna**, não na fileira 303.

## 0. Estado do trabalho em andamento (ler antes de implementar)

- O agente do GENERATE está trabalhando **neste mesmo worktree** e já criou `crates/orb-ui/
  src/rgen.rs` (178 linhas), `rng.rs`, `generate.rs`, `scale.rs` e mexeu em `app.rs`,
  `controller.rs`, `document.rs`, `lib.rs`, `menu.rs`, `model.rs`, `radio.rs`,
  `crates/rbs/src/lib.rs` (ver `git status`). **Não tocar nesses arquivos sem coordenar com
  ele via parent.**
- O `RGEN` já existe no Reborn: chunk `RGEN` em `crates/rbs/src/lib.rs:1331–1360` (struct
  `Rgen`, versão `u16` no corpo, `Song.rgen: Option<Rgen>` ~1394), `rgen_of` em
  `crates/orb-ui/src/document.rs:253`, carga em `menu.rs:803–805`, `set_gen_state` default em
  `menu.rs:932`, salvamento em `menu.rs:1026`. Mas o `GenState` do Reborn (`rgen.rs:16–26`)
  tem **só** GENERATE (`scale_keys`, `sel`, `done`, `generated`) — **sem** as linhas de LFO
  propostas na parte 1 §1.5/§2.5 e sem nada desta parte 2. Toda extensão abaixo é **RGEN v2
  por acréscimo de linhas**: o `decode` do Reborn ignora linhas desconhecidas, então linhas
  novas não quebram arquivos antigos — só não esquecer que o `encode` atual do Reborn **não
  tem linha de cabeçalho** (o do ORB tem `ORB-338X GENERATE 2`); a versão do chunk é o `u16`
  do `Rgen` em `rbs`, não o texto.
- O que a parte 1 já decidiu e esta parte usa: sem `.rbsx`; estado no chunk `.rbse` `RGEN`;
  `gen_state()`/`set_gen_state()` no `App` (nomes iguais aos do ORB).

---

## 6. Persistência de GENERATE/LFO/FLIP/efeitos junto com a música

### 6.1 Fonte (ORB-338X, lido)

| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Estado completo | `crates/orb-ui/src/rbsx.rs` | `GenState` ~46–100; `HEADER="ORB-338X GENERATE 2"`, `TAG="OGEN"`, `EXTENSION="rbsx"` ~40–45 |
| Encode | `crates/orb-ui/src/rbsx.rs::encode` ~200–340 | GENERATE ~210–235, LFO ~236–250, sub ~251–256, limit ~258–263, **mixer_fx ~264–272**, **mix_solo/mute ~273–277**, **FLIP ~278–330** (`{dev}.flip/pan/lamps/solo/mute/kit/own{p}`), lanes ~331–336 |
| Decode | `crates/orb-ui/src/rbsx.rs::decode` ~340–560 | tolerante: nomes desconhecidos ignorados, valores fora do teto clampados, tracks fora da grade (tick % 24) descartadas; `comp_in_slots = version < 2` |
| Migração v1→v2 | `crates/orb-ui/src/rbsx.rs::move_comp_to_channels` ~600–680 | compressor dos slots → COMP próprio de cada canal (`CCOMP + 4c + i`); slot que tinha COMP vira reverb |
| Coleta | `crates/orb-ui/src/rbsx.rs::App::gen_state` ~722–840 | inclui `mixer_fx_state()` (~800–840): só controladores fork fora do valor de música nova **ou** com eventos de song-mode |
| Aplicação | `crates/orb-ui/src/rbsx.rs::App::set_gen_state` ~838–995 | aplica solo/mute, LFO, sub, limit, mixer_fx (via `link.send_fork_track`), lanes (`link.load_lanes`), FLIP, kits, step_own |
| Chunk no song | `rbsx.rs::split`/`attach` ~690–720 | `OGEN` direto sob `RB40`, depois dos chunks da song; estado vazio não escreve chunk; song sem chunk abre com defaults |
| FLIP — UI | `crates/orb-ui-art/src/layout.rs` | `tr808.flip` toggle ~503 ("FLIP in the AC column, in the second knobs' row"); `tr909.flip` idem; `layout.tsv:275` (`tr808.flip` 17×14 em (102,310.5)), `:343` (`tr909.flip` em (96.5,450)) |
| FLIP — modelo | `crates/orb-ui/src/model.rs` | `FLIP_FACES=["tr808f","tr909f"]` ~12; `flipped(k)` ~1357; `hidden` ~1365–1380 (face FLIP escondida quando off; knobs/`vswitch` da face normal escondidos quando on); `voice_mix(k)` ~1435–1460; `flip_label` ~1463 |
| Efeitos — ids | `crates/orb-ui/src/link.rs` | `fork_mixer_ids()` ~318, `song_mixer_ids()` ~378 |
| Lanes | `crates/orb-ui/src/automation.rs` | `Lane`/`Point`/`Shape`, `can_have`; linhas `auto.<device>.<ctrl>` + `points_text`/`points_of` em `rbsx.rs` ~150–190 |

### 6.2 O que é o FLIP (resposta direta)

- Cada drum machine tem **duas faces**: a normal (`tr808`/`tr909`: LEVEL por som, knobs) e a
  **FLIP** (`tr808f`/`tr909f`), virada pelo botão `tr808.flip` / `tr909.flip` (toggle 17×14 na
  coluna AC, segunda fileira de knobs). Com FLIP on, a face normal some (só os switches de
  instrumento continuam) e aparece a face FLIP: **por som (11 sons, BD primeiro), um knob de
  PAN + 4 lâmpadas de efeitos** (`{sec}.fx{inst}_{slot}`, slot 0..3 = os 4 slots de efeitos
  do mixer). As lâmpadas ligam/desligam o som naquele slot de efeito.
- `voice_mix(k)` lê a face: `pan[1..12]` (0..=127) e `lamps[1..12]` (bit `s` = lâmpada do
  slot `s`, máscara `voices::ALL` = 0b1111). **Não é** um kit nem um pattern: é mix por som.
- Junto com o FLIP viajam no `GenState`: `kits[2]` (nome INFO do mod de cada drum machine,
  ou `"Standard"`; `None` = o kit da song) e `step_own[2]` (o que cada step tem de próprio,
  `orb_engine::step_own`, 32 patterns × 16 steps × 12 sons, linhas `tr808.own{p}=step:som:
  valor,...`, só patterns não vazios).

### 6.3 Quais configurações de efeitos vão junto

- **`mixer_fx: Vec<(u8, u8, Vec<(i32,u8)>)>`** — um `FxSetting` por controlador fork de efeitos:
  controlador, valor em pattern mode e eventos da track de song-mode `(tick, valor)`.
  A lista de ids (`link::fork_mixer_ids`) é: por canal 1..4 `dist_wet`, `pcf_wet`, `comp_wet`,
  `pcf_more`, `comp_more`, `delay_b`, `dist_b`, `pcf_b`, `comp_b`, `eq_lo`, `eq_mid`, `eq_hi`,
  mais `MOD_KNOBS`, `rvrb`, `rvrb_b`; mais `mixer.slot1..4` (qual efeito cada slot segura:
  DELAY/DIST/PCF/COMP); mais as seções de segundo FX (`SECOND_FX`), `dist.kind`,
  `dist_b.kind`, `TAPE_OTT`; mais `ccomp{c}.{on,amt,thres,ott}` — o **COMP próprio de cada
  canal** (v2; na v1 o COMP era um dos slots). `song_mixer_ids()` soma os demais controladores
  do mixer que **tenham eventos** (valor incluído só se há track).
- **Só entra o que difere:** `mixer_fx_state()` filtra por `valor != MixerParams::default()
  .fork(g) || track não vazia`. É assim que o chunk fica pequeno numa song nova.
- **Além dos slots:** `sub[2]` + `sub_track` (sub-oscilador de cada 303, nível + track),
  `limit[2]` + `limit_track` (LIMIT on/off + AMT do master + tracks), `lanes` (automação do
  arranjador: pontos `tick:valor:shape` + `under` = valor sob os pontos, por
  `auto.<device>.<ctrl>`).
- **`comp_in_slots`:** flag de migração, não é configuração. Arquivo v1 (COMP nos slots) lido
  como v2 por `move_comp_to_channels`: cada canal que ouvia o COMP ganha seu `CCOMP` com
  ON/AMT/THRES do COMP da song; o slot vira reverb; canais que não ouviam nada perdem o COMP
  (retorno `true` = "o COMP da song não foi ouvido"). Só existe porque o formato mudou no
  meio do fork.

### 6.4 Destino (Reborn) — proposta de linhas novas no RGEN

O `GenState` do Reborn (`rgen.rs:16`) precisa crescer. Linhas propostas (mesmos nomes do ORB,
mesmo formato texto — reaproveita `encode`/`decode` quase verbatim):

| Grupo | Linhas novas (RGEN v2) | Campos novos em `GenState` |
|---|---|---|
| SOLO/MUTE mixer (§9) | `mixer{n}.solo={0\|1}`, `mixer{n}.mute={0\|1}` (n=1..4) | `mix_solo: [bool;4]`, `mix_mute: [bool;4]` |
| SOLO/MUTE drums (§9) | `tr808.solo={11 bits}`, `tr808.mute={11 bits}`, idem `tr909` | `drum_solo/drum_mute: [[bool;12];2]` |
| FLIP | `tr808.flip={0\|1}`, `tr808.pan={11 vals}`, `tr808.lamps={11 vals}`, idem `tr909` | `flip: [bool;2]`, `voice_mix: [VoiceMix;2]` |
| Kits | `tr808.kit={nome\|""}`, `tr909.kit=...` | `kits: [Option<String>;2]` |
| step_own | `tr808.own{p}=...` (só patterns não vazios) | `step_own: [Vec<u16>;2]` |
| Efeitos (slots) | `{id}={v}` + `{id}.track={tick:v,...}` para cada id de `fork_mixer_ids` | `mixer_fx: Vec<FxSetting>` |
| Sub / limiter | `baze{n}.sub=`, `baze{n}.sub.track=`, `master.limit=`, `master.limit_amt=` + `.track=` | `sub`, `sub_track`, `limit`, `limit_track` |
| Lanes | `auto.{d}.{ctrl}=...` + `.under=` | `lanes: Vec<(LaneKey, Lane)>` |
| LFO (parte 1 §2.5) | `baze{n}.{param}.lfo/amount/sync/shape` | `lfo: [[LfoState;5];2]` — **ainda falta** no `rgen.rs` atual |

### 6.5 O que adaptar (não copiar cego)

- **FLIP não existe no Reborn.** Não há seções `tr808f`/`tr909f`, botão `flip`, nem
  `voice_mix`/`flipped` em `model.rs` (grep vazio). A persistência pode pousar **antes** da UI
  (como o LFO pousa antes dos knobs visíveis — parte 1 §2.3): `set_gen_state` guarda o estado
  e `gen_state` o devolve, sem nada desenhado. Mas sem a UI o usuário não muda esses valores,
  então o chunk só os carrega se a song veio do ORB — decidir se vale o esforço antes da UI
  de FLIP existir (recomendação: persistência de FLIP junto com o passo SOLO/MUTE, §11; a UI
  de FLIP é outro porte, fora deste plano).
- **Mixer_fx × rack dedicado (conflito real).** O Reborn já tem o rack de FX dedicado
  (`RFXD`, `crates/rbs/src/lib.rs:1266–1292`: 28 bytes por rack, por dono) e a faixa de
  efeitos no topo. Os controladores de efeitos do ORB (`mixer.slot1..4`, `*_wet`, `*_b`,
  `ccomp*`, EQ) são os **slots compartilhados** do mixer; o `RFXD` são racks **dedicados por
  máquina**. Não duplicar: as linhas `mixer_fx` do RGEN cobrem só os slots compartilhados e
  o EQ do mixer; o que já vive no `RFXD` não entra no RGEN. Antes de implementar, mapear
  controlador a controlador qual id ORB corresponde a qual controle do Reborn — os nomes de
  painel (`mixer{c}.dist_wet` etc.) **não** existem no Reborn (`fork_mixer_ids` não existe;
  grep vazio). O `link.rs` do Reborn precisa da sua própria lista de ids de efeitos.
- **Lanes: fora do alcance.** O Reborn **não tem** `automation.rs` nem lanes (o arquivo não
  existe em `crates/orb-ui/src/`). Não há o que persistir; as linhas `auto.*` ficam fora do
  RGEN v2. Se um dia houver automação no Reborn, o formato já está especificado aqui.
- **Sub/limiter: verificar antes.** Não confirmei se o Reborn tem `tb303_N.sub` nem
  `master.limit` (o master do Reborn tem COMP radio, `layout.rs` do Reborn ~master). Se não
  existirem, essas linhas ficam fora do RGEN v2 — não inventar controles para persistir.
- **`comp_in_slots`: não portar.** É migração de `.rbsx` v1 → v2. O Reborn nunca lê `.rbsx`;
  o RGEN nasce na v2 com COMP por canal (se o COMP por canal existir no Reborn). A lição que
  fica: se o RGEN v2 mudar a representação de um efeito depois, incluir uma flag de versão
  no `decode` (o `u16` do `Rgen` em `rbs` já permite isso).
- **`set_gen_state` do ORB tem uma regra a copiar:** se nenhum solo/mute veio na song, MUTE
  = "canal não toca" (`lamps_loaded`, `rbsx.rs` ~838 e `model.rs` ~699–700). Sem isso, abrir
  um `.rbs` antigo deixaria todos os canais com MUTE off mesmo com o canal desligado no
  arquivo — comportamento errado na carga.

### 6.6 Testes (item 6)

- Portar `rbsx.rs::tests::the_settings_come_back_as_they_were_written` adaptado ao RGEN:
  round-trip de todas as linhas novas (FLIP pan/lamps, kits, step_own, mixer_fx com track,
  solo/mute) + `an_rbs_song_carries_the_chunk_at_its_end_and_gives_it_back` (chunk no fim,
  song sem estado escreve bytes idênticos ao original).
- Teste de `is_empty`: estado default não escreve chunk (song byte-idêntica).
- Teste de tolerância: linhas desconhecidas ignoradas, `tr808.pan` com valor >127 clampado,
  track com tick fora da grade descartada.

---

## 7. Fonte Inter

### 7.1 Fonte (ORB-338X, lido)

| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Registro | `crates/orb-ui/src/fonts.rs` (30 linhas, arquivo inteiro) | `INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Medium.ttf")` ~13; `definitions()` ~16–26 (insere `"Inter"` em primeiro na família `Proportional`); `install(ctx)` ~29–30 (`ctx.set_fonts(definitions())`) |
| Chamada | `crates/orb-ui/src/main.rs:312` | `orb_ui::fonts::install(&cc.egui_ctx)` — uma vez, no início |
| Arquivos | `assets/fonts/` | `Inter-Medium.ttf`, `Inter-SemiBold.ttf`, `Inter-LICENSE.txt` (SIL OFL 1.1) |
| Rótulos do painel | `crates/orb-ui-art/src/font.rs` | Inter SemiBold, glifos viram outlines no SVG — a arte **não precisa de fonte em runtime** |

### 7.2 O que o Reborn já tem (verificado)

- **Os arquivos já existem:** `assets/fonts/` no Reborn tem `Inter-Medium.ttf`,
  `Inter-SemiBold.ttf` e `Inter-LICENSE.txt` — os mesmos do ORB.
- **A frente da skin já usa Inter:** `crates/orb-ui-art/src/text.rs` (rótulos do painel em
  Inter desde a task-179, outlines no SVG) e os desenhos Pillow da skin
  (`~/workspace/tools/reborn-rack-pillow/rack3d_lib.py:12–13`, `fonts/Inter-Bold.ttf` /
  `Inter-Regular.ttf`). Ou seja: **a Inter já é a fonte da skin**; nada disso muda.
- **O que falta:** o Reborn **não tem** `crates/orb-ui/src/fonts.rs` e **não chama**
  `set_fonts` em lugar nenhum — `main.rs:304` só faz `set_theme(Dark)` e
  `set_pixels_per_point`; a entrada web também não registra fonte (grep vazio). Consequência:
  hoje menus, diálogos, linha de status e o menu GENERATE (parte 1) renderizam na fonte
  proporcional padrão do egui, não em Inter. O GENERATE do ORB foi desenhado sobre Inter
  (`generate.rs` usa texto proporcional); sem o registro, o menu no Reborn terá métricas
  diferentes.

### 7.3 Decisão: NÃO duplicar o carregamento — o que este porte precisa

- **Este porte precisa de exatamente 2 coisas:** (1) um arquivo novo
  `crates/orb-ui/src/fonts.rs`, cópia quase verbatim do ORB (30 linhas, mesmo
  `include_bytes!` — o caminho relativo `../../../assets/fonts/` é o mesmo, pois a posição
  do crate no workspace é a mesma); (2) **uma linha** em `main.rs` (`fonts::install(
  &cc.egui_ctx)` junto ao `set_theme`) e a equivalente na entrada web. Nada mais.
- **Fica com a frente da skin (não mexer aqui):** os arquivos TTF em `assets/fonts/`, os
  outlines Inter no `orb-ui-art` (`text.rs`/`font.rs`), os desenhos Pillow e qualquer ajuste
  de peso/tamanho de rótulo no painel. Não copiar o TTF para outro lugar, não registrar a
  fonte duas vezes (egui aceitaria, mas o `FontDefinitions` ficaria com duas entradas e o
  binário com os bytes duplicados), não trocar o peso (Medium no egui, SemiBold nos outlines
  — como no ORB).
- **Verificar na implementação:** se a entrada web do ORB chama `fonts::install` (não
  confirmado nesta leitura — `web.rs` do ORB só foi lido nas linhas de drum gain/shared
  modes). Se o ORB não instala a fonte no web, o web do Reborn herda o mesmo comportamento
  (fonte padrão no web) e isso é aceitável na v1; se instala, copiar a chamada.

### 7.4 Testes (item 7)

- Teste de fumaça: abrir o app e o menu GENERATE — texto proporcional em Inter (conferir
  visualmente; não há teste automatizado de fonte no ORB).
- `cargo test` não deve mudar: o `include_bytes!` falha em build se o caminho estiver errado,
  então o build é o teste.

---

## 8. Baterias no volume das 303 numa música nova (808 +5 dB, 909 +3,2 dB)

### 8.1 Fonte (ORB-338X, lido)

| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Constante | `crates/orb-engine/src/frame/mod.rs:2422` | `DRUM_GAINS: [f64; 2] = [1.79, 1.44]` — doc ~2418–2421: medido como ouvido (K-weighted, ITU-R BS.1770) num compasso a 140 BPM, nota em cada step da 303 contra groove BD/SD/hi-hat: 303 a −33,0 dB, 808 a −38,1 dB (**+5,0 dB: 1,79**), 909 a −36,2 dB (**+3,2 dB: 1,44**). "The only place the engine leaves the original's numbers on purpose." |
| Interruptor global | `frame/mod.rs:2424–2433` | `FORK_DRUM_GAIN: AtomicBool` (default **false** → engine bit a bit igual ao original, testes de referência); `set_fork_drum_gain(on)` |
| Campo no Frame | `frame/mod.rs:1393–1395`, `1515–1516` | `drum_gain: [f64; 2]` — `DRUM_GAINS` se o interruptor estava on na criação do Frame, senão `[1.0; 2]` |
| Aplicação | `frame/mod.rs:2240–2255` | depois dos inserts, canais `c == 2 || c == 3` (808, 909): multiplica `wet_l`, `wet_r` e os sends por `drum_gain[c-2]` (só quando `!= 1.0`), como um ganho de canal |
| App | `crates/orb-ui/src/main.rs:227–229` | `set_fork_drum_gain(true)` — "in the player, the export and the heard drums" |
| Web | `crates/orb-ui/src/web.rs:924` | `set_fork_drum_gain(true)` |
| CLI | `crates/orb-cli/src/main.rs:72–74`, `272–280` | flag `--original`: "The original's sound, bit for bit: without ORB-338X's louder drum machines." `gain = Render{original} → !original; Play → true; _ → false`; `set_fork_drum_gain(gain)` (+ `set_fork_master_limit(gain)` na mesma condição) |
| Audição | `crates/orb-ui/src/audition.rs:257–316` | `drum_gain_lock()` (mutex global): a audição liga/desliga o interruptor sob lock, porque o interruptor é **process-wide** e a audição usa um segundo Engine |

### 8.2 Correção de premissa (importante)

**O ORB não detecta "música nova".** O ganho é um interruptor global do processo, ligado
sempre que o app/web abre e em todo `orb render`/`play` sem `--original`. **Toda** song —
nova ou antiga, `.rbs` ou `.rbsx` — toca com as baterias mais altas no app. Só o CLI
preserva o som original (`--original`, e `compare`, que nunca liga o ganho porque seus
referenciais são o original). A decisão "só músicas novas têm os novos volumes" é **do
Elton para o Reborn**, não é comportamento do ORB — esta parte do porte precisa **inventar**
a detecção de música nova, que não existe na fonte.

### 8.3 Destino (Reborn)

| Peça | Arquivo de destino | Ação |
|---|---|---|
| Constante + interruptor + campo | `crates/orb-engine/src/frame/mod.rs` | **Não existe no Reborn** (grep vazio para `DRUM_GAINS`/`set_fork_drum_gain`). Portar: `DRUM_GAINS=[1.79,1.44]`, `drum_gain: [f64;2]` no `Frame`, aplicação pós-insert nos canais 2/3 no mesmo ponto do render. **Melhoria sobre o ORB:** preferir campo por-Frame decidido na carga da song (abaixo) em vez do `AtomicBool` global — elimina a corrida que obrigou o ORB a criar o `drum_gain_lock` da audição. Se mantiver o static por fidelidade, copiar o mutex da audição junto. |
| "Música nova" — onde fica o default | `crates/rbs/src/lib.rs::Song::empty` ~1406 + `crates/orb-ui/src/document.rs` (caminho File > New) + `RGEN` (§8.4) | O default **não** vive no `MixerParams` (o ganho não é um parâmetro do mixer, é um campo do Frame) nem no `.rbs` (não há campo para ele). Vive no caminho de criação/carga da song no app (abaixo). |
| App/web | `crates/orb-ui/src/main.rs`, `web.rs` | **Não** ligar globalmente como o ORB (`set_fork_drum_gain(true)` no início). Ligar por song (abaixo). |
| CLI/export | `crates/orb-cli/src/main.rs` | **Não existe `--original` no Reborn** (grep vazio). Criar a flag em `render` (e o mesmo tratamento em `play`/`compare` que o ORB: `compare` nunca liga; `render --original` força desligado). |
| Audição | `crates/orb-ui/src/audition.rs` (parte 1 §5) | O segundo Engine da audição tem que respeitar a flag **da song** (não um global). Se o campo for por-Frame, é só construí-lo com a flag certa; se for static, copiar o `drum_gain_lock` do ORB. |

### 8.4 Como adaptar: só músicas novas, antigas byte-idênticas

Proposta (a decidir na implementação; nenhuma existe hoje):

1. **Flag por song, persistida no RGEN v2:** linha `drum_gain=1` (ausência = 0). Escrita quando
   a song é **criada** (File > New) e preservada a cada save. Songs carregadas sem a linha
   (todas as antigas, todos os `.rbs` do corpus) → ganho off → som **e bytes idênticos** ao
   original.
2. **Armadilha:** o `RGEN` só é escrito quando o estado não é vazio (`rgen_of`,
   `document.rs:253` — confirmar o predicado). Uma song nova sem GENERATE/LFO não teria
   chunk e perderia a flag. Opções: (a) `rgen_of` escreve o chunk sempre que `drum_gain=1`
   (o chunk deixa de ser "só GENERATE" — documentar); (b) chunk separado de 1 byte; (c) a
   flag vive no `Song` em memória e só o comportamento em runtime a usa, sem persistir —
   mas aí reabrir a song perde o ganho. **Recomendação: (a)**, com a linha documentada no
   cabeçalho do `rgen.rs`.
3. **Carga:** ao abrir a song, o `Link`/app lê a flag e constrói o `Engine`/`Frame` com
   `drum_gain` correspondente (ou liga o static antes de criar o engine, como o ORB faz —
   mas por song, não no `main`). Ao criar song nova, flag on desde o `Song::empty`.
4. **Export:** `orb render` usa a flag da song; `--original` força off (paridade com o ORB).
   `compare` nunca liga (referenciais são o original).
5. **O que NÃO muda:** nenhum valor de mixer, nenhum `.rbs` antigo, nenhum teste de
   referência (o default off mantém o engine bit a bit igual ao original — os testes de
   corpus passam sem tocar).

### 8.5 Testes (item 8)

- Teste de engine: render da mesma song com flag on/off — razão de amplitude nos canais
  2/3 ≈ 1,79 / 1,44; canais 0/1 byte-idênticos.
- Teste de compat: song antiga (sem a linha) renderiza byte-idêntica ao `orb render` atual
  do Reborn; song nova com a flag renderiza mais alto só nas baterias.
- Teste de CLI: `render --original` de song nova = som original; sem a flag = som com ganho.

---

## 9. SOLO e MUTE em cada canal do mixer

### 9.1 Fonte (ORB-338X, lido) — e a correção do adendo 21:15

| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Layout mixer | `crates/orb-ui-art/src/layout.rs::mixer` ~618–707 | seção `mixer{c+1}` em (456, 50+115c); cabeçalho: `activity` (LED verde 14×14, (4,4)) + `solo` (LED âmbar 14×14, (19,4)) + `meter` (58, y); corpo: `pan` (8,26), `level` fader (11.5,58), knobs DELAY/DIST/PCF/COMP (36, 26+22k), EQ HI/MID/LO (54, 37+22k), tecla `c` (COMP face, (54.5,100)) |
| Layout.tsv | `assets/ui/layout.tsv:496–497` | `mixer1.activity … 460 53 14 14`, `mixer1.solo … 471 53 14 14` |
| Estado | `crates/orb-ui/src/model.rs:358–369`, `408–411`, `593–597` | `solo: [bool;4]`, `mute: [bool;4]` (doc: "muted and, while any channel is soloed, is soloed itself; that is the engine's channel enable, `mixerN.mute` (1: plays)"); `drum_solo/drum_mute: [[bool;12];2]` |
| Clique | `model.rs:708–728` | `channel_lamp(id)` ~458–463 (`"solo"`→false, `"activity"`→mute); clique em `solo`/`mutebtn`/`activity` → `clear_channels(name != "solo")`; **Shift+clique limpa todos** daquela espécie (`clear_channels`, ~723–728) |
| Envio ao engine | `model.rs::apply_channels` ~672–700 | `on = solo[c] \|\| (!any_solo && !mute[c])`; escreve o toggle `mixer{c+1}.mute` (1=toca) via `set_event`; as lâmpadas que mudaram vão primeiro ("a song records and moves these") |
| Carga | `model.rs::lamps_loaded` ~696–700 | SOLOs off; MUTEs on onde o canal não toca |
| Engine (fork) | `crates/orb-engine/src/frame/mod.rs:736, 806, 886–904, 1110` | `MixerParams` guarda `mute`/`solo` como controladores fork (`MUTE..SOLO..MASTER`); `mutes_of`; o enable do canal é o controlador `mixerN.mute` |
| Drums | `model.rs:492–506`, `1435–1460`; `layout.rs:508–517, 595–601`; `layout.tsv:276–297, 345+` | `tr808.mute{k}`/`solo{k}` 7×7 à direita do LEVEL (808), 9×9 (909); `voice_mix(k)` calcula `silent[i] = any_solo ? !solo[i] : mute[i]`; `drum_lamp(id)` ~492 |

**Correção do adendo:** os botões SOLO/MUTE **não** ficam na fileira 303 e **não** ficam na
coluna MIX como corpo — ficam no **cabeçalho da coluna do mixer** (`mixer1`/`mixer2`, a
coluna teal à direita da fileira 303). E **não há botão MUTE separado**: o LED verde
`activity` **é** o MUTE (clique nele muta o canal; verde = canal soando). O LED âmbar
` solo` é o SOLO. A decisão 21:15 ("copia o 303 completo incluindo a coluna MIX") traz os
SOLO/MUTE **junto** — mas só se a coluna MIX vier como coluna por fileira, como no ORB.

### 9.2 Destino (Reborn) — o conflito de layout

O Reborn **não** tem os canais do mixer por fileira. Em `crates/orb-ui-art/src/layout.rs:
687–760` (`mixer()`), os canais 1..4 vivem na **faixa do topo**, 44 px de largura cada
(x=86+44c, y=50), com: `mute` (toggle `power_mix_on`, (2,4)), `meter`, `pan`, `delay`,
fader `level`, `dist`/`pcf`/`comp` (switches). **Não há** `solo`, nem LED `activity`, nem
knobs de EQ. O `mixer5` (sampler) fica na fileira do sampler (456,625). E `model.rs` do
Reborn não tem `solo`/`mute` como arrays (só o toggle `mixerN.mute` = enable do canal,
`model.rs:493`, `2354`).

Duas rotas, em ordem:

1. **Agora (nesta parte do porte):** acrescentar o LED SOLO ao canal na faixa do topo
   (uma parte `solo_14x14_off` por canal, ao lado do `mute` existente) + `Panel.solo/
   mute: [bool;4]` + `apply_channels` + `lamps_loaded` + clique/Shift-clique, copiados do
   ORB. O `mute` do Reborn vira o `activity` (LED verde clicável) ou mantém o toggle
   `power_mix_on` e o SOLO entra ao lado — decidir na implementação; o comportamento
   (solo vence mute; Shift limpa todos) é o do ORB.
2. **Quando a frente da skin entregar as colunas MIX por fileira (decisão 21:15):** os
   SOLO/MUTE mudam para o cabeçalho da coluna, nas coordenadas do ORB, e a faixa do topo
   perde os canais 1..4 (ou os mantém como espelho — **decidir com a skin; não duplicar
   controles que escrevem o mesmo estado**).

### 9.3 Caminho no engine (como o mute/solo silencia o canal)

- **Mixer (4 canais):** nenhum DSP novo. `apply_channels` resolve solo/mute para um único
  bit por canal e envia como o controlador `mixerN.mute` (1 = toca, 0 = mudo) — o enable de
  canal que o `.rbs` já persiste. O engine só vê o enable; a lógica solo-vence-mute vive
  **toda no `Panel`**. `MixerParams` guarda `mute`/`solo` como controladores fork para
  song-mode/automação (`MUTE..SOLO..MASTER`).
- **Drums (por som):** também sem DSP novo no sequenciador: `voice_mix(k).silent[i]` é
  calculado no `Panel` e entregue ao engine como `VoiceMix` (o `Frame.voice_mix` do ORB).
  **Verificar na implementação** se o Reborn tem o caminho `VoiceMix.silent` até o engine
  (não confirmado nesta leitura — o Reborn tem `voice_mix`? grep não feito; item aberto).
- **Interação com o rack modular:** o mixer tem **4 canais fixos + mixer5 (sampler)**; os
  módulos do rack (Module 5) não são canais do mixer. SOLO/MUTE só existem nos 4 canais
  fixos (o ORB não tem mixer5 nem módulos). Pergunta em aberto (§12.3): o áudio de um módulo
  passa pelos canais do mixer (e então SOLO/MUTE o atinge) ou vai direto ao master (e então
  não)? **Não decidir aqui** — registrar e perguntar ao parent/Elton. Recomendação: módulos
  que se plugam num canal herdam o solo/mute dele; módulos diretos ao master, não.

### 9.4 Persistência (RGEN v2)

- `mixer{n}.solo={0|1}`, `mixer{n}.mute={0|1}` (n=1..4) — `rbsx.rs` encode ~273–277, decode
  ~520–525, `GenState.mix_solo/mix_mute`.
- `tr808.solo={11 bits}`, `tr808.mute={11 bits}` (idem 909) — encode ~300–310, decode ~545.
- **Regra de carga a copiar** (`set_gen_state`, `rbsx.rs` ~838): se **nenhum** solo/mute veio
  na song, aplicar `mute[c] = !canal_toca` (do `.rbs`); se algum veio, aplicar os valores.
  Sem isso, song antiga abre com tudo "desmutado" errado.
- Nota: o `mute` do mixer **duplica** o enable `mixerN.mute` do `.rbs` — mas com semântica
  diferente (é o MUTE lembrado, que volta quando o SOLO sai). O SOLO é o único bit
  genuinamente novo; é ele que justifica a linha no RGEN.

### 9.5 Testes (item 9)

- Portar o comportamento de `apply_channels`: solo num canal → só ele toca (enable 1, demais
  0); solo off → volta o mute lembrado; mute num canal sem solo → enable 0; Shift+clique
  limpa todos os solos (ou todos os mutes).
- Round-trip RGEN de `mix_solo/mix_mute` + `drum_solo/drum_mute`.
- Teste de carga: song sem linhas → mute = !toca; song com linhas → valores da song.

---

## 10. Um só conjunto de configurações para pattern e song mode

### 10.1 Fonte (ORB-338X, lido)

| Peça | Arquivo | Linhas / símbolos |
|---|---|---|
| Interruptor | `crates/orb-engine/src/frame/mod.rs:2444–2456` | `FORK_SHARED_MODES: AtomicBool` (default **false** = comportamento do original, testes de referência); `set_fork_shared_modes(on)`; doc: "The original keeps two sets: entering song mode saves the panel's settings aside and plays the song's (its tracks' values at tick 0, the start values, unless recorded later), and leaving it puts the saved ones back. With this on, entering song mode makes the panel's settings the song's start values (recorded changes after the start still play), and leaving it keeps what song mode had." |
| Campo | `frame/mod.rs:1396–1398`, `1520` | `Frame.shared_modes: bool` (lido do static na criação do Frame) |
| Ligação | `crates/orb-ui/src/main.rs:230–231`, `web.rs:925` | `set_fork_shared_modes(true)` — **só app e web**; o CLI **não** liga (o `render` mantém a semântica original) |
| Implementação | `frame/mod.rs::Engine::set_song_mode` ~2995–3060 | ver §10.2 |
| Testes | `crates/orb-engine/src/frame/tests.rs:1788–1960` | `shared_modes_keep_the_settings_across_the_switch` (+ variações ~1849–1956) |
| Comportamento original (por dispositivo) | `frame/mod.rs::MixerDevice::set_song_mode` ~747–760 (mesmo no Reborn) | entrar em song mode: `pattern = live`; sair: `pattern.master/enables = live`, `live = pattern` |

### 10.2 Como o ORB unificou (comportamento exato)

`Engine::set_song_mode(mode)` com `shared_modes` on e o modo realmente mudando:

1. **Entrando em song mode (`mode != 0`):** para cada dispositivo (`Device::ALL`) e cada
   controlador com evento em **tick 0** na track, o valor **vivo do painel** é inserido como
   evento em tick 0 (`track.insert(0, ctrl, v)`), **exceto**: (a) numa song arranjada,
   `ctrl < 2` (pattern e on/off — a seleção de pattern continua sendo do pattern mode);
   (b) controladores com automação (`automated(i, ctrl)` — o ponto de automação manda).
   Depois `seq.revision += 1` (o player entrega as cópias novas ao app — save e export as
   usam). Mudanças gravadas **depois** do início continuam tocando normalmente.
2. **Saindo de song mode (`mode == 0`):** as cópias de pattern mode tomam os valores vivos
   primeiro ("the pattern-mode copies take the live values first, so the restore puts back
   what plays now"); o que a song moveu volta ao seu valor inicial; depois roda o
   `set_song_mode` original de cada dispositivo.
3. **Quais knobs/faders:** **todos** — cada controlador de cada dispositivo com evento em
   tick 0: knobs das 303 (cutoff/reso/envmod/decay/accent/tune/wave/sub), mixer (level, pan,
   delay, dist, pcf, comp, EQ, slots, CCOMP, LIMIT, master fader), drums (levels/pans) e os
   controladores fork (inclui LFO RATE/AMOUNT — por isso o `gen_state()` do ORB lê os valores
   de início da song quando há track, parte 1 §1.5). Nada é copiado/trocado ao trocar de
   modo: **o que some é a cópia guardada** — entrar não salva mais o painel de lado, sair
   não restaura mais nada.

### 10.3 Como o Reborn faz hoje

- **Dois conjuntos, como o original.** O Reborn **não tem** `shared_modes` /
  `FORK_SHARED_MODES` / `set_fork_shared_modes` (grep vazio). `Engine::set_song_mode`
  (Reborn `frame/mod.rs:2235–2237`) só delega a `seq.set_song_mode`; cada dispositivo faz o
  save/restore original — `MixerDevice::set_song_mode` (Reborn `frame/mod.rs:747–760`, igual
  ao ORB) salva `live → pattern` ao entrar e restaura ao sair (só master + enables vão para
  a cópia ao sair). `MixerParams::saved(song_mode)` (~730–740) documenta a mesma regra.
  Ou seja: hoje, no Reborn, ajustar um knob em pattern mode, entrar em song mode e sair
  **perde** o ajuste (volta o que estava guardado) — exatamente o comportamento que o Elton
  quer eliminar.

### 10.4 Destino (Reborn) — o que muda

| Peça | Arquivo de destino | Ação |
|---|---|---|
| Interruptor + campo | `crates/orb-engine/src/frame/mod.rs` | Portar `FORK_SHARED_MODES` + `set_fork_shared_modes` + `Frame.shared_modes` (ler o static no `Frame::new`, como `drum_gain` no §8). |
| Unificação | `frame/mod.rs::Engine::set_song_mode` | Portar os dois ramos do ORB (~2995–3060) verbatim, adaptando nomes (`live_value`, `arranged`, `automated`, `track_mut().insert()`, `seq.revision`). **Nada no `Panel`/`model.rs` muda** — é só engine. |
| Ligação | `crates/orb-ui/src/main.rs`, `web.rs` | `set_fork_shared_modes(true)` nas duas entradas, junto aos outros `set_fork_*`. **Não** ligar no CLI (paridade com o ORB: `render`/`compare` mantêm a semântica original). Verificar a entrada do plugin (`orb-plugin`) — não lida nesta análise; se o plugin cria `Frame`, decidir se liga lá também (provável sim, é "app"). |
| LFO / RGEN | — | Sem mudança de formato: o `gen_state()` passa a ler como "início da song" os valores do painel (que viraram tick 0). Ordem na carga importa: `set_gen_state` depois da troca de modo, ou os valores do painel sobrescrevem a song — item aberto (§12.5). |

### 10.5 Riscos de compatibilidade com músicas antigas

1. **Entrar em song mode agora ESCREVE na song em memória.** O painel vira tick 0 das
   tracks (`revision += 1` → `doc.modified`). Uma song antiga aberta, posta em song mode e
   salva **ganha eventos em tick 0 que não tinha** — os bytes do `.rbs` mudam sem o usuário
   ter tocado em nada. Mitigação a avaliar na implementação: só inserir o evento quando o
   valor difere do tick 0 existente (o ORB insere sempre — verificar se o `insert` do ORB
   já faz essa checagem; se não, propor o guarda aqui e registrar a divergência).
2. **Songs arranjadas:** `ctrl < 2` continua fora da unificação (pattern/on ficam com o
   pattern mode). Confirmar o que são ctrl 0/1 por dispositivo antes de portar — se o
   Reborn numerar diferente, a exceção protege o controlador errado.
3. **Automação:** a exceção `automated()` é vacua no Reborn (não há lanes, §6.5) — sem
   efeito prático, mas manter o guarda para o dia em que houver automação.
4. **Export/CLI sem o interruptor:** `orb render` sem `set_fork_shared_modes` mantém o
   comportamento original (song toca os valores da song; pattern mode fica de fora). É a
   paridade com o ORB, mas é uma **divergência audível app × export** para songs tocadas
   com o painel mexido: documentar no help do CLI.
5. **Interação com o undo/record:** gravar em song mode depois da unificação grava sobre
   tick 0 que agora é o painel — o `set_record`/merge de tracks (`frame/mod.rs` ~`set_record`)
   não muda, mas os testes de record devem rodar com `shared_modes` on e off.
6. **Risco baixo de som:** com o interruptor off (default), o engine é bit a bit o original
   — os testes de referência não precisam mudar; com on, só o comportamento de troca de
   modo muda, não o DSP.

### 10.6 Testes (item 10)

- Portar `frame/tests.rs:1788–1960` (`shared_modes_keep_the_settings_across_the_switch` e
  variações): com off, entrar em song mode toca os valores da song e sair restaura o painel;
  com on, o que o painel tinha em pattern mode toca em song mode e o que a song tinha fica
  em pattern mode. Cobrir mixer `level`/`dist`, 303 `tune` e um controlador com eventos
  depois de tick 0 (continua tocando).
- Teste de regressão: song antiga aberta e salva **sem** entrar em song mode → bytes
  idênticos.

---

## 11. Ordem de implementação (partes 1 + 2 juntas)

Ordem dada pelo Elton (task): GENERATE+LFO → LEDs/waveform/pitch → SOLO/MUTE → volumes →
settings unificados. Itens 6–10 encaixam assim:

| # | Passo | Itens | Por que nesta ordem | Pré-requisito |
|---|---|---|---|---|
| 1 | **GENERATE + LFO** | Parte 1 §1–2 + RGEN v2 (linhas GENERATE e LFO, §6.4) | Autocontidos; o RGEN nasce aqui e já sai com as linhas de LFO | Nada (em andamento pelo agente do GENERATE) |
| 2 | **LEDs + waveform + pitch-audition** | Parte 1 §3–5 | Fecham o painel 303 do ORB; sem persistência nova | Merge do `web-303-mockup-fix` (geometria) |
| 3 | **SOLO/MUTE + persistência FLIP/efeitos** | §9 + §6 (linhas `mixer*.solo/mute`, `tr*.solo/mute/flip/pan/lamps/kit`, `mixer_fx`, `own`) | O `set_gen_state`/`gen_state` cresce uma vez só; FLIP persiste junto porque divide `voice_mix` com o solo/mute de drums | Passos 1–2; mapear os ids de efeitos do Reborn antes (`fork_mixer_ids` não existe) |
| 4 | **Volumes das baterias** | §8 | Engine-only (constante + campo + flag por song); não depende do painel | Passo 1 (o `RGEN` precisa existir para carregar a flag `drum_gain`) |
| 5 | **Settings unificados** | §10 | Engine-only, mas muda o comportamento de **tudo** que veio antes (o que o painel tinha passa a virar tick 0) — por isso por último, com todos os testes dos passos 1–4 verdes | Passos 1–4; decisão do §10.5 item 1 (inserir tick 0 só se difere) |
| — | **Fonte Inter** | §7 | Independente de tudo: 1 arquivo + 1 linha por entrada. Pode pousar a qualquer momento, idealmente junto ao passo 1 (o menu GENERATE foi desenhado sobre Inter) | Nada |

**Regra de sequenciamento (mantida da parte 1 §6):** nada de geometria do painel 303
(`layout.tsv`, `layout.rs`, `parts.rs`, `bg_tb303.svg`) nesta branch até o merge do
`web-303-mockup-fix`. Lógica (`rgen.rs`, `App`, `model.rs`, `rbs`, engine) pode pousar antes.

## 12. Coordenação

### 12.1 Com o `web-303-mockup-fix` (não tocar nele)

- Branch `web-303-mockup-fix`, commits `591f995` e `a6df823`, 19 arquivos de diff, **não
  mergeada**. Detém a geometria da 303 (`layout.tsv`, `bg_tb303.svg`, `panel.svg`,
  `layout.rs`, `parts.rs`, `model.rs`, `key_help.rs`, `state.md`).
- O que esta parte 2 precisa dela: posição dos LEDs SOLO/MUTE no cabeçalho do mixer e, no
  futuro, das colunas MIX por fileira (decisão 21:15). **Até o merge, o SOLO/MUTE pousa na
  faixa do topo (§9.2 rota 1)** — é a única geometria nova desta parte, e não é da 303.
- Avisar o agente da 303-fix: a decisão 21:15 (coluna MIX por fileira, teal, PAN/fader/
  EQ/DELAY/DIST/PCF/COMP) **muda o layout do mixer** que ele está desenhando — os canais
  1..4 saem da faixa do topo e passam a acompanhar as fileiras (mixer1↔303 1, mixer2↔303 2,
  mixer3↔808, mixer4↔909, como no ORB `layout.rs::mixer` oy=50+115c). Não é este porte que
  o faz; é adendo à frente da skin.

### 12.2 Com a frente da skin (Inter + MIX + Pillow)

- **Inter (§7):** a skin já tem os TTF e os outlines; este porte só registra a fonte no egui.
  Nenhum arquivo de fonte é copiado ou movido.
- **Coluna MIX (adendo 21:15):** é trabalho da skin. Quando ela entregar as colunas por
  fileira, o SOLO/MUTE (§9.2 rota 2) muda da faixa do topo para o cabeçalho da coluna; o
  `Panel` não muda (os ids `mixerN.solo`/`activity` são os mesmos, só muda a geometria).
  **Não duplicar** controles: um só `mixerN.solo` por canal, numa só posição.
- **FLIP:** a UI de FLIP (faces `tr808f`/`tr909f`, pans e lâmpadas por som) é outro porte;
  esta parte 2 só especifica a persistência (§6.4). Não desenhar FLIP aqui.

### 12.3 Com o agente do GENERATE (mesmo worktree, agora)

- Ele é dono, neste momento, de `crates/orb-ui/src/rgen.rs`, `generate.rs`, `scale.rs`,
  `rng.rs`, `app.rs`, `model.rs`, `menu.rs`, `document.rs`, `lib.rs`, `controller.rs`,
  `radio.rs` e `crates/rbs/src/lib.rs`. **As linhas novas do RGEN v2 (§6.4, §8.4, §9.4)
  são extensão do trabalho dele** — ou pousam depois que ele terminar (rebase), ou ele as
  inclui se o parent assim decidir. Não editar esses arquivos por baixo dele.
- O `GenState` do Reborn hoje só tem GENERATE; as linhas de LFO da parte 1 §2.5 também
  ainda faltam — juntar LFO + §6/§8/§9 numa única extensão do `rgen.rs` evita dois
  rebases no mesmo arquivo.

## 13. Itens abertos (decisão do parent/Elton, não deste plano)

1. **RGEN v2 — quem escreve as linhas novas?** O agente do GENERATE (junto) ou o próximo
   agente (depois)? Ver §12.3.
2. **Flag `drum_gain` no RGEN:** (a) `rgen_of` escreve o chunk quando a flag está on, (b)
   chunk separado, ou (c) sem persistência (a song nova perde o ganho ao reabrir)?
   Recomendação: (a) — §8.4.
3. **SOLO/MUTE na faixa do topo agora, ou esperar as colunas MIX da skin?** Recomendação:
   topo agora (§9.2 rota 1), migrar quando a skin entregar — mas se a skin entregar as
   colunas antes do passo 3, ir direto para a rota 2.
4. **Módulos do rack e SOLO/MUTE:** o áudio de um módulo passa por um canal do mixer (herda
   solo/mute) ou vai direto ao master (não herda)? Afeta o passo 3 e o rack modular.
5. **Ordem na carga (`set_gen_state` × troca de modo):** com settings unificados, os valores
   do painel viram tick 0 ao entrar em song mode. Ao abrir uma song com RGEN, aplicar o
   `set_gen_state` antes ou depois de qualquer troca de modo inicial? Se depois, o RGEN
   pode ser sobrescrito pelos valores vivos.
6. **`VoiceMix.silent` no Reborn:** existe o caminho painel → engine para o mute por som
   de drum? Se não, o drum solo/mute precisa dele (ou vira só visual). Não verificado.
7. **`tb303_N.sub` e `master.limit` existem no Reborn?** Se não, as linhas de sub/limiter
   ficam fora do RGEN v2 (§6.5).
8. **Fonts no web do ORB:** o ORB instala Inter na entrada web? Não confirmado (§7.3).
9. **Entrada do plugin:** `orb-plugin` deve ligar `set_fork_shared_modes(true)` (e o ganho
   de drums por song)? Não lida nesta análise.
10. **Tick 0 só se difere (§10.5 item 1):** inserir o evento de tick 0 ao entrar em song mode
    só quando o valor difere do existente — aceitar a divergência do ORB (que insere
    sempre) para não sujar songs antigas no save?

## 14. Riscos

1. **Colisão com o agente do GENERATE** (alto): os dois trabalhos escrevem `rgen.rs` /
   `app.rs` / `model.rs` / `menu.rs` / `document.rs` / `rbs`. Mitigação: §12.3 — esta parte
   2 não implementa nada agora; a extensão do RGEN é sequenciada.
2. **Colisão com `web-303-mockup-fix`** (alto): mesma mitigação da parte 1 §7 — lógica
   primeiro, geometria só pós-merge; o SOLO/MUTE na faixa do topo é a única geometria e
   não é da 303.
3. **Songs antigas ganham eventos em tick 0** (alto, §10.5 item 1): settings unificados
   escrevem na song em memória ao entrar em song mode. Mitigação: item aberto nº 10 + teste
   de regressão de bytes (§10.6).
4. **Divergência app × export** (médio, §10.5 item 4): com shared modes só no app/web, o
   `render` ouve a song original, não o painel. Mitigação: documentar no help do CLI.
5. **Mixer_fx × RFXD** (médio, §6.5): os efeitos do ORB (slots compartilhados) e o rack
   dedicado do Reborn podem se sobrepor. Mitigação: mapear controlador a controlador antes
   de implementar; nunca persistir o mesmo valor em dois chunks.
6. **Global static vs por-Frame (drum gain)** (médio, §8.3): copiar o `AtomicBool` do ORB
   traz a corrida da audição (mutex). Mitigação: campo por-Frame decidido na carga.
7. **FLIP sem UI** (baixo): persistir FLIP antes da UI existir só carrega valores de songs
   do ORB. Mitigação: persistência junto ao passo 3; UI de FLIP é outro porte.
8. **Lanes inexistentes** (baixo): não há automação no Reborn; as linhas `auto.*` ficam fora
   do RGEN v2 por falta do recurso, não por decisão de formato.
