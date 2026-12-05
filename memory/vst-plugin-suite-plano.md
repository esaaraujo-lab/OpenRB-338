# Plano — suíte de plugins VST3: rack completo + instrumentos separados (T11)

Data: 2026-12-03. Estado: **plano, nada implementado — exceto o que o §0.1
abaixo registra como já existente**. Branch main. Regra deste plano:
ler código e documentos apenas; nenhum `cargo` foi rodado aqui; nenhum
arquivo-fonte foi editado; só este plano + a seção T11 no ROADMAP.

## 0.1 Estado em 2026-12-05 (atualização, sem reescrever o plano)

- **GENERATE + `.rbsx` já estão no main (`f2315ee`, 04/12):** GENERATE (RNDM)
  portado do ORB-338X (commits `098de50` + `49e1727`, chunk `RGEN` no
  `.rbse`) e compatibilidade `.rbsx` (chunk `OGEN`, round-trip das linhas
  só-ORB em `extra`, `crates/orb-ui/src/rbsx.rs`). O que o plano previa
  como futuro em §§2-4 para GENERATE/`.rbsx` vale agora como existente.
- **Clone da 303 do ORB MERGIDO no main (`0d7d8ea`, 05/12 01:26) e no branch
  (`8e77c6c`, 05/12 07:40):** arte/layout da 303, estado de UI do LFO, LEDs
  de step, waveform clicável, coluna MIX. GENERATE unificado (um só
  `generate_open`, um só `toggle_generate(Option<usize>)`, menu lê
  `App::generate_open`); OGEN persiste LFO + solo dentro do `GenState`, sem
  chunk novo. Os conflitos do merge (`generate.rs`/`rgen.rs`/`state.md`)
  mantiveram os dois lados — `GenState` tem `drum_gain` + `lfo` + `solo`.
- **Fundação pronta no branch (`vst-plugin-4-canais`, QC APROVADO):**
  item (1) FX dedicado por canal no estado (`47fdb49`), item (3) drum gain
  em músicas novas (`3f89a9a`), item (6) settings unificados (`fb9acde`).
- **Escopo deste branch (`vst-plugin-4-canais`):** a ordem do Elton de
  05/12 01:08 — plugin VST com QUATRO CANAIS INDEPENDENTES ao abrir, cada
  canal com seus próprios efeitos (rack dedicado PCF/Delay/Dist/Comp por
  instrumento), funções do ORB e sampler 3-M4T1C como 5º canal opcional.
  Plano de implementação em `memory/vst-4canais-plano.md` (itens 1-8, com
  estado atual, mudança, aceite e dependência do merge do clone) + §5 com
  as atualizações do Elton de 05/12 (especificação VST3 de 5 plugins, modelo
  de deploy do original, MIDI + MIDI Learn + mapeamento adaptativo, sampler
  em espera, versão DJ como próxima fase, sequência clone/sampler + MIDI →
  VST3 → DJ).
- **Sequência final (Elton, 05/12 04:04/04:14):** clone/sampler + MIDI (em
  paralelo) → VST3 → versão DJ. A construção final do VST3 espera o clone
  da 808/909, o rework do sampler E a frente MIDI caírem no main; depois
  disso, revisar o plano de implantação antes de finalizar. O `release.yml`
  do Reborn continua esperando a suíte pronta — **NÃO disparar o release do
  plugin antes**.

## 0. Decisões fechadas (o pedido do Elton, 2026-12-03 18:55)

1. **Plugins VST de cada instrumento, num ÚNICO instalador:** um plugin com o
   rack completo + os plugins separados (TB-303, TR-808, TR-909, sampler
   3-M4T1C e qualquer instrumento futuro do rack, incluindo slots VSTi) —
   **todos com o rack Master com os efeitos**.
2. **Carregar .rbs no rack completo E nos módulos separados** (o módulo
   separado abre o .rbs e assume só o seu instrumento/pattern).
3. **Um botão para criar a trilha MIDI completa na DAW.**
4. **Um único clique no botão de import do instrumento separado já cria a
   trilha MIDI já desenhada** (o pattern do instrumento vira notas MIDI na
   track).
5. **Abrindo o rack completo no VST na DAW e arrastando um instrumento, ele se
   destaca e vai para uma faixa MIDI — e o rack de efeitos vai colado nele —
   e aí é só clicar no botão para exportar o MIDI.**
6. **Tudo isto vale para QUALQUER um dos instrumentos** (decisão do Elton
   18:55) — 303-1, 303-2, 808, 909, 3-M4T1C, futuros (TR-707, VSTi).
7. **A suíte TEM que ser compatível com os .rbm** (complemento do Elton):
   cada plugin separado carrega o seu próprio .rbm, o rack completo carrega um
   .rbm por instrumento, o .rbm viaja junto no arrastar/import (ou é
   referenciado por caminho + sha, como o plugin já faz), e se o .rbm não
   estiver instalado na máquina que abre o projeto há fallback para o
   Standard, com aviso.

## 1. Honestidade técnica — o que um VST3 pode e não pode fazer

Isto é o ponto central do plano; nada aqui promete mágica. Um plugin VST3 é
um hóspede dentro da DAW: ele recebe áudio/MIDI, mostra o seu editor e guarda
o seu estado no projeto. **Ele não cria trilhas, não insere outros plugins e
não escreve itens MIDI nas tracks da DAW.** Não existe chamada VST3 para
"criar uma track" ou "instanciar o plugin X na track Y". Tudo o que o Elton
pediu é alcançável — mas pelo mecanismo real de cada caso, não por criação
direta:

| Pedido do Elton | Mecanismo real (VST3 + host) |
|---|---|
| Botão "criar a trilha MIDI completa" (§6.1) | O plugin gera um **ficheiro MIDI multi-track** (tipo 1, uma track por instrumento) e inicia o **arrastar do SO** desse ficheiro (o mesmo mecanismo do drag-out da task-203). Soltar o ficheiro na DAW é o que cria as tracks/itens — o host lê o ficheiro e cria uma track por track MIDI (o REAPER faz isto ao soltar no arrange vazio; verificar por host nos testes, §11). O botão em si gera e oferece o ficheiro; a criação das tracks é do host. |
| Import de um clique desenha a trilha (§6.2) | O botão gera o **clip MIDI do pattern do módulo** (a mesma conversão de `clip.rs`) e inicia o arrastar do SO. **Um clique = um arrastar**: o botão não escreve notas na track sem o drop. Soltar o clip na track cria o item MIDI já desenhado. A variante ficheiro é o botão "Exportar .mid", que grava o `.mid` (para hosts onde o arrastar não funciona). |
| Arrastar o instrumento do rack completo para uma faixa MIDI, com o rack de efeitos colado (§6.3) | O arrastar carrega **dois ficheiros**: o clip `.mid` do instrumento (vira o item MIDI na track) + um ficheiro de **estado do módulo** (`.rbse` de um só módulo: pattern + kit/mod + FX dedicado). O `.mid` não consegue carregar settings de FX — um ficheiro MIDI só tem notas. O FX colado chega ao destino pelo **segundo gesto**: um clique no botão Import do plugin separado já inserido naquela track, que lê o ficheiro de estado do módulo. **Dois gestos, não um** (arrastar + um clique) — é o limite do VST3, registado como tal; ver §6.3 e o `Decide` D3. |
| "Exportar o MIDI com o botão" (§6.3) | Botão que grava o `.mid` do pattern (ou dos patterns) num ficheiro, via seletor de ficheiro do SO ou pasta por defeito. Isto o plugin faz sozinho, sem o host. |

