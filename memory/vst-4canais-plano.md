# Plano — plugin VST com 4 canais independentes + FX dedicado por canal

Data: 2026-12-05. Branch `vst-plugin-4-canais`, base `f2315ee` (main).
Ordem do Elton (05/12 01:08): converter o Reborn em plugin VST melhor e mais
funcional que a versão atual (`orb-plugin`), com as funções do ORB, QUATRO
CANAIS INDEPENDENTES ao abrir, cada canal com seus próprios efeitos, e o
sampler 3-M4T1C como 5º canal opcional.
Regra deste levantamento: só leitura; nenhum `cargo` rodado (a VM é
compartilhada com o agente que junta o clone da 303 no main).

Leitura base: `crates/orb-plugin/src/{instance,editor,params,core,routing,lib}.rs`;
`crates/orb-engine/src/studio/mod.rs`, `frame/mod.rs`, `rack.rs`;
`crates/orb-ui/src/{settings,rbsx}.rs` (+ faixa do mixer na UI);
`docs/plugin.md` §§5-6, 9, 12-13; `memory/orb-338x-features-plano.md` (parte 1)
e `memory/orb-338x-features-plano-parte2.md` (itens 6-10);
`memory/vst-plugin-suite-plano.md` §§0-3.

## 0. O que o plugin já é hoje (não re-derivar)

- Uma instância = o ReBirth inteiro: 2× 303, 808, 909, efeitos, mixer
  (`crates/orb-plugin/src/lib.rs`, `NAME="Reborn 338"`, VST3 class ID
  `EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6`). 119 parâmetros (`params.rs:79`),
  modos Latch/Gate/Note (`instance.rs`, `Mode`), Mix + 4 aux por device + 22
  drum outputs (`routing.rs`, `docs/plugin.md` §13).
- Estado `orb` JSON v1 (`docs/plugin.md` §5): `song`, `patterns`, `vintage`,
  `mod`, `editor_size`, `remote_*`, `mode`, `preview`, `routing`. Sem campo de
  GENERATE/LFO/solo/mute, sem settings do Studio, sem sampler.
- O editor é o painel `orb-ui` inteiro dentro da janela do host
  (`editor.rs`, `EditorApp::build`, `editor_app*`); cada abertura cria um
  `App` novo. Tudo que pousar no `App` aparece no plugin sem trabalho de
  plugin — e tudo que for só do plugin precisa de fio próprio aqui.
- O motor do plugin NÃO tem Studio: nenhum `Command::StudioSettings` sai de
  `orb-plugin` (o caminho existe no player, `orb-player/src/lib.rs:1044`,
  `Studio::new` + `replace_settings`). Consequência: rack dedicado, sampler e
  `drum_gain_db` existem no engine/standalone mas são inalcançáveis no plugin
  hoje.

## 1. O clone `orb-303-clone` — o que ele traz e o main ainda não tem

Worktree `~/workspace/src/Reborn-338-orb-303-clone`, só leitura.
Base comum `f2315ee`; diff `f2315ee..HEAD` (107 arquivos):

| Peça | Onde no clone | Estado no main (`f2315ee`) |
|---|---|---|
| Estado de UI do LFO | `orb-ui/src/model.rs`: `LFO_PARAMS`, `lfo_of`, `is_lfo_knob`, `lfo_knob_default`, `LfoShape`/`LfoMode`, `lfo_mode: [[LfoMode;5];2]`; `controller.rs`: ramos `lfoknob`/`lfomode` (metade esquerda = sync, direita = wave); `art.rs`: `knob_lfo`; assets `knob_lfo_*`, `lfo_mode_*.svg` | Ausente (grep `lfo` vazio em `model.rs`/`app.rs`/`link.rs` do main) |
| LEDs de step (16 por 303) | `model.rs`: `step_led(k,i)`; `controller.rs`: `stepled` escolhe o edit step (`choose_edit_step`); assets `stepled_off/on/play/sel.svg`, `led_8_*` | Ausente; main só tem o display `edit_step` + `playing_step303` |
| Waveform como duas imagens clicáveis | assets `switch_wave_0/1.svg` refeitos + layout da 303 refeito (`layout.tsv`, `orb-ui-art/src/layout.rs`) | O switch `wave` existe como controlador normal (`behavior.rs::switch_position`); não são duas imagens clicáveis |
| Preview da nota em pitch mode | Parcial: `pitch_mode` + flash da nota (`flash_until`, `model.rs:235-236,259-270`) já existem no main (task-153); o que falta — `Panel::audition`, tocar a nota com a música parada — NÃO está no clone (nada de `audition` no diff) | Falta `audition` (plano parte 1 §5: "falta só setar `audition`") |
| Gancho `App::generate_open` | `app.rs`: `pub generate_open: Option<usize>` + `pub fn toggle_generate(&mut self, synth: Option<usize>)` ("hook only — no menu is drawn in this branch") | Main tem o GENERATE completo: `pub(crate) generate_open` + `generate_list`, `scale_keys`, `op_sel/done`, `generated`, undo/redo, `rng` (`app.rs:243-258`) e o menu desenhado (`generate.rs`, `generate_ui`) |
| Coluna MIX | `model.rs`: `mix303_channel`, `mix303_target`, `chanled` (LED de atividade = mute, `ccompkey`); assets `bg_mix303.svg`, `mixc_*`, `mixlbl_*`, `solo_14x14_*`; `controller.rs`: `chanled`/`ccompkey` | Ausente; mixer vive na faixa do topo, 44 px por canal (`orb-ui-art/src/layout.rs:687`, `mixer()`: `mute`, `meter`, `pan`, `delay`, fader `level`, `dist`/`pcf`/`comp`) |
| Fonte Inter | Nada de novo: o clone não tem `fonts.rs`; os rótulos do painel já são Inter nos dois lados (`orb-ui-art/src/text.rs`, task-179) | Idem; o que falta é Inter no egui (item 5, fonte ORB, não clone) |

