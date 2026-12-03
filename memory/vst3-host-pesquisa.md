# Pesquisa: hospedagem VST3 no Reborn 338 (OpenRB-338)

Data: 2026-12-03. Só pesquisa — nada foi alterado no código.
Produto: **Reborn 338** (nome de exibição; nomes técnicos internos não mudam:
repo `OpenRB-338`, crates `orb-*`, binário `orb`, `.rbs`/`.rbse`).

Objetivo: o lado **HOST** — o Reborn 338 carregar instrumentos VST3 de
terceiros (`.vst3`) como módulos do rack, com o editor do plugin embutido
no slot, MIDI entrando (do nosso pattern editor) e áudio saindo para o
canal do módulo. O lado plugin já existe (`crates/orb-plugin`, VST3 com
nice-plug); o que falta é o inverso dele.

## 0. Recomendação final (leia isto primeiro)

**Use o crate `vst3-host` 0.11.2 (MIT) como base do host, dentro de um
crate novo `orb-vst3-host`.** Ele já faz quase tudo o que precisamos —
descobrir, carregar, processar áudio, MIDI, parâmetros, salvar/restaurar
estado e isolar crashes em processo separado — com API segura em Rust,
sem `unsafe` nosso, e é construído sobre o crate `vst3` 0.3.0, que já
está na nossa árvore (dependência de teste do `orb-plugin`).

Ressalva: o editor embutido (`EmbeddedEditor`, egui) dele só foi
verificado em tempo de execução no macOS; no Windows e no Linux o código
compila mas não foi testado abrindo editor. Como nosso público é Windows
e macOS, a Fase 2 (editor embutido) precisa de teste próprio no Windows
com plugins reais — ou, se o `vst3-host` travar nisso, cair para o plano B.

**Plano B (controle total):** escrever o host na mão sobre o crate
`vst3` 0.3.0 (bindings já gerados, MIT OR Apache-2.0, sem SDK), seguindo
o código do `vibez` e do `sonix` e o plano do `DAW-Fontelle` como
referência. Dá mais trabalho e mais `unsafe`, mas o editor embutido fica
sob nosso controle usando `baseview` + `raw-window-handle`, que já estão
na árvore (o `orb-plugin` já os usa).

**Não usar:** `vst3-sys` (GPLv3, bindings crus, o `DAW-Fontelle`
desaconselha), `nih-plug` (só faz plugin, não hospeda), `clack-host`
(só CLAP, não VST3), JUCE/C++ (pesado, outra linguagem, e o repo é
Rust; só como referência de leitura).

## 1. O que já existe no nosso projeto (o ponto de partida)

- **Lado plugin pronto:** `crates/orb-plugin` — nice-plug 0.4.2 (fork
  do nih-plug) com feature `vst3`, bindings do crate `vst3` 0.3.0,
  editor em nice-plug-egui 0.6.0 + egui-baseview 0.9 + wgpu 30
  (`docs/plugin.md` §1). O plugin é o Reborn 338 inteiro como
  instrumento VST3 (303s, 808, 909, efeitos, mixer).
- **Um mini-host já existe nos testes:** `crates/orb-plugin/tests/exports.rs`
  carrega a biblioteca compilada com `libloading`, lê a factory VST3
  pelo crate `vst3` e toca uma nota pela API C do VST3. É a prova de
  que a nossa árvore já sabe carregar um `.vst3` e falar com ele — o
  host novo é esse código crescido, não um começo do zero.
- **MIDI pronto para reaproveitar:** `crates/orb-player/src/midi.rs`
  (parser + Standard Mapping) e o mapeamento de notas do plugin
  (`docs/midi.md` §5, `docs/plugin.md` §9): 303 pitch = nota (36 = C),
  accent = velocity ≥ 100, bateria em notas GM (36 BD, 38 SD, 42 CH…).
  E `crates/orb-plugin/src/clip.rs` já converte pattern em notas MIDI
  (o drag-out) — a mesma conversão serve para alimentar um VSTi
  terceiro com as notas do nosso pattern editor.
- **Janela/editor já no tree:** `raw-window-handle` 0.6.2 e `baseview`
  (via egui-baseview) já são dependências do `orb-plugin`; o `drag.rs`
  do plugin já lida com handle de janela por plataforma. É o que o
  editor embutido do VSTi vai usar.