**Consequências que o plano assume (não esconder):**
- Inserir o plugin separado na track de destino é um passo manual da DAW
  (o utilizador insere `Reborn 338 TR-808` na track, como qualquer plugin).
  O botão Import vive **dentro** do plugin separado; sem a instância
  inserida, não há onde clicar.
- O arrastar do SO já existe e está provado no repo (`docs/plugin.md` §12,
  `src/drag.rs`: macOS `NSDraggingItem`, Windows `DoDragDrop`/`CF_HDROP`,
  Linux X11 XDND). A suíte **reutiliza** esse mecanismo, não inventa outro.
  O que é novo é o conteúdo arrastado (multi-track, ficheiro de estado do
  módulo) e os botões que o disparam.
- Um `.mid` solto numa track **não** configura o plugin dessa track. A
  configuração (kit, FX dedicado, pattern selecionado) viaja no ficheiro de
  estado do módulo e entra pelo botão Import. Quem esperar que o drop sozinho
  configure tudo vai ficar desapontado — o plano diz isto aqui, não na hora
  do teste.

## 2. Fatos de partida verificados (não re-derivar)

- **O plugin do rack completo já existe** (`crates/orb-plugin`, `docs/plugin.md`):
  nice-plug 0.4.2 + `vst3` 0.3.0, editor em nice-plug-egui + egui-baseview +
  wgpu 30. Uma instância é o ReBirth inteiro (2× 303, 808, 909, efeitos,
  mixer), motor `orb-engine` a 44,1 kHz em blocos de 64, 119 parâmetros
  (86 contínuos + 33 stepped), modos Latch/Gate/Note, per-device outputs
  (Mix + 303-1/303-2/808/909) e drum outputs (task-300).
- **Identidade do plugin atual:** nome/vendor `Reborn 338` (renomeado
  2026-12-03), VST3 class ID `EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6`,
  categoria Instrument|Synth, saída estéreo, uma entrada MIDI. **Cada plugin
  novo precisa do seu próprio class ID** (gerar 4+ UUIDs novos na
  implementação; nunca reutilizar o do rack completo — dois plugins com o
  mesmo class ID são o mesmo plugin para o host).
- **O clip MIDI já existe** (`crates/orb-plugin/src/clip.rs`, `docs/plugin.md`
  §12, task-203): Standard MIDI File tipo 0, uma track, 192 ticks por
  semínima (1 tick MIDI = 1 engine tick), nome da track `303-1 A1` / `808 C2`,
  4/4 sem tempo (o tempo é o do host), notas no canal da secção (1..4), notas
  da 303 a seguir o gate, bateria com 24 ticks, velocities de exportação,
  shuffle embutido (`docs/midi.md` §5.6). O drag-out escreve o clip em
  `OpenRB-338/clips/<pid>-<ms>-<n>/` na pasta temporária e varre pastas com
  mais de 10 minutos (`clip::sweep`).
- **Note mode já existe** (`docs/plugin.md` §9, task-200): em note mode a song
  está parada e uma nota MIDI no canal 1..4 toca o device pelo mapeamento de
  `docs/midi.md` §5 (303: pitch = nota, 36 = C, accent = velocity ≥ 100;
  bateria em notas GM: 36 BD, 38 SD, 42 CH…). É o que faz um clip solto numa
  track tocar o instrumento certo — **o clip de um módulo só soa certo se a
  track onde cai tiver o plugin (completo ou separado) em note mode**.
- **O estado do plugin já guarda song + mod** (`docs/plugin.md` §5): campo
  `orb` (JSON v1) com `song` (o `.rbs` em base64), `patterns` (os 4 arrays),
  `mod` = `{name, sha256, data}` (o `.rbm` recifrado em base64) ou null para o
  kit embutido, `mode`, `preview`, `routing`. No restore, o SHA-256 do mod é
  conferido; um estado que não parseia dá uma song nova com `last_error`.
- **O plugin já carrega .rbs** (`load_song`, `docs/plugin.md` §6): File > Open
  carrega a song com os seus patterns e controlos e o mod da instância. O que
  falta é o **filtrar por instrumento** (a secção §4).
- **Os mods .rbm já são suportados em todo o lado:** crate `rbm`
  (parse/pack/recrypt), kit embutido `assets/Standard.rbm`, pasta de mods via
  `ORB_MOD_DIR`/`--mod-dir` no standalone e no `orb`, o plugin grava o `.rbm`
  no estado por sha256 e tem o seletor de mod (menu Mods / `set_mod`),
  e os mods por instância (`RKIT`/`RACK`, commits `feace3a`/`f504d95`) são
  construídos sobre isso. A suíte não cria suporte a .rbm — **estende o que
  existe a um módulo por plugin** (§5).
- **O instalador único já existe e já instala o plugin** (`release.yml`,
  `scripts/package-installer.sh`, `scripts/package-pkg.sh`): o NSIS (Windows
  x64 + ARM64) instala o standalone + o componente opcional "VST3 plugin"
  (ligado por defeito) em `%COMMONPROGRAMFILES%\VST3` (`OpenRB-338.vst3`); o
  `.pkg` macOS (task-238) instala os plugins e apaga o velho bundle CLAP; o
  AppImage é só o standalone. A suíte **estende estes instaladores**, não cria
  um sistema novo (§9).
- **O rack modular já pousou no motor** (`feace3a`/`f504d95`/`8ebc71a`):
  `crates/orb-engine/src/rack.rs` (`ModuleKind`, `KitSource`, `ModuleSpec`,
  `build_modules`, `MAX_MODULES = 8`), chunks `RKIT` + `RACK` v1 sob `RB40`
  depois de `TRKL` (`crates/rbs/src/lib.rs`). O trabalho "AGORA" do plano de
  interação (`memory/rack-interaction-plano.md`) — menus, collapse, slot
  genérico MIDI/áudio, editor de pattern por plugin, rack dedicado, `RACK` v2
  + `RPLG` + `RFXD` — é o pré-requisito da suíte (ver §13); sem ele não há
  módulo separado que faça sentido.
- **O host VST3 (T10, `memory/vst3-plano.md`) NÃO é pré-requisito da suíte.**
  A suíte é o lado plugin (o Reborn 338 como hóspede na DAW), que já existe;
  o host é o lado inverso. A única intersecção é o slot VSTi: quando o host
  existir, um módulo VSTi no rack pode virar um plugin separado da suíte —
  ver §3.3 e o `Decide` D6.
- **Nomes:** produto Reborn 338 (nome de exibição; internos não mudam: repo
  `OpenRB-338`, crates `orb-*`, binário `orb`, `.rbs`/`.rbse`). A forma do
  nome em ficheiros ("Reborn-338"? "Reborn338"?) está por decidir (nota da
  renomeação em `memory/state.md`) — a suíte usa `Reborn-338-<instrumento>`
  como proposta e confirma no `Decide` D4.

## 3. A suíte — os produtos

Um instalador, cinco plugins (mais os futuros). **Todos incluem o rack Master
com os efeitos** (o Master é parte de cada plugin, não só do rack completo):
Master (volume + nível), Mixer do instrumento, PCF, Delay, Distortion,
Compressor — os mesmos DSPs do `orb-engine`, com os mesmos parâmetros e
escalas. O que muda por plugin é quantos instrumentos lá estão dentro.