### Perigo do merge — ler antes de juntar

O clone, no `HEAD` dele, **não tem** `crates/orb-ui/src/{generate,rgen,rbsx,scale,random,rng}.rs`,
`crates/orb-ui/tests/rbsx.rs` nem `memory/orb-338x-features-plano*.md` —
o diff `f2315ee..HEAD` mostra esses arquivos como deletados. Um merge
simples apagaria o GENERATE e o `.rbsx` que acabaram de entrar no main
(`f2315ee`). O merge tem que manter a versão do main para esses caminhos
(estratégia `ours` por caminho, ou resolução manual arquivo a arquivo) e
só trazer a arte/layout/modelo/controller do clone. Verificar no merge que
`generate.rs`, `rgen.rs`, `rbsx.rs` e `tests/rbsx.rs` sobrevivem, e que
`App::generate_open` volta a ser o campo `pub(crate)` com o estado completo
(o gancho `pub` do clone é substituído pelo GENERATE real, não o contrário).

## 2. Itens — estado, mudança, aceite, dependência do clone

### (1) 4 canais + FX dedicado por canal

- **Estado atual.** Os 4 canais já existem numa instância (303-1, 303-2, 808,
  909; `frame/mod.rs:497`, `Devices.channels`, `params.rs:189-193` com
  `Target::Channel(c, k)`, k = 0 on / 1 level / 2 pan / 3 send / 4 dist).
  O FX dedicado por instrumento JÁ existe no engine: `DedicatedFxSettings`
  (PCF → Delay → Dist → Comp, `studio/dedicated.rs`), `DedicatedOwner::Fixed(n)`
  com `n < 4` (`dedicated.rs:210-215`), `Frame.dedicated` +
  `Frame::set_dedicated` (`frame/mod.rs:1064-1074,1250`), aplicado no bloco
  depois do device e antes do mix (`frame/mod.rs:1511-1517`), persistido no
  chunk `RFXD` e carregado no `Studio::Settings.dedicated`
  (`studio/mod.rs:77-83`). O que NÃO existe: fio até o plugin — nenhum
  parâmetro de FX dedicado em `params.rs` (PCF/Comp do mixer são globais de
  slot único: `Target::PcfId`/`CompId`), nenhum campo no `Doc`
  (`instance.rs:117`), nenhum `Command::StudioSettings` enviado, nenhuma UI
  de rack dedicado no editor do plugin (só no standalone, via
  `App::dedicated_fx`, `app.rs:180-192`).
- **O que muda.** (a) `Doc` + estado `orb` v2 (ou chaves novas no v1):
  `dedicated: [DedicatedFxSettings; 4]` (+ por módulo, depois); (b)
  `OrbParams::build`/`build_song` envia `Command::StudioSettings` com o
  `dedicated` (reutilizar `orb-player/src/lib.rs:1044`); (c) parâmetros do
  host para o dedicado — ou novos `Spec`s (ids novos, nunca reutilizar os do
  mixer) ou chaves de estado sem automação (decidir: o dedicado tem ~14
  valores por canal; como parâmetro explode o `COUNT`; como estado não
  automatiza — proposta: estado, como o `routing`); (d) UI: banda de FX
  dedicado por canal no editor (reutilizar a banda do standalone; a coluna
  MIX do clone já prevê os knobs de FX dedicado como defaults,
  `mix303_target`); (e) `docs/plugin.md` §5 (estado) + §3 (parâmetros, se
  houver).
- **Aceite.** Abrir o plugin novo, ligar o dedicado da 303-1 (ex.: PCF on),
  tocar: só a 303-1 muda de som; 303-2/808/909 byte-idênticas ao render sem
  dedicado. Fechar e reabrir o projeto: o dedicado volta igual.
  `cargo test -p orb-plugin` + corpus sem mudança.