- **Motor em 44,1 kHz, blocos de 64 frames** (`docs/plugin.md` §4):
  o host vai rodar o VSTi a 44,1 kHz em blocos de 64, igual às
  chamadas do `orb-player` — sem resample (o `orb-plugin` já tem
  resampler para o caso inverso, `src/resample.rs`).
- **Decisões já tomadas:** VST2 fora do escopo; CLAP descartado
  (2026-11-22); formato VST3 apenas.

## 2. Como funciona a hospedagem VST3 (o fluxo, sem atalho)

VST3 é COM: toda interface deriva de `FUnknown` (`addRef`/`release`,
`queryInterface` com um IID). Um `.vst3` é uma pasta (no Linux
`Contents/x86_64-linux/<nome>.so`, no Windows `.vst3`/DLL, no macOS
bundle) que exporta `GetPluginFactory`. A partir daí:

1. **Factory** (`IPluginFactory`): lista as classes (`getClassInfo`).
   Um instrumento é uma classe `kVstAudioEffectClass`. Desde o SDK
   3.7.9 existe `Contents/moduleinfo.json` com as classes sem carregar
   a biblioteca — é o que permite escanear sem executar código.
2. **Componente + controlador (quase sempre dois objetos):**
   `IComponent` + `IAudioProcessor` é o DSP; `IEditController` são os
   parâmetros, o estado da UI e o editor. Plugins de um componente só
   (DPF, Surge) expõem o controlador no próprio componente; plugins
   JUCE (Vital, ZL e a maioria dos comerciais) têm processador e
   controlador como classes separadas — o host precisa de
   `IComponent::getControllerClassId`, criar o controlador pela
   factory, inicializar os dois e ligá-los por `IConnectionPoint`
   (senão o editor não abre e os parâmetros não sincronizam; foi o
   bug #14 do `vibez`).
3. **Host do lado do plugin:** o host implementa `IHostApplication`
   (nome + fábrica de `IAttributeList`/`IMessage`),
   `IComponentHandler` (edições de parâmetro vindas do editor:
   begin/perform/end; `restartComponent` quando muda latência ou bus),
   `IPlugFrame` (o editor pedindo para redimensionar) e fornece
   `IParamValueQueue`/`IParameterChanges` (automação por bloco) e
   `IEventList` (notas).
4. **Ativação:** `initialize(host)`, `setupProcessing` (taxa, tamanho
   de bloco, modo), `setBusArrangements` (mono/estéreo), `setActive`,
   `setProcessing(true)`. Estado: `IComponent::setState` /
   `getState` com um `IBStream` do host (o blob do preset).
5. **Processo:** por bloco, o host monta `ProcessData` — `AudioBusBuffers`
   (ponteiros de float por canal), `inputEvents` (a `IEventList` com
   `NoteOn`/`NoteOff` e o `sampleOffset` de cada um), `inputParamChanges`
   e `processContext` (tempo, compasso, tocando/parado) — e chama
   `IAudioProcessor::process`. Latência: `getLatencySamples`, o host
   compensa.
6. **Editor embutido:** `IEditController::createView` devolve um
   `IPlugView`; o host chama `attached(parent, type)` com o handle da
   janela nativa — `HWND` no Windows, `NSView` no macOS, janela X11
   no Linux (`IPlugView::isPlatformTypeSupported`) — e `onSize`/
   `getSize` para o tamanho. O editor vive na thread de UI do host;
   o DSP, na thread de áudio. Nunca alocar nem travar na thread de
   áudio.
7. **Scan seguro:** carregar um plugin desconhecido pode derrubar o
   processo. As DAWs sérias escaneiam fora do processo (Ardour tem o
   `ardour-vst3-scanner`; o `vst3-host` tem o `vst3-host-probe`) e
   guardam os metadados em cache.

Licença do SDK: o VST3 SDK 3.8.0 (31/10/2025) é **MIT** — não há mais
barreira para hospedar VST3 em projeto aberto.

## 3. DAWs e hosts open source no GitHub — o que aproveitar de cada um

### 3.1 O SDK e o exemplo oficial (primeira leitura)

- **Steinberg VST3 SDK** — https://github.com/steinbergmedia/vst3sdk/
  (MIT). `samples/vst-hosting/audiohost` (host mínimo com JACK:
  `VST3::Hosting::Module::create()`, carregar, processar) e o
  `HostEditor` (abrir a UI de um plugin). A biblioteca `sdk_hosting`
  (`VST3::Hosting`) é o atalho em C++ para quem não quer escrever COM
  na mão. Para nós: referência do fluxo correto, não código para copiar
  (é C++).

### 3.2 Ardour — o host de referência em C++

- **Ardour** — https://github.com/Ardour/ardour (GPL).
  `libs/ardour/vst3_plugin.cc` + `ardour/vst3_plugin.h`:
  `VST3Plugin` com a ponte `VST3PI`, que implementa
  `IComponentHandler`, `IUnitHandler` e `IPlugFrame`; fila de
  parâmetros thread-safe consumida no `process()`; mapeamento de buses
  para o `BufferSet` interno. `libs/ardour/vst3_scan.cc` e o binário
  `ardour-vst3-scanner`: scan fora do processo. `libs/vst3/` é uma
  versão enxuta do SDK da Steinberg dentro da árvore.
  Aproveitar: o desenho da ponte host (o que o `IComponentHandler`
  precisa fazer), a fila de parâmetros e o scan externo.

### 3.3 Qtractor — host VST3 escrito à mão, pequeno e legível

- **Qtractor** — https://github.com/rncbc/qtractor (GPL-2.0+),
  `src/qtractorVst3Plugin.cpp`. Implementa `IHostApplication` na mão
  (`qtractorVst3PluginHost`), `IPlugInterfaceSupport`, e embute o
  editor via XCB no Linux (`CONFIG_VST3_XCB`). O SDK vai como
  submódulo da árvore. Só Linux.
  Aproveitar: é o menor host VST3 completo em C++ para ler — o
  `IHostApplication` mínimo e o embedding do editor no Linux.

### 3.4 Zrythm — de JUCE para host nativo (o caminho que vamos trilhar)

- **Zrythm** — https://github.com/zrythm/zrythm (GPL).
  v2.0.0-alpha.1 hospedava VST3 via JUCE (`src/plugins/juce_plugin.h`,
  `JucePlugin`); a v2.0.0-alpha.3 **trocou por hospedagem VST3 nativa**,
  com janelas de editor embutidas redimensionáveis (faixa de
  cabeçalho, bypass, comparação A/B de estado), seletor de preset com
  tracking de programa, transporte do host (play, tempo, compasso,
  posição) entregue aos plugins, e correções para plugins de
  componente duplo. O Carla como backend foi removido.
  Aproveitar: é a prova de que dá para sair do JUCE para um host
  nativo, e a lista de problemas que aparecem nessa troca
  (componente duplo, parâmetros que não chegam ao modelo do host,
  transporte). Ler o changelog da alpha.3 antes de escrever código.

### 3.5 Carla — o host modular (JUCE por baixo)

- **Carla** — https://github.com/falkTX/Carla (GPLv2).
  Host completo (LADSPA, DSSI, LV2, VST2, VST3, AU, CLAP, SF2/SFZ),
  com o VST3 apoiado no suporte de host VST3 do JUCE (desde o JUCE 6).
  Backend separado do frontend (o backend é usado por LMMS e Zrythm
  antigo). `source/backend/plugin` normaliza cada formato num modelo
  interno único — o mesmo desenho que o nosso módulo do rack precisa
  (um `HostedPlugin` genérico por cima do VST3).
  Aproveitar: o modelo de normalização entre formatos e o patchbay.

### 3.6 BespokeSynth — modular, parecido com o nosso rack

- **BespokeSynth** — https://github.com/BespokeSynth/BespokeSynth
  (GPL-3.0). Sintetizador modular com 190+ módulos que se ligam
  (como o nosso rack), hospeda VST/VST3/LV2/CLAP via JUCE.
  Aproveitar: a ideia de módulo-hospedeiro na UI — o VSTi como mais
  um módulo ligável, não um caso especial.

### 3.7 DAWs em Rust com host VST3 próprio (os mais próximos de nós)

- **vibez** — https://github.com/alexanderwanyoike/vibez (Rust).
  DAW em Rust com `crates/vibez-plugin-host/src/vst3_host/`: VST3
  escrito à mão sobre o crate `vst3` (IIDs escritos à mão, com testes
  que os comparam byte a byte com as constantes do SDK — lição do bug
  real deles: um byte errado no IID de `IAudioProcessor`, `0x3F` em
  vez de `0x3D`, e nenhum plugin carregava). Documenta também o
  controlador de componente duplo (JUCE) e a GUI por `Vst3GuiHandle`.
  Aproveitar: é o código Rust mais próximo do que vamos escrever —
  ler `vst3_host/instance.rs` e `gui.rs` antes de começar.
- **sonix** — https://github.com/alexwest1981/sonix (Rust).
  DAW em Rust (`PLUGINS.md`): ABI VST3 mínima escrita à mão (sem
  SDK), carregar, inspecionar, processar áudio, estado e PDC
  (compensação de latência), GUI do plugin numa janela X11 própria e
  sandbox fora do processo com restart automático (memória
  compartilhada + áudio por cima). Linux.
  Aproveitar: o desenho do sandbox fora do processo e o PDC.
- **DAW-Fontelle** — https://github.com/fopull-llc/daw-fontelle,
  `docs/vst-plan.md`. Não é código pronto, é um plano de hospedagem
  VST3 em Rust — e é o melhor documento de desenho encontrado:
  scan por `moduleinfo.json`, binding a usar é o crate `vst3` 0.3
  (coupler-rs, MIT OR Apache-2.0), **não** `vst3-sys` (GPLv3),
  host provê `IHostApplication`/`IComponentHandler`/`IPlugFrame`/
  `IParamValueQueue`/`IEventList`/`IBStream`, e o mapeamento para o
  `HostedPlugin` genérico que já existe para CLAP/LV2.
  Aproveitar: ler o `vst-plan.md` inteiro — é o roteiro.
- **RS VST Host (Joel Löf)** — https://joellof.com/blog/building-a-vst-host-in-rust/
  Host VST3 em Rust com `cpal` (áudio), `midir` (MIDI), `egui` (GUI)
  e bindings `vst3-rs` (coupler-rs). Plugins num grafo de roteamento
  (DAG com ordenação topológica e detecção de ciclo), compensação de
  latência com delay lines, e isolamento de crash: por padrão um
  signal handler recupera o host; opcionalmente cada plugin roda num
  processo filho (áudio por memória compartilhada POSIX, controle por
  Unix socket), e a GUI também roda separada com supervisor. 1.414
  testes (109 sob Miri, 564 sob AddressSanitizer).
  Aproveitar: o desenho de isolamento de crash e o grafo de roteamento
  — o nosso rack (módulo → rack dedicado → Master) é um DAG igual.

### 3.8 Outros

- **JUCE** — o caminho em C++: `AudioPluginHost` (exemplo oficial) e
  `VST3PluginFormat`. É o que Carla, BespokeSynth e o Zrythm antigo
  usam. Para nós, só referência: trocar Rust por C++ no host não
  vale a pena.
- **vst-audio** (PyPI, biblioteca Rust): hospeda VST2/VST3 em processos
  trabalhadores separados; sem MIDI, sem editor embutido ainda.
  Referência para isolamento por processo, não para usar.

## 4. Crates Rust para hospedar VST3 — comparativo

| Crate | Versão | Licença | Host VST3? | Editor embutido? | Estado |
|---|---|---|---|---|---|
| **`vst3-host`** | 0.11.2 | MIT | Sim, API segura completa: descobrir, carregar, áudio (`play` e `play_realtime` sem trava), parâmetros, MIDI (+MPE), estado, isolamento de crash em processo filho (`vst3-host-probe`) | Sim (`EmbeddedEditor`, egui) — verificado no macOS; Windows/Linux compilam, sem teste de execução | **Recomendado** |
| **`vst3`** (coupler-rs / RustAudio) | 0.3.0 | MIT OR Apache-2.0 | Bindings de baixo nível (COM) para os dois lados; o host implementa `IHostApplication` etc. por cima | Não (só as interfaces) | **Já está na árvore** (dev-dep do `orb-plugin`); base do plano B |
| **`mkaudiolibrary`** | 2.1.0 | GPL-3.0 / comercial | Sim (`host` module: `scan_vst3`, `load`, trait `HostedPlugin`; VST3 + AUv2; vtables escritas à mão, sem SDK) | Via `mkapk` | Pronto, mas é uma biblioteca gigante de DSP; o host é só um módulo dela; GUI por outro projeto |
| **`Rack`** | 0.4.8 | ? | Sim (VST3, CLAP, AU, LV2) | Não (VST3 sem GUI ainda) | Experimental: VST3 testado no macOS, sem teste no Windows/Linux, sem CI |
| `vst3-sys` | — | GPLv3 | Bindings crus | Não | Evitar (o DAW-Fontelle desaconselha; o `vst3` 0.3 cobre) |
| `clack-host` | — | — | Não (só CLAP) | — | Fora (CLAP descartado) |
| `nih-plug` / `nice-plug` | 0.4.2 | ISC | Não (só faz plugin) | — | Já usamos no lado plugin |

Detalhe do **`vst3-host`** (verificado em docs.rs/crates.io): sem SDK
para compilar (o `vst3` 0.3 traz bindings pré-gerados); `discover_plugins`
lê metadados sem carregar DSP; `discover_plugins_safe` faz isso num
processo filho descartável; `process_audio` offline com
`AudioBuffers`; `save_state`/`load_state`; `Error::PluginCrashed` +
`Plugin::recover()`. Limitações declaradas: o caminho `play` padrão
trava na callback (usar `play_realtime`); `ProgramChange` sem suporte;
Windows/Linux com build e teste em CI mas sem execução interativa.

Detalhe do **`vst3` 0.3.0**: bindings gerados do SDK; dá as interfaces
dos dois lados e a maquinaria COM (`ComPtr`, `ComWrapper`) para
implementar as interfaces do host em Rust. É o que o `vst3-host` usa
por baixo — e o que o `orb-plugin` já usa para o lado plugin.

## 5. Plano de implementação no nosso projeto

### 5.1 Onde entra

Novo crate **`orb-vst3-host`** no workspace (não dentro do
`orb-plugin`, que é o lado plugin, e não no `orb-engine`, que é DSP
puro). Ele depende de `vst3-host` (Fase 0–1) e expõe um `HostedVsti`
genérico: carregar, listar parâmetros, enviar MIDI, processar um bloco
de 64 frames a 44,1 kHz, salvar/restaurar estado. O módulo VSTi do
rack (engine/UI) usa esse crate; o áudio sai dele para o canal do
módulo, como qualquer outro instrumento.

### 5.2 Fases

**Fase 0 — Provar o host fora do app (1 crate, 1 teste).**
Adicionar `orb-vst3-host` com `vst3-host` 0.11, scan de pastas padrão
de VST3 por plataforma, carregar um instrumento de teste (Dexed, de
graça, ou o Surge XT — ambos open source), tocar uma nota MIDI e
renderizar 1 s offline, comparar com o `vst3-host` de referência.
Critério: o teste passa no Windows e no macOS (o Linux do CI, pelo
menos compila). Nada de UI ainda.

**Fase 1 — Módulo VSTi no rack (o mínimo que toca).**
Slot genérico de módulo com MIDI in + áudio out (a base já decidida).
Botão direito → Adicionar → VSTi → escolher o `.vst3` (scan + lista).
O pattern editor do módulo gera notas (reusar a conversão de
`clip.rs`: nota = pitch, velocity = accent/nível); o host monta a
`IEventList` com `sampleOffset` por bloco de 64 e chama `process`;
o áudio estéreo do plugin vai para o canal do módulo → rack de
efeitos dedicado (se houver) → rack Master → exportação. Recolher o
módulo na barra (só cabeçalho + nível). Sem editor do plugin ainda:
parâmetros numa lista genérica do host (nome + slider 0..1).
Critério: um VSTi toca a partir do pattern editor e o som sai na
exportação; sem VSTi, nada muda no som antigo.

**Fase 2 — Editor embutido no slot.**
`IPlugView::attached` com o handle nativo da janela do slot:
`raw-window-handle` 0.6.2 já está no tree. Windows = `HWND`,
macOS = `NSView`, Linux = X11. Tamanho: `getSize` do plugin define
largura/altura iniciais do slot (com limite e rolagem quando passar
do rack); `IPlugFrame::resizeView` quando o plugin pedir para mudar.
Testar no Windows e no macOS com plugins JUCE (componente duplo) e
de componente único — os dois casos. Se o `vst3-host` não abrir o
editor no Windows, cair para o plano B só nessa parte (implementar
o `IPlugView` na mão sobre o `vst3` 0.3.0 + `baseview`).
Critério: abrir/fechar o editor de 3 plugins reais sem travar; o
slot acompanha o tamanho do editor.

**Fase 3 — Persistência no `.rbse`.**
No chunk RACK/RKIT, por instância VSTi: caminho do `.vst3`, class ID,
e o blob de estado (`IComponent::getState` / `setState`) em base64.
Ao abrir: reinstanciar, `setState`, pronto. Sem o plugin instalado,
o módulo abre vazio com a mensagem "plugin não encontrado" e o resto
da música toca normal. Critério: salvar, fechar, abrir — o VSTi
volta com o mesmo som e os mesmos parâmetros.

**Fase 4 — Automação e latência.**
Parâmetros do VSTi como automação por bloco (`IParameterChanges`,
sample-accurate); latência do plugin (`getLatencySamples`) entrando
na compensação do grafo; presets do plugin (programas via `IUnitInfo`).
Critério: automação de um parâmetro renderiza igual em dois runs.

**Depois (fora deste plano):** sandbox fora do processo por padrão
(o `vst3-host` já tem `process-isolation`; ligar depois que a Fase 1
estiver estável), scan em processo separado com cache (como o
Ardour), e VST2 — fora do escopo, por decisão.

### 5.3 Armadilhas conhecidas (não cair nelas)

- **IID errado = nada carrega.** Os IIDs são 16 bytes; um byte
  errado e o plugin recusa `queryInterface` (bug real do `vibez`,
  `IAudioProcessor` terminado em `0x3F` em vez de `0x3D`). Teste:
  comparar os IIDs com as constantes do crate `vst3`.
- **Componente duplo (JUCE).** Não assumir que o controlador está
  no componente: resolver por `getControllerClassId` + factory +
  `IConnectionPoint`, como o `vibez` e o Zrythm fazem.
- **Editor é UI, DSP é áudio.** Nada de alocação ou trava no
  `process`; parâmetros da UI vão por fila e entram no próximo bloco
  (o `orb-plugin` já faz assim com o `orb-player`).
- **Plugin de terceiro pode travar.** Scan sempre fora do processo;
  processo separado para o DSP só depois, com `recover()`.
- **Tamanho do editor muda.** Implementar `IPlugFrame` desde o
  começo, ou o slot fica com o tamanho errado.

## 6. Links (todos verificados nesta pesquisa)

- SDK oficial: https://github.com/steinbergmedia/vst3sdk/
- `vst3-host` (crates.io): https://crates.io/crates/vst3-host
- `vst3-host` (docs.rs): https://docs.rs/crate/vst3-host/latest
- `vst3` (coupler-rs): https://deepwiki.com/coupler-rs/vst3-rs
- RS VST Host (blog): https://joellof.com/blog/building-a-vst-host-in-rust/
- Ardour: https://github.com/Ardour/ardour
- Qtractor: https://github.com/rncbc/qtractor
- Zrythm: https://github.com/zrythm/zrythm
- Carla: https://github.com/falkTX/Carla
- BespokeSynth: https://github.com/BespokeSynth/BespokeSynth
- vibez: https://github.com/alexanderwanyoike/vibez
- sonix: https://github.com/alexwest1981/sonix
- DAW-Fontelle, `docs/vst-plan.md`: https://github.com/fopull-llc/daw-fontelle/blob/HEAD/docs/vst-plan.md
- mkaudiolibrary: https://github.com/mkaudio-company/mkaudiolibrary
- Rack: https://lib.rs/crates/rack