| Plugin (bundle) | Class ID | O que lá está dentro | Canais MIDI (note mode) | Editor |
|---|---|---|---|---|
| **Reborn 338 Rack** (`Reborn-338-Rack.vst3`) | o atual `EFAB08AF-…-D3D6` | O rack completo: 2× 303, 808, 909, 3-M4T1C + módulos do rack (incl. VSTi, quando o host existir) + Master | 1..4 (303-1, 303-2, 808, 909) + sampler | o painel atual (`orb-ui`) |
| **Reborn 338 TB-303** (`Reborn-338-303.vst3`) | novo UUID | Uma 303 + Master | 1 (a 303 é o canal 1 do plugin) | o painel da 303 + Master |
| **Reborn 338 TR-808** (`Reborn-338-808.vst3`) | novo UUID | Uma 808 + Master | 1 | o painel da 808 + Master |
| **Reborn 338 TR-909** (`Reborn-338-909.vst3`) | novo UUID | Uma 909 + Master | 1 | o painel da 909 + Master |
| **Reborn 338 3-M4T1C** (`Reborn-338-3M4T1C.vst3`) | novo UUID | O sampler (8 lanes, slices 8/16/32/64) + Master | 1 (lanes → notas, §3.2) | o painel do sampler + Master |

### 3.1 Como se constrói um plugin separado (uma base, não 4 reescritas)

- **Uma base de código, 4+ bundles.** O crate `orb-plugin` fica o rack
  completo. Um crate novo **`orb-plugin-single`** (nome de trabalho) contém o
  plugin de um instrumento, com **uma feature Cargo por instrumento**
  (`303`, `808`, `909`, `sampler`) — cada feature compila o mesmo crate num
  bundle diferente (nome + class ID + o device + o Master + o editor
  filtrado a esse instrumento). Alternativa rejeitada: 4 crates separados —
  quadruplicaria o código do Master, do estado e dos testes para o mesmo DSP.
  O `cargo xtask bundle` ganha o pacote novo (um bundle por feature; o
  `bundler.toml` por feature, como o do `orb-plugin`).
- **O que o plugin separado reutiliza sem mudar:** o `orb-engine` (o device é
  o mesmo código do rack — a 808 do plugin separado é a 808 do rack), o
  `orb-player` (o split UI/áudio lock-free, `Player::with_call_frames`),
  o `clip.rs` (a conversão pattern → MIDI), o `drag.rs` (o arrastar do SO),
  o estado `orb` (§5), os parâmetros (o subconjunto do instrumento +
  Master — os ids `d<device>c<n>` mantêm-se, o que torna os estados
  compatíveis por device; ver §3.4).
- **O que é novo por plugin separado:** o documento de **um só instrumento**
  (song filtrada, §4), o editor filtrado (só a fileira do instrumento + o
  Master — o painel é o mesmo `orb-ui`, com as outras fileiras escondidas, não
  um painel novo), os botões de MIDI (§6: Import, Exportar MIDI, Criar trilha
  no rack completo), e o **modo de instrumento único**: o plugin separado só
  tem um device, por isso o note mode ouve só o seu canal (canal 1 do plugin
  — o host vê um instrumento, não quatro).
- **Saídas de áudio:** o plugin separado tem Mix (estéreo) + a sua saída
  aux de device (como o §13 do `docs/plugin.md`: o rack completo tem Mix +
  4 aux; o separado tem Mix + 1 aux do seu device; a 808/909 separadas
  mantêm os drum outputs individuais do §13.1, porque são do device).

### 3.2 O sampler separado — o mapa de notas (decisão deste plano)

O sampler tem 8 lanes, não teclas. Para o clip MIDI e o note mode, cada lane
é uma nota: **lane i → nota MIDI 36+i (C1..G1)**, velocity = nível/acento da
lane. É o mapa mais simples e o único que cabe no clip tipo 0 sem inventar
um formato novo. (Alternativa considerada: notas GM de bateria por lane —
rejeitada, porque as lanes do sampler não são bateria GM; o utilizador
carrega o que quiser em cada lane.) O mapa fica em `docs/midi.md` §5 junto
aos outros, na implementação.

### 3.3 Instrumentos futuros — a regra de extensão

Qualquer instrumento novo do rack (TR-707, um synth novo, um slot VSTi com
host) vira um plugin separado da mesma forma: **+1 feature no
`orb-plugin-single` + 1 class ID + 1 entrada no instalador**. Nada no
instalador, no formato de estado ou no fluxo de MIDI muda por instrumento.
Um slot VSTi como plugin separado só faz sentido depois do host T10 (o
plugin separado teria de hospedar o VSTi — é o host dentro do plugin); até
lá, VSTi fica fora da suíte (`Decide` D6).

### 3.4 Compatibilidade de estados entre o rack completo e os separados

- Os **ids de parâmetro** (`d<device>c<n>`) são os mesmos nos dois lados, por
  device: um estado do rack completo e um estado do plugin separado falam do
  mesmo device com os mesmos ids. O que o separado não tem (os outros
  devices) simplesmente não existe no seu estado.
- O **formato do estado** (`orb`, JSON v1) é o mesmo; o separado lê o campo
  `song` do estado do rack completo e filtra-o (§4). Um preset guardado no
  rack completo abre no separado (só o instrumento dele) e vice-versa (o
  separado guarda uma song de um instrumento; o rack completo abre-a e os
  outros instrumentos ficam com os defaults — ver §4.3).

## 4. Carregar .rbs no rack completo e nos módulos separados

### 4.1 O rack completo — como hoje, sem mudar

File > Open carrega a song inteira (`.rbs` ou `.rbse`): todos os patterns,
controlos, kits/mods por instância, módulos do rack, racks dedicados. É o
`load_song` atual (`docs/plugin.md` §6). Nada muda aqui.

### 4.2 O módulo separado — filtrar a song ao seu instrumento

O módulo separado abre o mesmo `.rbs`/`.rbse` e **assume só o seu
instrumento**:

| Dado da song | O que o módulo separado faz |
|---|---|
| Patterns do seu instrumento (os 32, A1..D8) | Carrega-os; o pattern selecionado é o da song. |
| Patterns dos outros instrumentos | Ignora-os (não os apaga do ficheiro — ver §4.3). |
| Controlos do seu instrumento (tune, cutoff, níveis, switches…) | Carrega-os como parâmetros (os ids são os mesmos, §3.4). |
| Controlos dos outros / mixer geral / Master | Ignora-os; o Master do módulo separado começa nos seus próprios defaults (o Master pertence ao plugin, não à song — ver §7 e o `Decide` D2). |
| Kit/mod do seu instrumento (RKIT/RACK) | Carrega o seu `.rbm` (§5); sem `.rbm`, Standard + aviso. |
| Rack dedicado do seu instrumento (RACK v2 / RFXD) | Carrega-o — é o FX colado do §6.3. |
| Tempo / shuffle | Carrega-os (o tempo da song; o shuffle do instrumento). |
| Módulos extra do rack (um segundo 808, um VSTi…) | Ignora-os; o módulo separado é um instrumento, não um rack. |

- **O seletor de instrumento no abrir:** se a song tem **dois** 303s (ou
  dois 808s) e o módulo aberto é o TB-303, qual dos dois ele assume? Por
  defeito, o **primeiro** da lista do rack (id mais baixo). Se o utilizador
  quiser o segundo, o File > Open do módulo separado mostra um seletor
  ("esta song tem 303-1 e 303-2 — qual carregar?") quando há mais de uma
  instância do kind. É um `Decide` pequeno (D7) só sobre o default; a regra
  "primeiro por defeito + seletor quando há mais de um" é a recomendação
  deste plano.