- **Dependência do clone: PARCIAL.** O DSP e a persistência (`RFXD`) são
  independentes do clone. A UI (banda/coluna MIX por canal) depende do
  merge do clone — sem ele, a banda dedicada teria que ser desenhada na
  faixa do topo atual.

### (2) SOLO/MUTE por canal do mixer

- **Estado atual.** Não existe `solo` em lugar nenhum do main (grep vazio
  em `frame/mod.rs`, `model.rs`, `app.rs`). Só existe o enable do canal:
  msg 147 `{c, 0, v}` = mute do painel (`frame/mod.rs:827`,
  `MixerDevice::set_enabled`), parâmetro `Channel(c, 0)` (`params.rs:189`),
  toggle `mixerN.mute` na UI (`model.rs:493`). O `.rbsx` carrega as linhas
  só-ORB em `extra` verbatim (`rbsx.rs:48-52`, teste com `mixer2.solo=1` em
  `rbsx.rs:178`) — ou seja: abre e re-salva sem perder, mas não aplica.
  O desenho completo está no plano parte 2 §9 (ORB `model.rs`: `solo/mute:
  [bool;4]`, `apply_channels`, `lamps_loaded`; o LED verde `activity` É o
  mute; Shift+clique limpa todos).
- **O que muda.** (a) `Panel.solo/mute: [bool;4]` + `apply_channels` (resolve
  solo-vence-mute para um bit por canal e envia como `mixerN.mute`) +
  `lamps_loaded` (song sem linhas → mute = !canal toca), em
  `orb-ui/src/model.rs` (cópia do ORB, parte 2 §9.3 — nenhum DSP novo, o
  engine só vê o enable); (b) LED SOLO na faixa do topo
  (`orb-ui-art/src/layout.rs:687`, `mixer()`: ao lado do `mute`) — ou no
  cabeçalho da coluna MIX, se o clone já tiver pousado (decidir no merge,
  não duplicar o controle nos dois lugares); (c) persistência: linhas
  `mixer{n}.solo/mute` no `RGEN` v2 (`rgen.rs`) e aplicadas do `OGEN`
  (`rbsx.rs`, hoje só `extra`); (d) no plugin: o enable já é parâmetro, logo
  o SOLO pode viver só no `Panel` + estado — sem parâmetro novo; (e) SOLO/
  MUTE por som de bateria (`drum_solo/drum_mute`, `voice_mix.silent`) é
  outro porte: primeiro verificar se o Reborn tem o caminho `VoiceMix` até
  o engine (parte 2 §9.3: não confirmado) — fora deste item se não houver.
- **Aceite.** Solo na 303-1 → só ela toca (enables 1,0,0,0); tirar o solo →
  volta o mute lembrado; Shift+clique limpa todos os solos. Song antiga sem
  linhas abre com mute = !toca. Round-trip `RGEN` de `mix_solo/mix_mute`.
- **Dependência do clone: PARCIAL.** A lógica (`apply_channels`) e a
  persistência são independentes. A geometria final (LED no topo vs
  cabeçalho da coluna MIX) depende do merge — o clone já traz `solo_14x14_*`
  e a coluna MIX com `chanled`.

### (3) Volumes das baterias em músicas novas (808 +5 dB, 909 +3,2 dB, só novas)

- **Estado atual.** O mecanismo JÁ existe no Reborn, diferente do ORB:
  `Studio::Settings.drum_gain_db: [f64; 2]` (`studio/mod.rs:56`, default
  `[0.0; 2]` em `:87`, clamp ±12 dB no `sanitize`), aplicado com suavização
  em `Studio::trim_drum` (`studio/mod.rs:218-236`), chamado no bloco do
  frame (`frame/mod.rs:1553`). Mas NADA alimenta o campo (grep fora de
  `studio/mod.rs` vazio): toda song hoje toca com 0 dB. O ORB faz diferente
  (global `DRUM_GAINS=[1.79,1.44]`, `FORK_DRUM_GAIN`, ligado para TODAS as
  songs — a decisão "só novas" é do Elton para o Reborn, parte 2 §8.2/§8.4).
  No plugin o ganho é duplamente inalcançável: sem `StudioSettings`, sem
  flag.
- **O que muda.** (a) Flag por song `drum_gain=1`, persistida no `RGEN` v2
  (proposta parte 2 §8.4a: o `RGEN` passa a ser escrito sempre que a flag
  está on, mesmo sem GENERATE — documentar no cabeçalho do `rgen.rs`);
  `Song::empty` / File > New cria com flag on; song carregada sem a linha →
  off. (b) Na carga, `drum_gain_db=[5.0, 3.2]` vai no `StudioSettings`
  (`drum_gain_db` é dB, não linear: 1,79 ≈ +5,0 dB, 1,44 ≈ +3,2 dB —
  conferir no teste pela razão de amplitude); (c) no plugin, o mesmo via
  `Command::StudioSettings` no `build` (item 1b); (d) CLI `render --original`
  força off (não existe hoje; `compare` nunca liga).
- **Aceite.** Render da mesma song com flag on/off: canais 2/3 com razão de
  amplitude ≈ 1,79 / 1,44; canais 0/1 byte-idênticos. Song antiga (sem a
  linha) renderiza byte-idêntica ao `orb render` atual. `render --original`
  de song nova = som original.
- **Dependência do clone: INDEPENDENTE.** Nada de UI do clone; é engine +
  persistência + fio do plugin.

### (4) Carregar `.rbsx` no plugin

- **Estado atual.** No standalone, pronto no main `f2315ee`: `rbsx.rs`
  (`TAG="OGEN"`, `EXTENSION="rbsx"`, `is_rbsx`, `Ogen { version, extra }`,
  `decode`/`encode`/`split`/`attach`), `App::ogen` (`app.rs:259-263`),
  carga em `App::adopt_as` (GenState do `OGEN` vence o `RGEN`; `extra`
  verbatim), save `.rbsx` → `OGEN` e `rgen=None`, `.rbs`/`.rbse` → `RGEN`
  (`memory/state.md`, "Plano — .rbsx"). No plugin, NADA: nenhum
  `gen_state`/`ogen`/`rgen` em `orb-plugin` (grep vazio); `Doc.song`
  (`instance.rs:117`) guarda os bytes crus e `build_song` (`instance.rs:654`)
  / `build` (`instance.rs:519`) constroem o engine sem olhar o `OGEN` —
  um `.rbsx` aberto no plugin toca como `.rbs` (o chunk viaja nos bytes do
  estado, sem ser aplicado nem perdido, enquanto ninguém reescrever a song).
  O editor do plugin tem File > Open/New (`editor.rs`, `EditorEmbed`), sem
  filtro `.rbsx` nem Save.
- **O que muda.** (a) `OrbParams::load_song`/`build_song`: depois do parse,
  `rbsx::split` no `rbs::Song`, aplicar o `GenState` no `App` do editor
  (mesma chamada que o standalone usa) e guardar o `Ogen.extra` no `Doc`;
  (b) ao serializar o estado, se houve edição de GENERATE, re-anexar o
  `OGEN` (estado atual + `extra`) aos bytes de `Doc.song` — ou guardar
  `ogen_extra` como chave do estado `orb` (decidir na implementação; a
  chave é mais simples que reescrever bytes a cada save); (c) File > Open
  do editor aceita `.rbsx` (filtro do browser, como no standalone);
  (d) documentar em `docs/plugin.md` §5/§6 que o plugin lê `.rbsx` como o
  app (GENERATE aplicado; resto verbatim) e que salvar `.rbsx` → `.rbs`
  descarta os campos só-ORB, como no app.
- **Aceite.** Abrir no plugin um `.rbsx` do ORB com `baze1.scale=IONIAN` +
  `baze2.cutoff.lfo=90`: o menu GENERATE abre com essa escala; fechar e
  reabrir o projeto: a linha `baze2.cutoff.lfo=90` continua no arquivo
  (verbatim). Abrir `.rbs` antigo: comportamento idêntico a hoje.
- **Dependência do clone: INDEPENDENTE, mas com ordem.** O código (`rbsx.rs`,
  `rgen.rs`) já está no main; o risco é o merge do clone apagá-lo (§1,
  "Perigo do merge"). Fazer este item ANTES do merge, ou imediatamente
  depois conferindo que os arquivos sobreviveram.

### (5) Fonte Inter no editor do plugin

- **Estado atual.** Os TTFs existem (`assets/fonts/Inter-Medium.ttf`,
  `Inter-SemiBold.ttf`, `Inter-LICENSE.txt`, cf. parte 2 §7.2; os outlines
  do painel já são Inter nos dois lados, `orb-ui-art/src/text.rs`,
  task-179). O que falta: ninguém registra Inter no egui — não existe
  `crates/orb-ui/src/fonts.rs` e nenhum `set_fonts` (parte 2 §7.2). No
  plugin, pior: o editor usa o provedor de fontes do sistema
  (`editor.rs:426-428`, `SystemFontProvider`) atrás das fontes do egui, ou
  seja, menus/diálogos/GENERATE renderizam na fonte do sistema, não em
  Inter. O ORB tem o arquivo pronto para copiar: `fonts.rs` (30 linhas,
  `INTER = include_bytes!("../../../assets/fonts/Inter-Medium.ttf")`,
  `definitions()` com Inter em primeiro na família Proportional,
  `install(ctx)`), chamado uma vez em `main.rs:312`.