- **O sampler separado:** carrega as lanes, slices, waves e settings do
  sampler. **Risco aberto:** a persistência do estado do 3-M4T1C no `.rbs`
  é um item aberto do T8 (`memory/state.md`: "the RBS persistence of the
  3-M4T1C state (T3 covers it)") — as waves das lanes podem não viajar no
  `.rbs`. O módulo separado do sampler depende desse trabalho; até ele
  existir, o sampler separado carrega patterns/settings mas **não garante
  as waves** (`Decide` D5: confirmar com o Elton se o sampler separado
  espera por esse trabalho ou se vai sem waves persistidas).

### 4.3 Guardar de volta — não destruir os outros instrumentos

É o ponto onde um desenho ingénuo corromperia músicas. Um módulo separado
que abre um `.rbse` completo e guarda **não pode** reescrever o chunk `RACK`
só com ele próprio — apagaria os outros módulos do ficheiro.

- **Regra:** o módulo separado **preserva byte a byte** os chunks e as
  entradas do `RACK` que não são dele. O mecanismo já existe: o leitor de
  `rbs` mantém chunks desconhecidos como `Unknown` e o `compose` re-emite-os
  (`docs/plugin.md` §5, plano de interação §8.2: "versão desconhecida →
  `Unknown`, a música abre, o chunk sobrevive ao save"). O módulo separado
  aplica o mesmo às entradas do `RACK` de outros módulos: lê-as, guarda-as,
  re-escreve-as intactas. O seu próprio pattern/kit/dedicado é o único que
  muda.
- **Teste que prova isto** (§11, teste S-4): abrir um `.rbse` completo no
  módulo separado da 808 → mexer no pattern da 808 → guardar → abrir no
  rack completo → os outros instrumentos estão intactos (patterns, kits,
  dedicados byte-idênticos ao original).
- **Guardar como novo ficheiro:** o "Guardar como" do módulo separado
  escreve um `.rbse` com **só** o seu instrumento (um `RACK` de uma entrada)
  — é o ficheiro de estado do módulo do §6.3, e é também o formato que o
  botão Import lê.

## 5. Compatibilidade com os .rbm (o complemento do Elton)

### 5.1 O que já existe e a suíte reutiliza

- O motor, o standalone e o plugin já suportam mods `.rbm`: crate `rbm`
  (parse/pack/recrypt — só mods recifrados, `orb mod recrypt`), kit embutido
  `assets/Standard.rbm`, pasta de mods via `ORB_MOD_DIR`/`--mod-dir`, o
  plugin grava o mod no estado como `{name, sha256, data}` (base64 do `.rbm`
  recifrado) e tem o seletor de mod (menu Mods / `set_mod`, `docs/plugin.md`
  §5–§6), e os mods por instância (`RKIT`/`RACK`) assentam sobre isto.
- **A suíte não cria suporte a .rbm. Estende o que existe a um módulo por
  plugin** — um `.rbm` por instrumento, em vez de um `.rbm` por instância do
  rack completo.

### 5.2 Um .rbm por instrumento

| Plugin | O .rbm que carrega |
|---|---|
| Rack completo | **Um .rbm por instrumento**: 303-1, 303-2, 808, 909 (e sampler, se o mod trouxer sons dele) — é o `RKIT`/`RACK` que já existe: cada entrada do rack tem o seu `KitSource` (Standard / Mod INFO name / pasta do utilizador). |
| TB-303 separado | O `.rbm` da 303 (o `KitSource` dessa instância). |
| TR-808 separado | O `.rbm` da 808. |
| TR-909 separado | O `.rbm` da 909. |
| 3-M4T1C separado | O `.rbm` do sampler, se houver; senão os sons carregados nas lanes (que não são `.rbm` — ver §5.4). |

- **O seletor de mod existe em cada plugin separado** (menu Mods, como no
  rack completo): escolher um `.rbm` para aquele instrumento. O plugin
  separado só mostra os mods que têm sons para o seu instrumento (o `.rbm`
  é o mesmo ficheiro para todos, mas a 808 só usa os samples da 808).
- **O kit por defeito é o Standard embutido** (`assets/Standard.rbm`), como
  hoje. Um plugin separado acabado de inserir soa com o Standard até o
  utilizador escolher um mod.

### 5.3 Como o .rbm viaja no arrastar/import

Um ficheiro MIDI **não** pode carregar um `.rbm`. O `.rbm` viaja **por
referência**, como o plugin já faz:

- **No ficheiro de estado do módulo** (`.rbse` de um só módulo, §6.3): o
  chunk `RACK`/`RKIT` guarda a referência ao kit — `KitSource` = Mod INFO
  name (+ o SHA-256 do `.rbm`, como o estado do plugin já guarda em
  `mod.sha256`). O ficheiro de estado **não embute** o `.rbm` inteiro (os
  mods têm 2,6–9,4 MB; o estado do plugin embute-o em base64 no projeto da
  DAW, mas o ficheiro de estado do módulo é uma referência leve — ver a
  nota abaixo).
- **Na importação** (botão Import, §6.2–6.3): o plugin resolve a referência
  por esta ordem: (1) o `.rbm` com esse SHA na pasta de mods configurada
  (a setting de pasta de mods do plugin — ver abaixo); (2) o `.rbm` com
  esse INFO name na mesma pasta; (3) se nenhum existir, **fallback para o
  Standard + aviso** ("mod <nome> não encontrado — a usar o Standard"), como
  o plugin já faz no restore (§5.4). O aviso é visível (barra de estado +
  `last_error`), nunca silencioso.
- **A pasta de mods no plugin:** o plugin hoje não tem pasta de mods
  configurável (o mod chega pelo estado ou pelo seletor de ficheiro). Para a
  suíte, cada plugin ganha uma setting **pasta de mods** (um caminho, guardado
  nas settings do plugin, partilhado por todos os plugins da suíte na mesma
  máquina) — é o `ORB_MOD_DIR` do standalone, no plugin. Sem ela, a
  referência por SHA não resolve em lado nenhum. É trabalho pequeno, mas é
  pré-requisito do §6.3.
- **Nota — embutir vs referenciar:** o estado do plugin na DAW **embute** o
  `.rbm` em base64 (`mod.data`, `docs/plugin.md` §5) — por isso um projeto
  da DAW abre igual noutra máquina. O ficheiro de estado do módulo
  (`.rbse`) **referencia** por SHA — por isso depende da pasta de mods na
  máquina de destino. Se o Elton quiser que o ficheiro de estado do módulo
  também embuta o `.rbm`, é uma opção (`Decide` D8): o ficheiro cresce
  2,6–9,4 MB por módulo, mas fica autocontido. Recomendação deste plano:
  **referência por defeito** (ficheiros leves, a pasta de mods é o mecanismo
  do repo), com a opção de embutir registada como trabalho futuro.

### 5.4 Se o .rbm não estiver instalado na máquina que abre o projeto

| Situação | O que acontece |
|---|---|
| Projeto da DAW com o estado do plugin (o `.rbm` embutido em base64) | **Abre igual** — o mod vem no estado, não precisa de estar instalado. É o comportamento atual do plugin. |
| Ficheiro `.rbse` / estado do módulo com referência por SHA | Resolve na pasta de mods (§5.3); se não resolver, **Standard + aviso** ("mod <nome> não encontrado"). A música/projeto abre sempre; **nunca** falhar o load por falta de um mod. |
| `.rbm` com o SHA certo mas o INFO name diferente (o ficheiro foi renomeado) | O SHA manda: carrega-se pelo SHA. O nome é só para mostrar. |
| `.rbm` corrompido / SHA não confere | Como o restore do plugin hoje: rejeita-se o mod, Standard + `last_error` com o motivo. |
| Sampler: waves das lanes em falta | O sampler não usa `.rbm` para as lanes (usa ficheiros de sample). Uma lane sem wave soa em silêncio e mostra "sample em falta" — nunca falha o load. (Depende do D5.) |

**A regra de ouro, igual à do plugin:** um mod em falta degrada para o
Standard com aviso, nunca impede abrir. É a mesma regra do T3/RKIT ("missing
sources degrade to the standard kit with a warning, never a load failure",
ROADMAP §5.2).

## 6. Os três fluxos exatos

### 6.1 Fluxo A — o botão "Criar trilha MIDI completa" (no rack completo)

**O que o utilizador faz:** abre o rack completo na DAW, clica no botão
"Criar trilha MIDI" (na barra do rack, ao lado do botão de exportar MIDI).

**O que o plugin faz:**
1. Gera um **ficheiro MIDI tipo 1** (multi-track): uma track por instrumento
   — `303-1`, `303-2`, `808`, `909`, `3-M4T1C` — cada uma com o pattern
   selecionado desse instrumento, convertido por `clip.rs` (a mesma
   conversão do drag-out: 192 ticks/semínima, notas no canal do instrumento
   dentro da sua track, shuffle embutido, nome da track
   `<secção> <pattern>`). O tempo não vai no ficheiro (o da DAW manda).
   Instrumentos sem pattern (pattern vazio) geram uma track vazia com o nome
   — ou nenhuma track? **Decisão deste plano:** gera a track vazia com o
   nome, para a DAW criar a track correspondente mesmo sem notas (o
   utilizador vê as 5 tracks; se não quiser uma, apaga-a na DAW).
2. Escreve o ficheiro em `OpenRB-338/clips/<pid>-<ms>-<n>/Reborn-338-full.mid`
   (a mesma pasta temporária do drag-out, com o mesmo `sweep` de 10 minutos).
3. Inicia o **arrastar do SO** desse ficheiro (`drag::start`, o mecanismo da
   task-203).

**O que a DAW faz (não é o plugin):** ao soltar o ficheiro no arrange, o
host importa-o e cria **uma track por track MIDI**, cada uma com o seu item
já desenhado. O REAPER faz isto ao soltar no espaço vazio do arrange; outros
hosts podem importar tudo para uma só track ou perguntar — **verificar por
host nos testes** (§11, teste S-6: REAPER + pelo menos mais um host).

**O que viaja:** só as notas (patterns). Não viajam kits/mods, FX dedicado
nem Master — a trilha MIDI completa é notas; o som continua a vir do rack
completo (o utilizador mete o plugin separado em cada track se quiser o som
por track — ver §6.3). **Isto é deliberado:** o botão cria a trilha MIDI,
não duplica o rack.

**Variante ficheiro:** o mesmo botão, com um segundo item no menu
("Exportar MIDI completo…"), grava o `.mid` onde o utilizador escolher
(seletor de ficheiro do SO), para hosts onde o arrastar não funciona.

### 6.2 Fluxo B — o Import de um clique no instrumento separado

**O que o utilizador faz:** tem o plugin separado (ex.: TR-808) numa track
da DAW, com um `.rbs` carregado nele (File > Open), e clica **uma vez** no
botão **Import** (na barra do módulo).

**O que o plugin faz:**
1. Toma o pattern selecionado do instrumento **da song carregada** (a fonte
   é o `.rbs` já aberto no módulo — sem `.rbs` carregado, o botão abre o
   seletor de ficheiro uma vez; ver o `Decide` D1).
2. Converte o pattern para o clip MIDI (`clip.rs`, a mesma conversão do
   drag-out: tipo 0, track com o nome `808 C2`, notas no canal 1 do plugin,
   shuffle embutido).
3. Escreve o clip na pasta temporária (`OpenRB-338/clips/.../808 C2.mid`) e
   inicia o **arrastar do SO**.

**O que o utilizador faz a seguir (o segundo gesto, que é do SO, não do
plugin):** solta o clip na track da DAW. O item MIDI aparece **já
desenhado** — as notas do pattern, no tempo da DAW. **Um clique no botão +
um drop = a trilha desenhada.** O botão sozinho não escreve notas na track
(ver §1) — o plano não esconde este segundo gesto; o "um único clique" do
pedido é o clique no botão, e o drop é o gesto do SO que o botão inicia.

**Variante ficheiro:** "Exportar .mid" grava o clip onde o utilizador
escolher, sem arrastar.

**O que viaja:** as notas do pattern selecionado (+ o shuffle embutido).
Não viajam o kit/mod nem o FX — o kit/mod já está no módulo separado (ele
carregou o `.rbs`, §4.2) e o FX dedicado do módulo já lá está. O Import
desenha a trilha; o som já lá estava.

### 6.3 Fluxo C — arrastar o instrumento do rack completo para uma faixa MIDI

**O que o utilizador faz:** com o rack completo aberto na DAW, **arrasta um
instrumento** (a sua fileira/cabeçalho — o ponto de arrastar é o cabeçalho do
módulo, não os controlos) para fora do editor, e solta-o sobre uma faixa
MIDI da DAW. Depois, naquela faixa, **clica no botão** (Import, no plugin
separado desse instrumento, já inserido na faixa) para exportar o MIDI.

**O que o plugin faz no arrastar (gesto 1):**
1. Gera o clip MIDI do instrumento (o pattern selecionado, `clip.rs`).
2. Gera o **ficheiro de estado do módulo**: um `.rbse` de um só instrumento
   (§4.3) com o pattern (os 32, não só o selecionado), o kit/mod por
   referência (§5.3), o **rack de efeitos dedicado** do instrumento
   (PCF/Delay/Dist/Comp + settings — é o "rack de efeitos colado"), o nível/
   pan do canal e o pattern selecionado. O Master **não** vai (ver §7).
3. Escreve os dois ficheiros na pasta temporária do arrastar
   (`OpenRB-338/clips/<pid>-<ms>-<n>/808 C2.mid` +
   `808 C2.rbse`) e inicia o arrastar do SO com **os dois ficheiros**
   (o `drag.rs` hoje arrasta um ficheiro; estende-se a uma lista — no
   Windows `CF_HDROP` já é uma lista; no macOS, dois `NSDraggingItem`s; no
   X11, duas URIs no `text/uri-list`).

**O que a DAW faz:** soltar os dois ficheiros na track importa o `.mid`
como item MIDI (já desenhado) e **ignora o `.rbse`** (a DAW não sabe o que
é) — o `.rbse` fica na pasta temporária ao lado do `.mid`, à espera do
Import. (Se o host importar os dois ficheiros como dois itens, o `.rbse`
aparece como item estranho — verificar no REAPER nos testes; se for um
problema, o arrastar passa a levar só o `.mid` e o `.rbse` vai por um botão
"Exportar estado do módulo" — ver o `Decide` D3.)

**O que o utilizador faz a seguir (gesto 2):** na faixa de destino, com o
plugin separado desse instrumento inserido (passo manual da DAW, §1), clica
no botão **Import** — que abre por defeito a pasta do último arrastar
(`OpenRB-338/clips/<pid>-<ms>-<n>/`, guardada na setting do plugin) e
carrega o `.rbse` do módulo: patterns (os 32), kit/mod por referência
(resolvido na pasta de mods, §5.3, com fallback Standard + aviso), FX
dedicado (o rack colado, aplicado ao módulo), nível/pan, pattern
selecionado. **A partir daí a faixa tem: o item MIDI desenhado + o
instrumento com o seu som, o seu kit e o seu FX dedicado.**

**O botão "exportar o MIDI" do pedido:** é o botão Exportar MIDI do plugin
separado (§6.2, variante ficheiro) — depois do Import, um clique grava o
`.mid` do pattern. No rack completo, o mesmo botão grava o MIDI completo
(§6.1, variante ficheiro).

**A honestidade, repetida porque é o ponto mais sensível:** o arrastar
sozinho não configura o plugin da track de destino — nenhum mecanismo VST3
o permite. O fluxo C são **dois gestos** (arrastar + um clique no Import).
Se o Elton esperava um só gesto, o `Decide` D3 regista a alternativa mais
próxima (o arrastar levar só o `.mid` + o Import ler a pasta do último
arrastar sem seletor de ficheiro — o clique fica, o seletor sai).

## 7. O que viaja junto — por fluxo

| Dado | Fluxo A (MIDI completo) | Fluxo B (Import 1 clique) | Fluxo C (arrastar instrumento) |
|---|---|---|---|
| Patterns (notas) | Todos, um por track | O selecionado | O selecionado (clip) + os 32 (estado do módulo) |
| Pattern selecionado | Sim (por track) | Sim | Sim |
| Kit/mod por instância (.rbm) | Não | Já está no módulo | Sim, por referência (§5.3) |
| Rack de FX dedicado | Não | Já está no módulo | **Sim — o rack colado** |
| Rack Master (efeitos) | Não | Não | **Não** (ver abaixo) |
| Parâmetros do instrumento | Não | Já estão no módulo | Sim, no estado do módulo |
| Tempo / shuffle | Não (o da DAW) / shuffle embutido nas notas | Shuffle embutido | Shuffle embutido + no estado |
| Nível/pan do canal | Não | Não | Sim, no estado do módulo |

**O Master não viaja (decisão deste plano, `Decide` D2 para confirmar):**
o rack Master pertence à mistura completa — os seus settings são do rack
completo, não do instrumento. O plugin separado tem o **seu próprio**
Master (todos os plugins da suíte incluem o Master, §3), que começa nos
defaults (ou nos settings que o utilizador já lá pôs). Se o Elton quiser
que o Master do rack completo seja copiado para o Master do plugin separado
no Import, é uma opção: o estado do módulo ganharia um bloco "master" e o
Import perguntaria "copiar o Master do rack?". Recomendação: **não copiar
por defeito** — um Master copiado de uma mistura completa para uma track
só quase nunca soa bem, e o utilizador pode sempre copiar à mão.

## 8. Formatos — o que viaja em cada ficheiro

| Ficheiro | Conteúdo | Quem o lê |
|---|---|---|
| `.rbs` | A song original (sem os chunks do fork). O módulo separado lê-o e filtra-o (§4.2). | Rack completo, módulos separados, standalone, ReBirth original. |
| `.rbse` | Um `.rbs` válido + chunks do fork (`RKIT`/`RACK` v1 hoje; `RACK` v2 + `RPLG` + `RFXD` com o trabalho "AGORA"). O ficheiro de estado do módulo (§6.3) é um `.rbse` de um só instrumento. | O fork (rack completo, módulos separados, standalone). O ReBirth original abre-o com os defaults (assunção não provada — o teste no original 2.01 continua obrigatório antes do release, ROADMAP §5.2). |
| `.mid` | O clip do pattern (tipo 0, 192 ticks/semínima) ou o MIDI completo (tipo 1, uma track por instrumento). | Qualquer DAW / qualquer editor MIDI. |
| `.rbm` | O mod (samples + painel). Viaja **por referência** (INFO name + SHA-256) no `.rbse`/estado; **embutido** em base64 só no estado do plugin guardado no projeto da DAW (`docs/plugin.md` §5). | O motor (`rbm`), via a pasta de mods ou o estado. |

## 9. O instalador único

**Um instalador por plataforma, com todos os plugins.** Estende-se o que já
existe (`release.yml`, `scripts/package-installer.sh`,
`scripts/package-pkg.sh`); não se cria um sistema de instalação novo.

| Plataforma | Instalador | O que muda para a suíte |
|---|---|---|
| Windows x64 + ARM64 | NSIS `.exe` (`scripts/package-installer.sh`) | O componente opcional "VST3 plugin" (hoje: um bundle, `OpenRB-338.vst3`) passa a instalar **5 bundles**: `Reborn-338-Rack.vst3`, `Reborn-338-303.vst3`, `Reborn-338-808.vst3`, `Reborn-338-909.vst3`, `Reborn-338-3M4T1C.vst3` — todos para `%COMMONPROGRAMFILES%\VST3`. Um componente por plugin (cada um ligável/desligável, todos ligados por defeito) ou um só componente "VST3 plugins" com os 5? **Decisão deste plano:** um componente por plugin — o utilizador que só quer a 808 não instala o resto; o instalador continua a ser um só ficheiro. O desinstalador remove os 5 + o velho `OpenRB-338.vst3` + o velho `.clap` (a remoção do CLAP já existe, task-278). |
| macOS (x64 + ARM64) | `.pkg` (`scripts/package-pkg.sh`, task-238) | O `.pkg` passa a instalar os 5 bundles em `~/Library/Audio/Plug-Ins/VST3` (ou o caminho do sistema) + o standalone no `.dmg` como hoje. O `.pkg` continua a apagar o velho bundle CLAP. |
| Linux x86_64 + ARM64 | AppImage | **Nada** — o AppImage é só o standalone; os plugins VST3 no Linux instalam-se por cópia manual dos bundles (documentar o caminho `~/.vst3` no README do release). Um instalador Linux fica fora deste plano. |

- **O `cargo xtask bundle`:** hoje faz `OpenRB-338.vst3` de `orb-plugin`. Para
  a suíte, faz **um bundle por feature** de `orb-plugin-single` + o do
  `orb-plugin` (o `release.yml` já descarrega os artefactos `plugins-<target>`
  dos package jobs; passam a ser 5 bundles por target). Os nomes dos bundles
  são os da tabela do §3 (a forma `Reborn-338-…` é a proposta do `Decide` D4).
- **Validação:** cada bundle passa pelo `pluginval` (task-204) como o atual.
  O `tests/exports.rs` do `orb-plugin-single` verifica os 4+ class IDs, os
  nomes e que cada bundle carrega e toca uma nota pela API C do VST3 (o mesmo
  padrão do `exports.rs` atual).
- **Versão:** a versão de cada plugin é a mesma do rack completo
  (`about::VERSION`, `YYYY.MMDD.HHMM (<hash>)`, `docs/plugin.md` §2) — um
  número só para a suíte inteira, não um por plugin.

## 10. Fases com critério de aceite

**Pré-condição (não é desta suíte):** o trabalho "AGORA" do plano de
interação pousou (menus, collapse, slot genérico, editor de pattern por
plugin, rack dedicado, `RACK` v2 + `RPLG` + `RFXD`) + a setting de pasta de
mods no plugin (§5.3). Sem o editor de pattern por plugin não há Import que
faça sentido; sem o `RACK` v2 não há FX dedicado que viaje.

| Fase | O que entrega | Critério de aceite (testável) |
|---|---|---|
| **0 — Spike: um plugin separado toca** | `orb-plugin-single` com a feature `808`: bundle `Reborn-338-808.vst3`, um device + Master, note mode no canal 1, estado `orb` mínimo. | O bundle carrega no REAPER (Windows + macOS), toca notas MIDI no canal 1, o editor abre; `exports.rs` do crate novo passa (class ID + nome + uma nota pela API C). Se a feature-gating não servir (o `nice-plug` exigir um plugin por crate), a fase 0 prova-o e cai-se para 4 crates — a decisão sai do spike, não de uma discussão. |
| **1 — Os 4 separados + o rack completo lado a lado** | Features `303`/`808`/`909`/`sampler` + o rack completo sem regressões; cada separado com o seu editor filtrado e o seu Master. | Os 5 bundles carregam no REAPER; cada separado toca o seu instrumento em note mode; o rack completo continua byte-idêntico (`corpus_golden` + `reaper.rs` verdes); um projeto com os 5 plugins renderiza. |
| **2 — Carregar .rbs nos separados + Import de um clique** | §4.2 (filtrar a song) + §6.2 (botão Import → clip → arrastar) + "Exportar .mid" em cada separado. | Abrir um `.rbse` completo na 808 separada dá os patterns/controlos/kit da 808; o Import de um clique + drop desenha o item MIDI na track do REAPER (teste `reaper.rs` novo: o `.mid` gerado é o clip certo — notas, canal, nome, shuffle); o teste S-4 (§11) prova que guardar no separado não destrói os outros instrumentos. |
| **3 — Arrastar o instrumento do rack completo** | §6.3: arrastar multi-ficheiro (`.mid` + `.rbse` do módulo) + o Import do separado a ler a pasta do último arrastar + o FX dedicado a viajar. | Arrastar a 808 do rack completo para uma track do REAPER cria o item MIDI; um clique no Import da 808 separada nessa track repõe patterns + kit (ou Standard + aviso sem o `.rbm`) + FX dedicado (o áudio com o dedicado difere do sem ele); o `.rbse` do módulo abre no rack completo como um módulo só. |
| **4 — O botão do MIDI completo** | §6.1: o botão no rack completo (ficheiro tipo 1 + arrastar) + "Exportar MIDI completo…". | O `.mid` gerado tem 5 tracks com os nomes certos e as notas certas (teste de `clip.rs` estendido); soltar no REAPER cria 5 tracks com os itens desenhados (teste S-6). |
| **5 — O instalador único** | §9: NSIS com 5 componentes + `.pkg` macOS com 5 bundles + `pluginval` por bundle. | O instalador instala os 5 bundles no sítio certo numa máquina limpa (teste de fumo do CI, como o `appimage-smoke.sh`); o desinstalador remove os 5 + os velhos; um `v*` release tem os 5 bundles. |
| **6 — .rbm de ponta a ponta** | §5: a setting de pasta de mods + a resolução por SHA + o fallback Standard + aviso em cada fluxo. | Cada fluxo (§6.1–6.3) com um mod: com o `.rbm` na pasta, o som é o do mod; sem ele, Standard + aviso visível; o projeto da DAW com o estado embutido abre igual noutra máquina sem a pasta de mods. |
| **7 — Instrumentos futuros** | §3.3: a regra de extensão aplicada ao primeiro instrumento novo (TR-707, quando o rack o tiver). | Um instrumento novo do rack vira plugin separado só com +1 feature + 1 class ID + 1 entrada no instalador; nenhum outro ficheiro muda. |

## 11. Testes (por aceitação)

| # | Aceitação | Onde / como |
|---|---|---|
| S-1 | Um plugin separado carrega e toca (spike) | `orb-plugin-single`: `exports.rs` novo (class IDs, nomes, uma nota pela API C do VST3 por bundle); REAPER (opt-in, `reaper.rs`) com um projeto de uma nota por separado. |
| S-2 | Os parâmetros por device são os mesmos nos dois lados | `params.rs` do crate novo: os ids `d<device>c<n>` do separado são o subconjunto do rack completo; um estado do rack completo abre no separado (só o device dele). |
| S-3 | Carregar .rbs filtra ao instrumento | `orb-plugin-single` + `rbs`: abrir um `.rbse` completo na 808 → patterns/controlos/kit da 808; os outros ignorados; abrir no rack completo depois dá a song intacta. |
| S-4 | Guardar no separado não destrói os outros | `rbs` + `document.rs`: abrir `.rbse` completo na 808 → mexer no pattern → guardar → abrir no rack completo → os outros instrumentos byte-idênticos. |
| S-5 | O Import de um clique desenha a trilha | `clip.rs` estendido + `reaper.rs`: o `.mid` gerado pelo Import tem as notas certas (pitch, gate, velocity, shuffle, nome `808 C2`); o drop no REAPER cria o item com essas notas. |
| S-6 | O MIDI completo cria as tracks | `clip.rs` (tipo 1, 5 tracks, nomes) + `reaper.rs`: soltar o ficheiro no REAPER cria as tracks com os itens; registar o comportamento de um segundo host (a verificar). |
| S-7 | O arrastar do instrumento leva o FX colado | Engine + UI + `reaper.rs`: o `.rbse` do módulo tem o dedicado; o Import repõe-no; o áudio com o dedicado difere do sem ele; sem o `.rbm`, Standard + aviso. |
| S-8 | O instalador instala os 5 e desinstala os 5 | CI (fumo, como o `appimage-smoke.sh`): instalar numa máquina limpa → os 5 bundles no sítio certo; desinstalar → nada fica (nem os velhos). |
| S-9 | Sem regressões no rack completo | `cargo test -p orb-plugin` + `reaper.rs` + `corpus_golden` verdes; o `standalone-latest` continua a publicar. |

Gates (regra do repo, `AGENTS.md`): `cargo +nightly-2026-10-18 fmt --all --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test -p orb-plugin-single`,
`-p orb-plugin`, `-p rbs`, `-p orb-engine` (+ `corpus_golden`), `-p orb-ui`, e por
fim `cargo test --workspace`. **Nunca correr cargo em paralelo com outro job**
(1,5 CPU). Windows e macOS são os alvos da suíte (o público); o Linux do CI
tem de, pelo menos, compilar os crates e passar os testes que não precisam de
host (skip com mensagem quando o plugin de teste não está instalado, como os
testes com `ORB_CD_ISO`).

## 12. Riscos / perguntas abertas (`Decide` para o Elton)

1. **D1 — A fonte do Import.** O botão Import usa o `.rbs` já carregado no
   módulo; sem nenhum carregado, abre o seletor de ficheiro uma vez.
   Recomendação: é isto mesmo. Alternativa: o botão abrir sempre o seletor
   (mais cliques, contra o "um único clique" do pedido). **Pedir ao Elton
   antes da Fase 2.**
2. **D2 — O Master viaja no arrastar?** Recomendação deste plano: **não**
   (§7) — o Master pertence à mistura completa; o separado tem o seu. Se o
   Elton quiser copiar o Master do rack para o Master do separado no Import,
   o estado do módulo ganha um bloco "master" + pergunta no Import.
3. **D3 — O fluxo C são dois gestos.** O arrastar sozinho não configura o
   plugin da track (limite do VST3, §1). A alternativa mais próxima é o
   Import ler a pasta do último arrastar **sem** seletor de ficheiro (o
   clique fica, o seletor sai). E se o REAPER importar o `.rbse` solto como
   item estranho, o arrastar passa a levar só o `.mid` e o `.rbse` vai por
   um botão "Exportar estado do módulo". **Pedir ao Elton antes da Fase 3.**
4. **D4 — A forma do nome em ficheiros.** Proposta: `Reborn-338-303.vst3`
   etc. A renomeação deixou a forma por decidir ("Reborn-338"? "Reborn338"?).
   Confirmar antes da Fase 5 (o instalador grava os nomes).
5. **D5 — O sampler separado e as waves.** A persistência do estado do
   3-M4T1C no `.rbs` é um item aberto do T8. O sampler separado espera por
   esse trabalho, ou vai sem waves persistidas (só patterns/settings)?
6. **D6 — Um VSTi como plugin separado.** Só depois do host T10 (o plugin
   separado teria de hospedar o VSTi). Até lá, fora da suíte.
7. **D7 — Dois 303s na song, qual o módulo carrega?** Recomendação: o
   primeiro por defeito + seletor quando há mais de um (§4.2).
8. **D8 — O ficheiro de estado do módulo embute o `.rbm` ou referencia-o?**
   Recomendação: referência por SHA (§5.3). Embutir deixa o ficheiro
   autocontido mas com +2,6–9,4 MB por módulo.
   **Decidido pelo Elton (03/12/2026): carrega QUALQUER `.rbm` que ele
   escolher** — o seletor de mod aceita qualquer ficheiro `.rbm` válido
   por instrumento (não só os embutidos); o módulo referencia-o por INFO
   name + SHA-256 e resolve-o na pasta de mods do plugin, com fallback
   para o Standard + aviso visível se o ficheiro não estiver na máquina.
9. **Risco — o host importar o `.mid` tipo 1 de forma diferente.** O REAPER
   cria uma track por track MIDI ao soltar no arrange vazio; outros hosts
   podem importar tudo para uma track ou perguntar. O teste S-6 verifica o
   REAPER + um segundo host; se um host não criar as tracks, o fluxo A
   documenta-o como limitação desse host (o ficheiro continua válido).
10. **Risco — o arrastar multi-ficheiro por plataforma.** O `drag.rs` hoje
    arrasta um ficheiro. Estendê-lo a dois ficheiros é trabalho pequeno no
    Windows (`CF_HDROP` já é uma lista) e no X11 (duas URIs), maior no macOS
    (dois `NSDraggingItem`s) — e nenhum arrastar multi-ficheiro foi testado
    num host real. Testar cedo (Fase 3), não no fim.
11. **Risco — o `nice-plug` e um plugin por crate.** A Fase 0 prova se a
    feature-gating serve; se não servir, são 4 crates (mais código
    duplicado, o mesmo DSP). A decisão sai do spike.
12. **A assunção do original ignorar chunks.** Continua não provada; o teste
    no ReBirth 2.01 original é obrigatório antes do release (fallback `USRI`,
    ROADMAP §5.2). A suíte não cria chunks novos (reutiliza `RACK`/`RPLG`/
    `RFXD`), por isso não piora o risco.

## 13. Ordem do trabalho (passos numerados, com dependências)

**Pré-condição:** o trabalho "AGORA" do plano de interação + a setting de
pasta de mods no plugin (§5.3). Um commit por task do backlog (regra do
repo: To Do → Done no seu único commit; assunto `<area>: <what>` ≤ 72 chars).

1. **Fase 0 — spike** (`orb-plugin-single` com a feature `808` + `exports.rs`).
   Depende de: nada (só do plugin atual). **É dependência de:** tudo abaixo.
   Entrega: a decisão feature-gating-ou-4-crates com evidência + os `Decide`s
   D1/D4 respondidos (ou registados no backlog).
2. **Fase 1 — os 4 separados + o rack completo lado a lado.** Depende de:
   Fase 0. Entrega: os 5 bundles no REAPER, sem regressões.
3. **Fase 2 — carregar .rbs nos separados + Import de um clique.** Depende
   de: Fase 1 + o editor de pattern por plugin (plano de interação §4).
   Entrega: o Import desenha a trilha; o teste S-4 verde.
4. **Fase 3 — arrastar o instrumento do rack completo.** Depende de: Fase 2
   + o rack dedicado (plano de interação §5) + `RACK` v2. Entrega: o FX
   colado viaja e volta pelo Import.
5. **Fase 4 — o botão do MIDI completo.** Depende de: Fase 1 (o `clip.rs`
   multi-track não precisa do resto). Entrega: o `.mid` tipo 1 + o arrastar
   + o teste S-6.
6. **Fase 5 — o instalador único.** Depende de: Fases 1–4 (os bundles têm
   de existir). Entrega: NSIS + `.pkg` com os 5, `pluginval` por bundle.
7. **Fase 6 — .rbm de ponta a ponta.** Depende de: Fase 2 (a resolução por
   SHA vive no Import) + a setting de pasta de mods. Entrega: o fallback
   Standard + aviso em cada fluxo.
8. **Fase 7 — instrumentos futuros.** Depende de: o instrumento existir no
   rack. Entrega: +1 feature + 1 class ID + 1 entrada no instalador.
9. **Entrega.** `fmt` + clippy + `cargo test --workspace`; commit único por
   task; registrar em `memory/state.md` + ROADMAP (a seção T11 vira "feito",
   fase a fase); espelhar no Drive
   (`bash ~/workspace/tools/backup-drive/sync_drive.sh` — regra permanente).

## 14. O que NÃO fazer agora

- Criar tracks ou instanciar plugins a partir do plugin (impossível em VST3
  — ver §1; não prometer, não tentar por truques de host).
- VST2 (descontinuado; decisão fechada). AU / AAX / CLAP como formato da
  suíte (só VST3; o CLAP foi descartado 2026-11-22).
- Efeitos VST3 como inserts no rack (só instrumentos — é o T10 que decide
  isso, não a suíte).
- Um instalador Linux (AppImage continua só o standalone; os bundles Linux
  instalam-se por cópia manual, documentada).
- Embutir o `.rbm` no ficheiro de estado do módulo por defeito (referência
  por SHA; ver D8).
- Mudar DSP ou bit-exactness: o rack completo não muda por a suíte existir;
  o `corpus_golden` prova-o.
- Nomes de módulo editáveis; persistir o collapse (plano de interação §8.2).
- Editar à mão `layout.tsv` ou SVGs; quebrar a compilação do `orb-plugin`.

## 15. Fontes (verificado por leitura direta; nenhum cargo corrido)

- `docs/plugin.md` §§1–2, 4–6, 9, 12–13 — o lado plugin (nice-plug, 44,1
  kHz/64, estado com song+mod, note mode, drag-out do clip, per-device
  outputs); `docs/midi.md` §5 — o mapeamento de notas.
- `crates/orb-plugin/src/clip.rs` + `drag.rs` + `instance.rs`
  (`set_mod`, `SavedMod` com sha256, `load_song`) + `lib.rs` (NAME/VENDOR
  `Reborn 338`, `VST3_CLASS_ID`, `OUTPUT_NAMES`).
- `crates/rbm/src/lib.rs` (parse/pack/recrypt) + `assets/Standard.rbm` +
  `ORB_MOD_DIR` — o suporte a `.rbm`.
- `crates/rbs/src/lib.rs` (`RKIT`/`RACK` v1) + `crates/orb-engine/src/rack.rs`
  (Fase 0 do rack: `ModuleKind`, `KitSource`, `ModuleSpec`, `MAX_MODULES = 8`).
- `memory/vst3-plano.md` (T10: o host — o inverso da suíte; as fases 0–4, o
  `RPLG` v1 com o registro do plugin, o teto de 16 MiB) +
  `memory/rack-interaction-plano.md` §§3–5, 8–10 (slot genérico, editor de
  pattern por plugin, rack dedicado, persistência `RACK` v2 + `RPLG` +
  `RFXD`, testes, ordem) + `memory/t9-rack.md` + `memory/state.md` (as
  decisões 17:03/17:21/17:22, 18:01, 18:12, 18:14 rename Reason 338, 18:55
  a suíte vale para qualquer instrumento).
- `.github/workflows/release.yml` + `scripts/package-installer.sh` +
  `scripts/package-pkg.sh` (o instalador único que já existe: NSIS com o
  componente VST3 opcional, o `.pkg` macOS).
- ROADMAP.md §5.6 (instaladores T6) + §5.7 (host T10) + §6 Fase 7 (a ordem de
  execução — a T11 entra depois da Fase 5, em paralelo com a Fase 6).