- **O que muda.** (a) Criar `crates/orb-ui/src/fonts.rs`, cópia quase
  verbatim do ORB (mesmo `include_bytes!`, mesmo caminho relativo);
  (b) chamar no plugin em `EditorApp::build` (`editor.rs`, junto ao
  `set_theme(Dark)`) — notar que o editor é egui-baseview, não eframe:
  decidir entre `ctx.set_fonts(definitions())` e manter o
  `SystemFontProvider` como fallback atrás de Inter; (c) a mesma chamada
  em `orb-ui/src/main.rs` e na entrada web (parte 2 §7.3 — fora do plugin,
  mas no mesmo commit se for trivial, ou tarefa separada); (d) NÃO duplicar
  TTFs nem registrar duas vezes (o binário carregaria os bytes duplicados).
- **Aceite.** Abrir o editor do plugin: menus, diálogos e o menu GENERATE
  em Inter Medium (conferência visual; não há teste automatizado de fonte
  no ORB). `cargo test` sem mudança (o `include_bytes!` falha em build se
  o caminho estiver errado — o build é o teste).
- **Dependência do clone: INDEPENDENTE.** O clone não traz `fonts.rs`; a
  fonte vem do ORB-338X, não do clone.

### (6) Settings unificados pattern/song

- **Estado atual.** Dois conjuntos, como o original: o Reborn NÃO tem
  `shared_modes` / `FORK_SHARED_MODES` / `set_fork_shared_modes` (grep
  vazio). `Engine::set_song_mode` (`frame/mod.rs:2235-2237`) só delega a
  `seq.set_song_mode`; cada dispositivo faz save/restore original —
  `MixerDevice::set_song_mode` (`frame/mod.rs:747-760`) salva `live →
  pattern` ao entrar e restaura ao sair. Hoje, ajustar um knob em pattern
  mode, entrar em song mode e sair PERDE o ajuste. O desenho do ORB está
  na parte 2 §10: static `FORK_SHARED_MODES` (default off), campo
  `Frame.shared_modes`, `Engine::set_song_mode` com os dois ramos (entrar:
  valores vivos do painel viram eventos em tick 0, exceto `ctrl < 2` em
  song arranjada e controladores automatizados; sair: cópias de pattern
  tomam os valores vivos primeiro), ligado em `main.rs`/`web.rs`, NÃO no
  CLI; testes em `frame/tests.rs:1788-1960`.
- **O que muda.** (a) Portar `FORK_SHARED_MODES` + `set_fork_shared_modes`
  + `Frame.shared_modes` + os dois ramos de `Engine::set_song_mode` para
  `frame/mod.rs` (verbatim do ORB, adaptando nomes; nada no `Panel`
  muda); (b) ligar no plugin: verificar onde o plugin cria o `Frame`
  (`OrbParams::build` → `Player`; o plugin é "app", logo provável sim —
  item aberto da parte 2 §10.4, confirmar na implementação) e no
  standalone/web; NÃO ligar no CLI; (c) atenção ao risco §10.5.1: entrar
  em song mode agora ESCREVE na song em memória (tick 0, `revision += 1`
  → `doc.modified`) — avaliar o guarda "só inserir quando o valor difere
  do tick 0 existente" e registrar a divergência do ORB se adotado;
  (d) testes portados de `frame/tests.rs:1788-1960` + regressão "song
  antiga aberta e salva sem entrar em song mode → bytes idênticos".
- **Aceite.** Com on: knob mexido em pattern mode toca em song mode e o
  que a song tinha fica em pattern mode; com off (default): comportamento
  original bit a bit, corpus EQUAL. No plugin: o mesmo, via editor.
- **Dependência do clone: INDEPENDENTE.** É só engine (+ uma linha por
  entrada). Nenhuma UI do clone.

### (7) GENERATE / LFO / LEDs / waveform / pitch preview no editor do plugin

- **Estado atual.** O editor do plugin é o mesmo `App` do standalone
  (`editor.rs`), logo tudo que pousar no `App` aparece no plugin.
  - GENERATE: PRONTO no main (`f2315ee`): menu RNDM, `generate.rs`,
    `rgen.rs`, chunk `RGEN`, `.rbsx` (§4). No plugin, falta só confirmar
    visualmente que o menu abre no editor (o `App` é o mesmo).
  - LFO: estado de UI no clone (§1), ausente no main. Falta ainda o
    runner: `App::lfo_run/lfo_step/lfo_arc` (ORB, plano parte 1 §2) — o
    diff do clone NÃO traz `lfo_run` em `app.rs`. Persistência LFO no
    `RGEN`/`OGEN`: já prevista (linhas `baze{n}.{param}.lfo/amount/sync/
    shape`; `rgen.rs` — confirmar se o encode já as escreve ou se falta,
    cf. parte 2 §6.4: "ainda falta no `rgen.rs` atual").
  - LEDs de step: no clone (§1), ausentes no main.
  - Waveform: duas imagens clicáveis no clone (§1); no main, switch
    normal.
  - Pitch preview: flash da nota existe no main (task-153); `audition`
    (tocar a nota com a música parada) falta em main E clone (parte 1 §5).
    O engine já tem o caminho: note mode toca o device com a song parada
    (`docs/plugin.md` §9, `Engine::live_note`); o `audition` do painel é
    só UI que dispara isso fora de pitch mode e vira rest em nota em pitch
    mode.
- **O que muda.** (a) Merge do clone (§1) traz LFO-UI, LEDs, waveform,
  coluna MIX; (b) portar do ORB o runner do LFO (`lfo_run`, `lfo_step`,
  `lfo_step_hidden`, `lfo_knob_moved`, arco no desenho do knob — parte 1
  §2) e o `Panel::audition` (parte 1 §5); (c) completar as linhas LFO no
  `rgen.rs` se faltarem; (d) nada específico de plugin — verificar no
  editor do plugin cada peça depois que pousar no `App` (o editor usa o
  mesmo `App`, mas o `PluginPort` filtra comandos: confirmar que
  `toggle_generate` / LFO / `audition` passam pelo `Port`, `editor.rs`,
  e não são "resto do transporte" descartado).
- **Aceite.** No editor do plugin (e no app): RNDM abre o GENERATE e gera;
  cada knob da 303 tem RATE/AMT que modulam de verdade; os 16 LEDs mostram
  o step tocando e o edit step, e o clique num LED escolhe o edit step;
  clicar nas duas imagens de waveform troca serra/quadrada; com a música
  parada, clicar numa tecla em pitch mode toca a nota (e fora de pitch
  mode dispara `audition`).
- **Dependência do clone: PARCIAL (a maior deste plano).** LEDs, waveform e
  o estado de UI do LFO dependem do merge. GENERATE e pitch-audition são
  independentes do clone (GENERATE já está no main; `audition` é porte
  direto do ORB). O runner do LFO também é independente do clone (vem do
  ORB), mas só faz sentido depois que os knobs existirem.

### (8) Sampler 3-M4T1C opcional (5º canal)

- **Estado atual.** O sampler existe no engine/standalone, não no plugin:
  `Studio.sampler` + `sampler_bus` (`studio/mod.rs:137-138`), 8 lanes,
  `Command::StudioSample` / `StudioAudition` no player
  (`orb-player/src/lib.rs:1119-1130`), mixer5 na UI do standalone
  (`app.rs:1302`, `model.rs:1367`, faixa do sampler em
  `orb-ui-art/src/layout.rs:687`). No plugin: zero — `params.rs` só tem 4
  canais (`Channel(c, k)`, `params.rs:189-193`, `COUNT=119`), `Doc` sem
  sampler, `routing.rs` sem bus de sampler (26 aux: 4 devices + 22 drum
  outputs), editor sem a fileira do sampler. E o rack modular já prevê o
  sampler como módulo (`rack.rs`, `ModuleKind::Sampler`), mas
  `build_modules` o ignora ("o engine holds a single `Studio`, so a second
  sampler has no home yet").
- **O que muda.** (a) Opt-in por instância: chave no estado `orb`
  (`sampler_enabled`, default off — o plugin que abre hoje continua com 4
  canais, sem mudança de som nem de estado); (b) com on: `build` envia
  `Command::StudioSettings` com `sampler_bus` + lanes, o editor mostra a
  fileira do sampler (reutilizar a do standalone) e o mixer5; (c) note mode
  do sampler: mapa lane i → nota MIDI 36+i (decisão do plano da suíte §3.2,
  a registrar em `docs/midi.md` §5 junto aos outros); clip MIDI do sampler
  pelo mesmo mapa (`clip.rs`); (d) saída de áudio: Mix (o sampler já cai
  no Mix via `Studio::route_sampler`) + decidir se ganha aux próprio
  (hoje `routing.rs` não o prevê — proposta: sem aux na v1, só Mix);
  (e) persistência das waves: item aberto do T8 — a persistência do estado
  do 3-M4T1C no `.rbs` é incerta (plano da suíte §4.2, `Decide` D5);
  até existir, o sampler no plugin carrega lanes/settings mas NÃO garante
  as waves — registrar o limite, não prometer.
- **Aceite.** Plugin novo com sampler off: idêntico a hoje (estado, som,
  aux). Com sampler on: lanes tocam no Mix, nota MIDI 36+i dispara a lane
  i em note mode, fechar/reabrir o projeto mantém lanes/settings (waves:
  conforme o limite registrado).
- **Dependência do clone: INDEPENDENTE.** Nada do clone é sampler; o fio
  (`StudioSettings`, fileira do standalone) já existe.

## 3. Ordem de implementação

**Atualização 05/12 07:40: merge do clone feito** (`8e77c6c`, main `0d7d8ea`): os
conflitos em `generate.rs`/`rgen.rs`/`state.md` foram resolvidos mantendo os
dois lados — `GenState` agora tem `drum_gain` + `lfo` + `solo`, e o
encode/decode cobre os três (verificado por grep). GENERATE unificado (um só
`generate_open`, um só `toggle_generate(Option<usize>)`, menu lê
`App::generate_open`); OGEN persiste LFO (rate/amount/sync/shape) + solo
dentro do `GenState`, sem chunk novo — o painel novo não escreve chunk.

1. **Merge do clone primeiro** — com a resolução do §1 (manter
   `generate/rgen/rbsx/scale/random/rng.rs`, `tests/rbsx.rs`). Sem ele, os
   itens 1-UI, 2-UI, 7-LEDs/waveform/LFO-UI ficam bloqueados ou terão que
   ser refeitos sobre a geometria nova.
2. **Em paralelo, sem esperar o merge:** (5) Inter, (3) drum gain, (6)
   settings unificados, (4) `.rbsx` no plugin, (8) sampler (fio +
   opt-in). Nenhum toca na geometria do clone.
3. **Depois do merge:** (7) runner do LFO + `audition`, (2) SOLO/MUTE
   (lógica + persistência; a geometria final decide-se no merge), (1)
   UI do FX dedicado por canal sobre a coluna MIX.
4. **Por último:** (1c) decisão parâmetro-vs-estado do dedicado, e o
   `Decide` D5 (waves do sampler) com o Elton, se o item 8 for além de
   lanes/settings.

## 4. Decisões que este plano NÃO toma (vão para `Decide:` / Elton)

- FX dedicado como parâmetro do host (automatizável, explode o `COUNT`) ou
  como chave de estado (como `routing`)? §(1).
- O `RGEN` v2 cresce para solo/mute/LFO/drum-gain, ou cada grupo ganha
  chunk próprio? O plano assume `RGEN` v2 (parte 2 §6.4/§8.4), a confirmar.
- SOLO/MUTE dos módulos do rack (Module 5): herdam o solo/mute do canal
  onde se plugam ou vão direto ao master? (parte 2 §9.3, em aberto.)
- Sampler sem waves persistidas vai ou espera o T8? (plano da suíte §4.2,
  `Decide` D5.)
- `render --original` e o guarda "só inserir tick 0 quando difere" (§6):
  confirmar divergência do ORB antes de implementar.

## 5. Atualizações pós-plano (Elton, 05/12 03:23–04:14) — incorporadas 05/12 07:40

### 5.1 Sampler rework — item (8) EM ESPERA (ordem do Elton 03:23, aprovada 03:25)
O 3-M4T1C vira uma bateria de samples com o motor da 909 (cada lane carrega
um sample); o sampler atual por slices é descartado; a adição de novas
máquinas (`rack.add`) será removida. **No VST, o canal do sampler fica em
espera até o rework cair no main** — nada do VST é construído em cima do
sampler antigo. Quando o rework cair, o item (8) passa a ser: o sampler NOVO
como 5º canal opcional (opt-in por instância, `sampler_enabled`, default
off), com o mapa lane i → nota MIDI 36+i e as waves carregadas por lane.

### 5.2 Especificação completa do VST3 (Elton, 05/12 03:52)
A suíte tem **5 plugins**: 4 separados (só TB-303, só TR-808, só TR-909, só o
NOVO sampler 3-M4T1C) + 1 rack completo. Os separados TAMBÉM trazem o rack
de efeitos dedicado daquela máquina. TODOS têm botão de jogar a faixa para
MIDI com as automações E as automações do rack de efeitos — mecanismo T11:
arrastar clip MIDI + `.rbse` da máquina + botão Importar; o botão de MIDI
completo gera `.mid` tipo 1; VST3 não cria faixas na DAW sozinho. Carregar
`.rbs`/`.rbse`/`.rbsx` num separado carrega SÓ aquela máquina (resto
ignorado e preservado byte a byte ao salvar, teste S-4); o rack completo
carrega a música inteira. **Sem conflito com o T11** — duas clarificações
registradas: (a) os separados levam o rack dedicado da máquina (ênfase da
especificação) ALÉM do Master do T11 §3; (b) as "automações do rack de
efeitos" viajam no `.rbse` (settings do dedicado) e o `.mid` leva as notas
— a própria especificação confirma o mecanismo T11.

### 5.3 Modelo de deploy do plugin (estudado no original pingw33n/OpenRB-338)
O plugin do original é o crate `orb-plugin` (cdylib + lib): nice-plug
0.4.2 (vst3 + editor) + nice-plug-egui 0.6.0 (wgpu); editor = painel do
`orb-ui` na janela do host; motor `orb-engine` + `orb-player`; estado JSON
com bytes em base64 + SHA-256 do mod; drag-out nativo (`src/drag.rs`,
task-203) — reaproveitar para o botão de MIDI. Bundle:
`cargo xtask bundle orb-plugin --release` → `target/bundled/OpenRB-338.vst3`.
Validação: `scripts/validate-plugin.sh` (pluginval 1.0.4 pinado, SHA-256
conferido; macOS + Linux x86_64 com xvfb; Windows à mão; job "plugin
validators" no CI). Release (`release.yml`): tag `v*` (`v<YYYY.MMDD.HHMM>`),
à mão ou PR com label `build-release`; um só build time
(`SOURCE_DATE_EPOCH`); 6 targets; artefatos `package-*`, `bin-*` (1 dia) e
`plugins-*` (1 dia); `.dmg` por arquitetura (só assinatura ad hoc) + `.pkg`
do plugin (instalador VST3, `scripts/package-pkg.sh`, preinstall remove o
bundle velho, instala em `/Library/Audio/Plug-Ins/VST3`); NSIS no Linux
(VST3 em `%COMMONPROGRAMFILES%\VST3`, sem assinatura); AppImage + smoke
test em container ubuntu:22.04 limpo; release cria DRAFT, nunca publica
sozinho; re-rodar substitui o draft; release publicada nunca é tocada.
Instalação: Linux `~/.vst3/` (ou `/usr/lib/vst3`); Windows pasta do `.exe`
(portátil, marcador `OpenRB-338.portable`) ou `%COMMONPROGRAMFILES%\VST3`;
macOS `~/Library/Audio/Plug-Ins/VST3/` (ou `/Library`). **Adaptação para a
suíte: o MESMO pipeline, com 5 bundles** (um por plugin). O `release.yml`
do Reborn continua esperando a suíte pronta — **NÃO disparar o release do
plugin antes**. O `pages.yml` do original amarra os links de download à tag
do release e falha em vez de publicar link morto — preservar isso.

### 5.4 MIDI nas máquinas separadas (Elton, 05/12 03:56)
Os 4 plugins isolados têm que ser compatíveis com MIDI: tocar as notas por
teclado MIDI ou pads (via o host/DAW, que roteia o teclado para a faixa do
plugin) e criar uma música do zero (as notas tocadas entram no pattern, ao
vivo e gravando). **MIDI Learn nos knobs**: qualquer knob pode ser mapeado
para um CC do host. Estado verificado: note mode EXISTE (o plugin já recebe
MIDI e CCs do host, `MidiCCs` em `lib.rs:187`); gravar ao vivo (nota tocada
→ pattern) NÃO existe (trabalho novo, depende do editor de pattern por
plugin, Módulo 5 Passo 6); MIDI Learn NÃO existe (trabalho novo — camada de
mapear CC do host para qualquer knob). **Divisão**: no plugin o MIDI chega
pelo host; detecção direta de teclados/dispositivos plugados é do app
standalone (frente MIDI R1, milestone m-7) — não prometer detecção direta
dentro do plugin.

### 5.5 Mapeamento MIDI adaptativo (Elton, 05/12 04:00) — vale nos plugins
O mapeamento é ADAPTATIVO por máquina: na 303 as teclas mapeiam para as
funções de teclas (notas/pitch); na 808 e na 909 as teclas acionam as
batidas (cada tecla dispara um som de bateria). E é inteligente: se o
usuário mapear algumas teclas, o sistema completa as demais sozinho, sem
mapear tecla por tecla. Base já existe — Standard Mapping (`docs/midi.md`
§5): 303 pitch = nota (36 = C); bateria em notas GM. O novo é o
completamento inteligente. O resto (MIDI sync master/slave e leitura nativa
de teclados plugados) é do app standalone, frente MIDI R1 — não desta
frente; só a divisão fica registrada.

### 5.6 Sequência final (Elton, 05/12 04:04, atualizada 04:14)
**Clone/sampler + MIDI (em paralelo) → VST3 → versão DJ.** A construção
final do VST3 espera o clone da 808/909, o rework do sampler E a frente MIDI
caírem no main. Depois disso, revisar o plano de implantação
(`memory/plano-deploy-revisado.md` + `memory/vst-plugin-suite-plano.md`)
antes de finalizar. A frente MIDI roda em paralelo com clone/sampler porque
não depende das skins e do layout.

### 5.7 Versão DJ — PRÓXIMA FASE, NÃO INICIAR (Elton, 05/12 03:56)
Só começa depois que o VST3 estiver terminado: uma versão para tocar ao
vivo no motor do Traktor (sincronia + áudio com o Traktor, carregar um 303
e tocar/mixar ao vivo), com os knobs mapeáveis por MIDI também. Nada dela é
implementado nesta frente; só fica registrada aqui como próxima fase.
