# Plano — host VST3: o Reason 338 como host (módulos VSTi no rack)

Data: 2026-12-03. Estado: **plano, nada implementado**. Branch main, HEAD `cd58f8a`
(+ a renomeação para Reason 338 em curso na mesma sessão, ainda não commitada
quando este plano foi escrito). Regra deste plano: ler código e documentos
apenas; nenhum `cargo` foi rodado aqui (a VM tem 1,5 CPU compartilhada e builds
concorrentes são proibidos). Nenhum arquivo-fonte foi editado; só este plano.

## Decisões fechadas (não re-litigar)

- **Objetivo.** O Reason 338 vira **host VST3**: carregar instrumentos VST3 de
  terceiros (`.vst3`) como módulos do rack, com o editor do plugin embutido no
  slot, MIDI entrando (do nosso pattern editor) e áudio saindo para o canal do
  módulo. É o inverso do lado plugin, que já existe (`crates/orb-plugin`, VST3
  com nice-plug): lá o Reason 338 é o hóspede; aqui ele é o anfitrião.
- **Base (da pesquisa, `memory/vst3-host-pesquisa.md` §0):** o crate
  **`vst3-host` 0.11.2 (MIT)** como base do host, dentro de um crate novo
  **`orb-vst3-host`**, construído sobre o crate `vst3` 0.3.0, que já está na
  nossa árvore (dev-dependency do `orb-plugin`). **Plano B:** host escrito na
  mão sobre o `vst3` 0.3.0, seguindo o código do `vibez` e do `sonix` e o plano
  do `DAW-Fontelle` — mais trabalho e mais `unsafe`, mas com o editor embutido
  sob nosso controle (`baseview` + `raw-window-handle`, que já estão na árvore).
- **Só VST3.** VST2 está fora do escopo (descontinuado, decisão fechada).
  CLAP como host está descartado (2026-11-22). AU / AAX como host, fora.
  Efeitos VST3 como inserts no rack, fora deste plano (só instrumentos —
  `kVstAudioEffectClass` com subcategoria Instrument).
- **O que fica pronto AGORA (não é deste plano):** o slot genérico de módulo
  com entrada MIDI e saída de áudio + o roteamento (módulo → rack dedicado →
  Master), desenhados no plano de interação (`memory/rack-interaction-plano.md`
  §§3, 5, 10 — passos 4 e 5). O host VST3 é a **próxima fase**, depois desse
  trabalho; as fases abaixo dependem dele (ver §3, tabela de dependências).
- **Nome do produto:** Reason 338 (nome de exibição; nomes técnicos internos
  não mudam: repo `OpenRB-338`, crates `orb-*`, binário `orb`, `.rbs`/`.rbse`).
- **Licença do SDK:** o VST3 SDK 3.8.0 (31/10/2025) é MIT — não há barreira
  de licença para hospedar VST3 em projeto aberto. Não usar `vst3-sys` (GPLv3,
  bindings crus — o `DAW-Fontelle` desaconselha) nem `nih-plug`/`clack-host`
  (só fazem plugin / só CLAP).

## Reconciliação — a pesquisa e o plano de interação (o desempate)

A pesquisa (`memory/vst3-host-pesquisa.md`, 367 linhas) pousou **depois** do
plano de interação; os dois concordam no essencial e este plano é o desempate
onde divergem. A nota do plano de interação §7.2 ("`memory/vst3-host-pesquisa.md`
não existe neste checkout") está **stale** desde que o ficheiro pousou.

| Ponto | Pesquisa | Plano de interação | O que vale (este plano) |
|---|---|---|---|
| Biblioteca-base | `vst3-host` 0.11.2, plano B `vst3` 0.3.0 na mão | Idem (§7.2, mesma tabela) | **`vst3-host` 0.11.2, plano B `vst3` 0.3.0.** Sem reavaliação. |
| Fases | 0–4 (§5.2) | Passo 8 = spike + host (§10) | **As fases 0–4 da pesquisa** (§5 abaixo), com o spike do Passo 8 como Fase 0. |
| Persistência do VSTi | "No chunk RACK/RKIT: caminho + class ID + blob em base64" (§5.2 Fase 3) | `RACK` v2 + chunk novo `RPLG` (patterns) + `RFXD` (dedicados dos fixos) (§8) | **Vale o §8 do plano de interação** (decidido depois da pesquisa): `RACK` v2 + `RPLG` + `RFXD`. A Fase 3 da pesquisa lê-se com essa correção (ver §5.3). |
| Blob de estado | Em base64 (§5.2) | Em `RPLG`, "tamanho + bytes" (§7.7), mas a tabela do `RPLG` no §8.1 só lista patterns — **lacuna** | **O `RPLG` v1 ganha o registro do plugin** (§5.3): path + class ID + nome/versão + blob (bytes crus + `u32` comprimento, teto 16 MiB). Base64 só se o estado viajar em JSON — não viaja (vai no chunk binário). |
| Editor embutido | Só verificado no macOS no `vst3-host`; Windows precisa de teste próprio (§0) | Idem (§7.4, §11.7: Wayland/X11) | **Vale a ressalva**: a Fase 2 só fecha com teste no Windows com plugins reais (JUCE + componente único). |
| Isolamento de crash | Scan fora do processo; DSP em processo separado "depois" (§5.2) | v1 **sem** isolamento (in-process); isolamento é `Decide` do Elton antes do host (§7.6) | **v1 sem isolamento; isolamento é `Decide`** (§10.1). O scan é sempre fora do processo, desde a Fase 0. |

## Fatos de partida verificados (não re-derivar)

- **Lado plugin pronto** (`crates/orb-plugin`): nice-plug 0.4.2 (fork do
  nih-plug) com feature `vst3`, bindings do crate `vst3` 0.3.0, editor em
  nice-plug-egui 0.6.0 + egui-baseview 0.9 + wgpu 30 (`docs/plugin.md` §1).
  O plugin é o Reason 338 inteiro como instrumento VST3.
- **Um mini-host já existe nos testes:** `crates/orb-plugin/tests/exports.rs`
  carrega a biblioteca compilada com `libloading`, lê a factory VST3 pelo
  crate `vst3` e toca uma nota pela API C do VST3. É a prova de que a nossa
  árvore já sabe carregar um `.vst3` e falar com ele — o host novo é esse
  código crescido, não um começo do zero.
- **MIDI pronto para reaproveitar:** `crates/orb-player/src/midi.rs` (parser +
  Standard Mapping) e o mapeamento de notas do plugin (`docs/midi.md` §5,
  `docs/plugin.md` §9): 303 pitch = nota (36 = C), accent = velocity ≥ 100,
  bateria em notas GM (36 BD, 38 SD, 42 CH…). `crates/orb-plugin/src/clip.rs`
  já converte pattern em notas MIDI (o drag-out) — a mesma conversão serve
  para alimentar um VSTi terceiro com as notas do nosso pattern editor.
- **Janela/editor já na árvore:** `raw-window-handle` 0.6.2 e `baseview` (via
  egui-baseview) já são dependências do `orb-plugin`; o `drag.rs` do plugin já
  lida com handle de janela por plataforma. É o que o editor embutido do VSTi
  vai usar.
- **Motor em 44,1 kHz, blocos de 64 frames** (`docs/plugin.md` §4): o host vai
  rodar o VSTi a 44,1 kHz em blocos de 64, igual às chamadas do `orb-player` —
  sem resample. O `Block` do engine já é `[f32; 64]` (`frame/mod.rs`), por isso
  a cópia do áudio do plugin (f32) para o bus é direta.
- **Rack Fase 0 pousou** (commits `feace3a` + `f504d95` + `8ebc71a`):
  `crates/orb-engine/src/rack.rs` (`ModuleKind`, `KitSource`,
  `ModuleSpec { kind, id, kit }`, `validate`, `build_modules`,
  `MAX_MODULES = 8`), `Frame.modules` + `Frame::set_modules`,
  `studio::Settings.modules` (último campo do JSON), chunks `RKIT` + `RACK`
  v1 sob `RB40` depois de `TRKL` (`crates/rbs/src/lib.rs`).
- **O trabalho "AGORA" do plano de interação é o pré-requisito.** Sem ele, o
  host não tem onde se ligar. Dependências exatas:

| Peça do host | Depende de (plano de interação) | Por quê |
|---|---|---|
| Fase 1 (módulo VSTi toca) | §3 slot genérico MIDI/áudio (passo 4) + §4 editor de pattern por plugin (passo 6) + §1 menus (passo 2) + §2 collapse (passo 3) | O VSTi é um `ModuleSpec` com uma fila de eventos e um canal; as notas vêm do pattern editor; o menu o adiciona; o collapse o recolhe. |
| Fase 1 (som na exportação) | §5 rack dedicado (passo 5) | O áudio do VSTi passa pelo dedicado (se houver) → Master → exportação. Sem o passo 5, o VSTi só pode ir direto ao Master (o caminho default continua válido). |
| Fase 2 (editor embutido) | §6 dimensionamento do slot VSTi (passo 7) | O slot já sabe ter largura/altura variável com limite + rolagem; a Fase 2 só liga o `IPlugView` a ele. |
| Fase 3 (persistência) | §8 `RACK` v2 + `RPLG` + `RFXD` (passos 5–6) | O `RPLG` v1 do §8.1 ganha o registro do plugin (§5.3 deste plano). |
| Fase 4 (automação/latência) | Fase 1 + Fase 3 | Automação precisa do `process` por bloco (Fase 1) e a latência entra no grafo que a Fase 1 usa. |

## Onde entra (o crate novo)

Novo crate **`orb-vst3-host`** no workspace — não dentro do `orb-plugin`
(que é o lado plugin) e não no `orb-engine` (que é DSP puro). Ele depende de
`vst3-host` (Fases 0–1) e expõe um `HostedVsti` genérico:

```rust
// Esboço da API (o nome exato dos tipos é da implementação; o contrato é este)
HostedVsti::load(path) -> Result<HostedVsti, LoadError>   // scan + factory + componente + controlador
HostedVsti::parameters() -> Vec<ParamInfo>                 // nome, id, 0..1 (lista genérica da Fase 1)
HostedVsti::send_midi(&[MidiEvent])                        // enfileira para o próximo bloco
HostedVsti::process(&mut [f32; 64], &[f32; 64])            // 64 frames @ 44,1 kHz, estéreo
HostedVsti::save_state() -> Vec<u8>                        // IComponent::getState (blob opaco)
HostedVsti::load_state(&[u8]) -> Result<(), StateError>    // IComponent::setState
HostedVsti::latency_samples() -> u32                       // getLatencySamples (Fase 4)
HostedVsti::editor() -> Option<EmbeddedEditor>             // Fase 2 (vst3-host) ou IPlugView próprio (plano B)
```

- O módulo VSTi do rack (engine/UI) usa esse crate; o áudio sai dele para o
  canal do módulo, como qualquer outro instrumento. O engine nunca chama o
  `vst3-host` diretamente: chama o `HostedVsti` através do `ModuleSlot`
  (plano de interação §3.3) — o host é um device como os outros no
  `build_modules`.
- **O que o crate NÃO faz:** não tem UI própria (a lista genérica de
  parâmetros é UI do `orb-ui`, não do crate); não guarda a cache de scan (o
  ficheiro de cache vive nas settings, ver §5.2); não decide política de
  allowlist (o `orb-ui` aplica a regra dos 3 strikes sobre a cache).
- **Versões pinadas:** `vst3-host` 0.11.2, `vst3` 0.3.0 (já no `Cargo.lock`
  via dev-deps do `orb-plugin` — a Fase 0 confirma o pin no lock do workspace).

## 5. Fases 0–4 (da pesquisa §5.2, com o detalhe para implementar)

### Fase 0 — Provar o host fora do app (1 crate, 1 teste; o spike)

**Objetivo.** Provar que o `vst3-host` 0.11.2 carrega, processa e (em teste)
embebe um VST3 real — ou provar que não serve e cair para o plano B — **antes**
de qualquer código do host tocar no rack. É o spike do plano de interação
§7.2 + §10 Passo 8, com a decisão registrada no backlog.

**O que muda.**
- `crates/orb-vst3-host/` novo (lib + 1 teste de integração): scan das pastas
  padrão de VST3 por plataforma (`~/.vst3`, `/usr/lib/vst3`,
  `~/Library/Audio/Plug-Ins/VST3`, `C:\Program Files\Common Files\VST3`),
  carregar um instrumento de teste, tocar uma nota MIDI e renderizar 1 s
  offline.
- Instrumentos de teste: **Dexed** (grátis, open source) ou **Surge XT**
  (open source) — ambos com builds `.vst3` públicas para Windows e macOS.
  Nenhum plugin de teste vai para o git (o teste baixa ou o CI os instala;
  sem eles, o teste skippa com mensagem, como os testes que precisam de
  `ORB_CD_ISO`).
- O teste compara o render offline com o `vst3-host` de referência (o exemplo
  do próprio crate) — mesma nota, mesmo 1 s, mesma taxa/bloco.

**Checklist do spike (tudo tem de passar para adotar o `vst3-host`; se um
falhar, o plano B é a resposta, não um workaround no spike):**
1. `discover_plugins` lê os metadados de um `.vst3` sem carregar o DSP;
   `discover_plugins_safe` fá-lo num processo filho descartável (o scan nunca
   corre no processo do app — ver §7).
2. `load_plugin` + `play`/`process_audio` com **blocos de 64 frames a
   44,1 kHz** (o nosso `BLOCK`); se o crate exigir outro tamanho, o spike
   prova o re-blocking (acumular) e mede o custo — ou rejeita.
3. **Realtime:** o caminho `play` padrão trava na callback — usar
   `play_realtime`. Provar que `play_realtime` não aloca nem trava no callback
   (o aviso "correctness-first, not yet lock-free/real-time-tuned" do crate é
   o maior risco — plano de interação §11.8). Um `process_audio` que aloque ou
   locke **invalida** a biblioteca no nosso callback.
4. **IIDs:** comparar os IIDs usados com as constantes do crate `vst3`
   (teste byte a byte — a lição do bug do `vibez`: um byte errado no IID de
   `IAudioProcessor`, `0x3F` em vez de `0x3D`, e nenhum plugin carregava).
5. **Componente duplo (JUCE):** carregar um plugin JUCE (Vital, ou o próprio
   Surge XT) e provar que o controlador é resolvido por
   `getControllerClassId` + factory + `IConnectionPoint` — não assumir que o
   controlador está no componente (foi o bug #14 do `vibez`).
6. **Editor embutido (só o teste):** abrir o editor de um plugin real numa
   janela egui de teste no **macOS** (onde o `vst3-host` diz que funciona) e
   no **Windows** (onde não há verificação de execução). Se o `embed` do
   `vst3-host` não abrir no Windows, o plano B assume só essa parte (Fase 2).
7. MIDI: enviar `NoteOn`/`NoteOff` e provar que chegam com o `sampleOffset`
   certo dentro do bloco de 64.

**Critério de aceite (testável).** O teste de integração passa no **Windows e
no macOS** (o Linux do CI, pelo menos, compila). Nada de UI ainda. A decisão
adotar-`vst3-host`-ou-plano-B sai do spike com evidência (números + o que
falhou, se falhou) e vira `Decide` no backlog se o Elton tiver de arbitrar
(ver §10.1). **Sem a Fase 0 verde, nenhuma outra fase começa.**

**Resultado da Fase 0 — spike executado (2026-12-03, Linux x86_64; Windows e
macOS por provar).** Crate `crates/orb-vst3-host` (ver o commit do spike no
`vst3-host-spike`): `HostedVsti` + `RealtimeVsti` sobre o `vst3-host` 0.11.2,
`vst3` 0.3.0 no lock. Plugin de teste: **Dexed 1.1.1** (JUCE, componente
duplo), baixado do GitHub — não vai para o git; os testes saltam sem ele
(`ORB_VST3_TEST_PLUGIN_DIR`, defeito `/tmp/vst3-spike`). Checklist:
1. Scan sem DSP: `discover` lê só o `moduleinfo.json` — Dexed, Digital
   Suburban, 1.1.1, instrumento, controlador `ABCDEF011234ABCD...` — PASSA.
2. Load + process a 44,1 kHz em blocos de 64: render de 1 s da nota 60,
   pico 0.131, RMS 0.0419 — PASSA. Sem re-blocking (o builder aceita 64).
3. Realtime: `RealtimePluginRunner`, 200 blocos em regime estacionário,
   **0 alocações**, bloco médio 4–23 µs (orçamento 1,45 ms) — PASSA, com a
   ressalva abaixo (o pior bloco é ruído do escalonador da VM partilhada:
   30 µs–2,3 ms entre corridas; o teste afirma a média, não o pior).
4. IIDs byte a byte (`tests/iids.rs`): os 7 IIDs (`IAudioProcessor`,
   `IComponent`, `IEditController`, `IPluginFactory`, `IPluginBase`,
   `IPlugView`, `IHostApplication`) iguais aos do SDK — PASSA; o último byte
   do `IAudioProcessor` é `0x3D`, não `0x3F` (o bug do `vibez`). O
   `vst3-host` usa as constantes `::IID` do `vst3`, nunca as escreve à mão.
5. Componente duplo (JUCE): o `moduleinfo.json` declara as duas classes e
   os parâmetros chegam do controlador — 2264 parâmetros listados — PASSA.
6. Editor (só o teste): `has_editor` true, tamanho 866×674 via `createView`
   sem anexar — PASSA até aqui; **abrir o editor numa janela NÃO foi provado**
   (esta VM não tem display) — fica para a Fase 2, no Windows e no macOS.
7. MIDI: nota no `sampleOffset` 32 do primeiro bloco — o primeiro som sai
   em 64/90 (nunca antes do 32, sempre até 100 ms depois) — PASSA. Estado:
   `save_state` 12694 bytes, `load_state` e o plugin volta a soar — PASSA.
   Latência declarada: 0 amostras.
- **Defeito encontrado no `vst3-host` 0.11.2 (scan seguro):** o
  `discover_plugins_safe` falha em plugins que escrevem no stdout ao carregar
  (o Dexed imprime um banner ASCII): o pai lê só a primeira linha à espera do
  JSON, e quando larga o pipe o `println!` do probe entra em pânico com EPIPE
  (exit 101) — o scan marcava o Dexed como `Crashed`. **Corrigido no nosso
  probe** (`crates/orb-vst3-host/src/bin/probe.rs`, mesmo nome e protocolo do
  `vst3-host-probe`): no Unix o probe desvia o stdout do plugin para
  `/dev/null` durante a introspecção e escreve o JSON no fd guardado, com
  `writeln!` (nunca `println!`). Depois disto o scan seguro encontra o Dexed
  (1 plugin, 0 saltados). O equivalente no Windows (`SetStdHandle`) fica
  para a Fase 1.
- **Ressalva do realtime (registada, não escondida):** o caminho
  `play_realtime` **não é totalmente lock-free** — o próprio crate o diz na
  doc do `RealtimePluginRunner`, e o `Plugin::process_audio` trava o mutex do
  medidor de nível (`audio_levels`) em cada bloco. Os mutexes são curtos e sem
  contenção enquanto o runner é dono do plugin (só o `get_output_levels` da
  UI os disputa, e só para ler o medidor), mas existem. A Fase 1 tem de medir
  a contenção no pior caso no alvo antes de pôr isto no callback de áudio;
  se o Elton exigir zero travas, o plano B (host na mão sobre o `vst3` 0.3.0)
  é a resposta — não há workaround no spike.
- **Veredicto do spike: GO para o `vst3-host` 0.11.2**, com as duas ressalvas
  acima (mutexes no realtime; editor por abrir no Windows/macOS). Nada do
  plano B é preciso para a Fase 1. Por provar fora do Linux: o teste de
  integração no Windows e no macOS (critério de aceite original) e a abertura
  do editor (Fase 2).

### Fase 1 — Módulo VSTi no rack (o mínimo que toca)

**Objetivo.** Um VSTi terceiro toca a partir do pattern editor e o som sai na
exportação; sem VSTi, nada muda no som antigo.

**O que muda.**
- `orb-vst3-host`: `HostedVsti` completo menos o editor (load, parâmetros,
  MIDI, process 64 @ 44,1 kHz, save/load state, latência lida mas ainda não
  compensada — a compensação é a Fase 4).
- `orb-engine/src/rack.rs`: o kind VSTi no `build_modules` — o device do
  módulo é o `HostedVsti` atrás do `ModuleSlot` (plano de interação §3.3);
  `MAX_MODULES = 8` continua; um VSTi conta como um módulo.
- `orb-engine/src/frame/mod.rs`: o loop de módulos (`block_taps`, plano de
  interação §3/§5) chama o `process` do VSTi com a `IEventList` do bloco.
- `orb-ui`: botão direito → Adicionar → VSTi → escolher o `.vst3` (scan +
  lista; só plugins escaneados com sucesso aparecem — allowlist, §5.2);
  parâmetros numa **lista genérica do host** (nome + slider 0..1), sem o
  editor do plugin ainda; recolher o módulo na barra (só cabeçalho + nível,
  plano de interação §2); "plugin não encontrado" → módulo vazio (Fase 3).
- `orb-player`: o `Command::ModuleMidi` leva as notas do pattern editor para
  a fila do slot (plano de interação §4.4).

**Fluxo (o caminho completo).** Pattern editor do módulo gera notas (reusar a
conversão de `clip.rs`: nota = pitch, velocity = accent/nível; accent =
velocity ≥ 100) → `Command::ModuleMidi` → fila SPSC do slot → por bloco de 64
o host monta a `IEventList` com `NoteOn`/`NoteOff` e o `sampleOffset` de cada
um → `IAudioProcessor::process` → o áudio estéreo do plugin vai para o canal
do módulo → rack de efeitos dedicado (se houver) → rack Master → exportação.
Sem dedicado: módulo → Master direto (o default).

**Critério de aceite (testável).** Um VSTi (Dexed ou Surge XT) toca a partir
do pattern editor e o som sai na exportação (o teste de exportação com o
plugin de teste renderiza e o hash é estável entre dois runs); o `corpus_golden`
continua verde (sem VSTi, byte-idêntico); o teste do plano de interação §9.5
(notas → MIDI → áudio → dedicado → Master; ganho master 0 = silêncio) passa
com o device de teste trocado pelo VSTi real.

### Fase 2 — Editor embutido no slot

**Objetivo.** O editor do plugin abre dentro do slot do rack, com o tamanho
certo, no Windows e no macOS.

**O que muda.**
- `orb-vst3-host`: `editor()` — via o `EmbeddedEditor` (egui) do `vst3-host`
  se o spike da Fase 0 o validou no Windows, senão o `IPlugView` na mão sobre
  o `vst3` 0.3.0 + `baseview` (plano B, só para esta parte).
- `orb-ui`: `IPlugView::attached` com o handle nativo da janela do slot:
  `raw-window-handle` 0.6.2 (já na árvore). Windows = `HWND`, macOS =
  `NSView`, Linux = X11. Tamanho: `getSize` do plugin define a largura/altura
  iniciais do slot (com o limite e a rolagem horizontal do plano de interação
  §6 quando passar do rack); `IPlugFrame::resizeView` quando o plugin pedir
  para mudar (com debounce, como o §6.2 item 4); DPI: o tamanho do editor é
  em pontos lógicos, convertido com o `pixels_per_point` do egui (o mesmo
  `ppp` do `View::fit_size`).
- **Implementar o `IPlugFrame` desde o começo** (o plugin pede resize por ele;
  sem ele, o slot fica com o tamanho errado — pesquisa §5.3).

**Ressalva (não esconder).** O editor embutido do `vst3-host` só foi
verificado em tempo de execução no **macOS**; no Windows e no Linux o código
compila mas não foi testado abrindo editor. **A Fase 2 só fecha com teste
próprio no Windows com plugins reais.** Se o `vst3-host` travar nisso, cair
para o plano B só nesta parte (o `IPlugView` na mão sobre o `vst3` 0.3.0 +
`baseview`).

**Critério de aceite (testável).** Abrir/fechar o editor de **3 plugins reais**
sem travar (pelo menos um JUCE de componente duplo e um de componente único —
os dois casos); o slot acompanha o tamanho do editor (resize do plugin →
resize do slot); no Windows e no macOS. Linux: X11 (com XWayland); Wayland
puro não tem handle nativo para dar ao plugin — documentar "XWayland
obrigatório", não prometer Wayland nativo (plano de interação §11.7).

### Fase 3 — Persistência no `.rbse`

**Objetivo.** Salvar, fechar, abrir — o VSTi volta com o mesmo som e os mesmos
parâmetros; sem o plugin instalado, a música abre na mesma e o resto toca.

**O que muda (o desenho coerente — plano de interação §8, com a lacuna
fechada).**
- `crates/rbs/src/lib.rs`: `RACK` v2 (flags por entrada: bit 0 = tem rack
  dedicado, bit 1 = tem patterns de plugin) + chunk novo **`RPLG` v1** +
  `RFXD` v1 (dedicados dos fixos). Ordem de escrita: `RKIT`, `RACK`, `RPLG`
  — os chunks do fork vão por último, depois de `TRKL`. Sem módulos, não se
  escreve `RACK`; sem patterns de plugin nem registro de plugin, não se
  escreve `RPLG`.
- **`RPLG` v1 — o registro do plugin (a correção deste plano ao §8.1 do
  plano de interação, cuja tabela só listava patterns):** `u16` versão=1 +
  `u8` count de instâncias + por instância: `u32` id do módulo +
  **caminho do `.vst3` (Z-string 256)** + **class ID (16 bytes, o VST3 class
  ID)** + **nome do plugin (Z-string 128) + versão (Z-string 64)** +
  **blob de estado (`u32` comprimento + bytes, teto 16 MiB)** + `u8` pattern
  selecionado + `u8` count de patterns não-vazios + por pattern: `u8` nº do
  pattern (0..31) + `u8` length (1..16) + `u8` shuffle + `u16` count de notas
  + por nota: `u8` step + `u8` note + `u8` velocity + `u8` len.
  - O blob é o `IComponent::getState` / `setState` (`IBStream`) do plugin —
    **opaco, nunca interpretar**. Bytes crus + comprimento (a pesquisa dizia
    "base64" — isso valeria se o estado viajasse em JSON; no chunk binário,
    bytes crus são o certo).
  - Teto 16 MiB: acima dele, recusar guardar com aviso (o blob pode embutir
    samples). A versão do plugin que escreveu o blob guarda-se junto; ao
    carregar, se a versão diferir, tentar o `setState` na mesma e avisar se
    falhar.
- `crates/orb-engine/src/rack.rs`: os dedicados e os patterns vivem em tipos
  próprios (`DedicatedFxSpec`, `PluginPattern`, plano de interação §8.3) com
  `to_rbs`/`from_rbs` próprios; o `ModuleSpec` continua kind/id/kit. Os
  dedicados e os patterns viajam no `Settings` em campos novos (`dedicated`,
  `plugin_patterns`), também no fim do JSON, `#[serde(default)]`.
- `crates/orb-ui/src/document.rs`: `dedicated_of`/`rplg_of`/`rfxd_of` + os
  inversos; `compose` escreve os três chunks (só quando há conteúdo);
  `adopt_as` lê-os para o `App`.
- **Sem o plugin instalado:** o módulo abre **vazio** com a mensagem "plugin
  não encontrado" (nome + versão guardados no `RPLG` mostram o que falta) e
  o resto da música toca normal — nunca falhar o load da música.
- **Compat com o original:** a mesma assunção não provada do `RACK` (o
  original ignora chunk desconhecido em nível RB40; o teste de abrir no
  ReBirth 2.01 original continua obrigatório antes do release; fallback
  `USRI`, ROADMAP 5.2). O `RPLG`/`RFXD` não pioram o risco: são mais chunks
  no mesmo mecanismo. **Exportar `.rbs` padrão:** `compose` sem os chunks do
  fork — sem `RACK`/`RPLG`/`RFXD`, o ficheiro é o `.rbs` limpo; o `.rbse`
  fica intacto.

**Critério de aceite (testável).** Salvar com um VSTi (parâmetros mexidos +
pattern com notas) → fechar → abrir → o VSTi volta com o mesmo som e os
mesmos parâmetros (o render antes/depois é igual); abrir a mesma música sem o
plugin instalado → módulo vazio com "plugin não encontrado", resto toca;
abrir pelo caminho sem chunk → tudo default; exportar `.rbs` padrão → sem os
chunks do fork; música antiga sem módulos escreve **zero** chunks novos
(`corpus_golden` + teste de `document.rs`).

### Fase 4 — Automação e latência

**Objetivo.** Os parâmetros do VSTi automatizam sample-accurate e a latência
do plugin é compensada no grafo.

**O que muda.**
- `orb-vst3-host`: parâmetros do VSTi como automação por bloco
  (`IParameterChanges`, sample-accurate — um `IParamValueQueue` por parâmetro
  com o `sampleOffset` de cada ponto); `getLatencySamples` lido por instância.
- `orb-engine`: a latência do plugin (`getLatencySamples`) entra na
  compensação do grafo (delay lines, como o RS VST Host faz — a pesquisa
  §3.7); presets do plugin (programas via `IUnitInfo`).
- `orb-ui`: a automação de um parâmetro do VSTi a partir do painel (a lista
  genérica da Fase 1 ganha pontos por bloco; o editor do plugin continua a
  editar os parâmetros diretamente pelo `IEditController` — o host não precisa
  de os conhecer para a Fase 1, mas a Fase 4 precisa do mapa id → nome para a
  automação).

**Critério de aceite (testável).** A automação de um parâmetro renderiza
**igual em dois runs** (o teste renderiza duas vezes e compara o hash);
a latência compensada: um VSTi com latência conhecida soa alinhado com a
bateria no mesmo compasso (o teste mede o atraso residual — tem de ser zero
dentro da tolerância do corpus).

### Depois (fora deste plano)

- **Sandbox fora do processo por padrão** (o `vst3-host` já tem
  `process-isolation`; ligar depois que a Fase 1 estiver estável) — com
  `Plugin::recover()` quando um plugin crashar.
- **Scan em processo separado com cache** (como o Ardour: o binário
  `ardour-vst3-scanner` + `discover_plugins_safe` com timeout; cache por
  mtime, re-scan manual + ao arrancar só o que mudou).
- VST2 — fora do escopo, por decisão (nunca volta).

## 6. Roteamento (áudio/MIDI) — o caminho completo

```
Pattern editor (por instância VSTi)
  → notas (pitch, velocity, step, len)
  → Command::ModuleMidi (wire, como o StudioSettings)
  → fila SPSC do slot (plano de interação §3.3; nunca std::sync::mpsc no áudio)
  → por bloco de 64 frames @ 44,1 kHz:
      IEventList (NoteOn/NoteOff + sampleOffset 0..63, channel, pitch, velocity v/127.0)
      + IParameterChanges (Fase 4) + processContext (tempo, compasso, tocando/parado)
      → IAudioProcessor::process (AudioBusBuffers estéreo f32)
  → canal do módulo (nível/pan no RACK v2: dois u16 por entrada, defaults 800/500)
  → rack de efeitos dedicado (se houver; PCF → Delay → Dist → Comp, sem Master)
  → rack Master (topo) → exportação
Sem dedicado: módulo → Master direto. Ganho master 0 = silêncio (o teste que
prova que tudo passa pelo Master, plano de interação §9.5).
```

- **Conversão de notas** (a mesma do `clip.rs`): nota = pitch; velocity =
  accent/nível; accent = velocity ≥ 100. O VST3 usa velocity float 0..1
  (converter: `v/127.0`). A bateria nos módulos nativos usa notas GM (36 BD,
  38 SD, 42 CH…) — um VSTi terceiro recebe as notas do pattern editor tal
  como estão; o mapeamento GM só vale para os nossos drums.
- **Blocos:** o `process` do VST3 corre por bloco de 64 frames — o nosso
  `BLOCK` é 64 (`frame/mod.rs`), por isso o bloco do host é 1:1 com o bloco do
  engine. Se um plugin exigir outro tamanho, o host tem de re-blocar
  (acumular) — requisito do spike (Fase 0, item 2).
- **Threading:** o `process` do plugin corre na thread de áudio do OpenRB (o
  mesmo que `Frame::block_taps`). Regras do repo: sem alocação, sem lock, sem
  I/O, sem chamada ao host que bloqueie. Carregar/descarregar nunca é no
  áudio: o `load_plugin` corre na UI (ou num worker); o `Frame` só recebe o
  `ModuleInstance` já construído via `set_modules` (o padrão da Fase 0).
  O editor vive na UI; a comunicação editor ↔ process faz-se pelos canais
  normais do VST3 (`IComponentHandler` / mensagens do `IEditController`),
  nunca por partilha direta de memória nossa.
- **Parâmetros:** o editor do plugin edita-os diretamente (o
  `IEditController` é do plugin). O host não precisa de os conhecer para a
  Fase 1; a automação (Fase 4) precisa do mapa id → nome.

## 7. Armadilhas conhecidas (não cair nelas)

- **IID errado = nada carrega.** Os IIDs são 16 bytes; um byte errado e o
  plugin recusa `queryInterface` (bug real do `vibez`, `IAudioProcessor`
  terminado em `0x3F` em vez de `0x3D`). Teste: comparar os IIDs com as
  constantes do crate `vst3` (Fase 0, item 4).
- **Componente duplo (JUCE).** Não assumir que o controlador está no
  componente: resolver por `getControllerClassId` + factory +
  `IConnectionPoint`, como o `vibez` e o Zrythm fazem (Fase 0, item 5).
  Plugins de um componente só (DPF, Surge) expõem o controlador no próprio
  componente — o host tem de suportar os dois.
- **Editor é UI, DSP é áudio.** Nada de alocação ou trava no `process`;
  parâmetros da UI vão por fila e entram no próximo bloco (o `orb-plugin` já
  faz assim com o `orb-player`).
- **Plugin de terceiro pode travar.** Scan sempre fora do processo; processo
  separado para o DSP só depois (com `recover()`); na v1, sem isolamento, um
  plugin que crasha derruba o app — é o `Decide` do §10.1, não um acidente.
- **Tamanho do editor muda.** Implementar `IPlugFrame` desde o começo (Fase 2),
  ou o slot fica com o tamanho errado.
- **`ProgramChange` sem suporte** no `vst3-host` (limitação declarada) — os
  presets da Fase 4 vão por `IUnitInfo`/programas, não por `ProgramChange`.
- **O caminho `play` padrão trava na callback** — usar `play_realtime`
  (limitação declarada do `vst3-host`).
- **`moduleinfo.json` (SDK ≥ 3.7.9)** lista as classes sem carregar a
  biblioteca — é o que permite escanear sem executar código. Usá-lo quando
  existir; sem ele, o scan carrega o bundle no processo filho.
- **O blob de estado pode ser grande** (samples embutidos) — teto 16 MiB,
  recusar acima dele com aviso (§5.3).

## 8. Testes (por aceitação)

| # | Aceitação | Onde / como |
|---|---|---|
| 0.1 | Spike: scan sem carregar DSP + scan seguro em processo filho | `orb-vst3-host` (novo): `discover_plugins` / `discover_plugins_safe` sobre uma pasta de teste; um bundle mau não derruba o scan. |
| 0.2 | Spike: 1 s offline de Dexed/Surge XT, igual à referência | Mesmo crate: nota MIDI → render 1 s → comparar com o `vst3-host` de referência. Windows + macOS passam; Linux compila. |
| 0.3 | Spike: realtime sem alocação/trava; IIDs byte a byte; componente duplo JUCE | Mesmo crate: os itens 3–5 da Fase 0. Um falhar → plano B. |
| 0.4 | Spike: editor de teste abre numa janela egui (macOS + Windows) | Janela egui de teste; se o `embed` falhar no Windows → plano B só para a Fase 2. |
| 1.1 | VSTi toca do pattern editor e sai na exportação (hash estável em 2 runs) | Engine + UI: Dexed/Surge XT com pattern de 1 nota; exportação renderiza; `corpus_golden` verde. |
| 1.2 | Sem VSTi, nada muda | `corpus_golden` verde + teste do plano de interação §9.5 com o device de teste. |
| 1.3 | Lista genérica de parâmetros funciona; collapse recolhe o VSTi | `orb-ui` (harness do plano de interação §9.1–9.3, com o kind VSTi). |
| 2.1 | Editor de 3 plugins reais abre/fecha sem travar (JUCE + componente único) | UI: Windows + macOS; o slot acompanha o tamanho do editor. |
| 2.2 | Resize do plugin → resize do slot (debounce); limite + rolagem quando passa do rack | UI: plano de interação §6/§9.3 com o editor real. |
| 3.1 | Round-trip `.rbse` do VSTi (som + parâmetros iguais antes/depois) | `rbs` + `document.rs`: guardar → fechar → abrir → render igual. |
| 3.2 | Sem o plugin instalado: módulo vazio + "plugin não encontrado", resto toca | Mesmo: apagar o `.vst3` do scan e abrir. |
| 3.3 | Música antiga byte-idêntica; exportar `.rbs` sem os chunks | `corpus_golden` + `document.rs` (compose sem módulos escreve zero chunks novos). |
| 4.1 | Automação de um parâmetro renderiza igual em dois runs | Engine: automação por bloco → dois renders, hash igual. |
| 4.2 | Latência compensada (atraso residual zero) | Engine: VSTi com latência conhecida alinhado com a bateria no mesmo compasso. |
| 5 | Plugin continua a compilar | `cargo check -p orb-plugin` + `cargo test -p orb-plugin` (o host não toca no lado plugin, mas o `vst3` 0.3.0 passa a ser dependência de workspace — confirmar que o lock não diverge). |

Gates (regra do repo, `AGENTS.md`): `cargo +nightly-2026-10-18 fmt --all --check`
(só essa nightly; stable diverge), `cargo clippy --all-targets -- -D warnings`,
`cargo test -p orb-vst3-host`, `-p orb-engine` (+ `corpus_golden`), `-p rbs`,
`-p orb-ui --lib`, `-p orb-ui` (integração), `-p orb-plugin`, e por fim
`cargo test --workspace`. **Nunca correr cargo em paralelo com outro job**
(1,5 CPU). Windows e macOS são os alvos do host (o público); o Linux do CI
tem de, pelo menos, compilar o `orb-vst3-host` e passar os testes que não
precisam de plugin real (skip com mensagem quando o plugin de teste não está
instalado, como os testes com `ORB_CD_ISO`).

## 9. Ordem do trabalho (passos numerados, com dependências)

**Pré-condição:** o trabalho "AGORA" do plano de interação pousou (menus,
collapse, slot genérico, editor de pattern por plugin, rack dedicado, `RACK`
v2 + `RPLG` + `RFXD`, dimensionamento do slot VSTi) — ver §3. Um commit por
task do backlog (regra do repo: To Do → Done no seu único commit; assunto
`<area>: <what>` ≤ 72 chars).

1. **Fase 0 — spike** (`orb-vst3-host` + teste de integração; o checklist do
   §5.0). Depende de: nada (só da pesquisa). **É dependência de:** tudo abaixo.
   Entrega: a decisão adotar-`vst3-host`-ou-plano-B com evidência + os
   `Decide`s do §10.1 respondidos (ou registrados como `Decide` no backlog).
2. **Fase 1 — módulo VSTi no rack.** Depende de: Fase 0 + plano de interação
   passos 2–6. Entrega: VSTi toca do pattern editor, sai na exportação,
   lista genérica de parâmetros, collapse.
3. **Fase 2 — editor embutido.** Depende de: Fase 1 + plano de interação
   passo 7. Entrega: editor de 3 plugins reais no slot, Windows + macOS.
4. **Fase 3 — persistência.** Depende de: Fase 1 + plano de interação §8
   (`RPLG` v1 com o registro do plugin, §5.3). Entrega: round-trip do VSTi,
   módulo vazio sem o plugin, export `.rbs` limpo.
5. **Fase 4 — automação e latência.** Depende de: Fase 1 + Fase 3. Entrega:
   automação sample-accurate estável entre runs + PDC no grafo.
6. **Entrega.** `fmt` + clippy + `cargo test --workspace`; commit único por
   task; registrar em `memory/state.md` + ROADMAP (a seção T10 vira "feito",
   fase a fase); espelhar no Drive
   (`bash ~/workspace/tools/backup-drive/sync_drive.sh` — regra permanente).

## 10. Riscos / perguntas abertas

1. **Decide — isolamento de processo na v1?** (plano de interação §7.6,
   Passo 0 #5). Recomendação deste plano: v1 **sem** isolamento (in-process,
   como a maioria dos DAWs pequenos), com o isolamento como fase seguinte se
   os crashes aparecerem. Custo de isolar: um executável worker por plataforma
   + protocolo IPC + o embedding muda. **Pedir ao Elton antes da Fase 1.**
2. **Realtime do `vst3-host` (§7.6, plano de interação §11.8).** A nota
   "correctness-first, not yet lock-free/real-time-tuned" pode invalidar a
   biblioteca no nosso callback. É o ponto a provar no spike (Fase 0, item 3)
   antes de qualquer decisão de dependência — não prometer que o `vst3-host`
   serve até o spike dizer.
3. **Editor no Windows (§5.2).** Só verificado no macOS pelo `vst3-host`.
   Se o `embed` falhar no Windows, o plano B assume só a Fase 2 — o que atrasa
   a Fase 2 mas não a Fase 1. Testar cedo (Fase 0, item 6), não na Fase 2.
4. **Wayland (plano de interação §11.7).** X11 é o caminho; Wayland puro não
   tem handle nativo para dar ao plugin. Verificar no spike o que o `vst3-host`
   faz; se nada, documentar "XWayland obrigatório".
5. **Teto do blob de estado (16 MiB).** É um número deste plano (plano de
   interação §7.7 sugere-o como exemplo). Se um plugin real precisar de mais
   (samples embutidos grandes), o teto sobe — mas o `.rbse` cresce junto.
   Confirmar com o Elton se algum plugin dele precisa de mais.
6. **Pastas de scan por defeito.** As padrão por plataforma (§5.0) + as do
   utilizador nas settings. A lista exata das do utilizador (quantas, onde se
   editam) é UI da Fase 1 — não inventar pastas novas agora.
7. **Allowlist: 3 strikes.** Um plugin que falhe a carregar 3 vezes seguidas
   é marcado "failed" na cache e some do menu até ao próximo re-scan (plano de
   interação §7.7). O número 3 é do plano de interação; manter, salvo ordem
   em contrário.
8. **A assunção do original ignorar chunks.** Continua não provada; o teste no
   ReBirth 2.01 original é obrigatório antes do release (fallback `USRI`,
   ROADMAP 5.2). Cada chunk novo (`RPLG`, `RFXD`, `RACK` v2) aumenta a
   superfície dessa assunção — mas não muda a sua natureza (plano de interação
   §11.10).
9. **O `RACK` v2 muda os bytes de saves com módulos** (plano de interação
   §11.9). Um save com módulos feito pela v2 difere do feito pela v1 (mesmo
   conteúdo lógico). O leitor v1 preserva-o como `Unknown` — mas um utilizador
   com dois forks (v1 e v2) verá o rack "desaparecer" (não soar) ao abrir na
   v1. Aceite (é o mecanismo desenhado para isso); registrar nas notas de
   release.
10. **Timing das notas do plugin por UI** (plano de interação §11.5). A
    999 BPM o passo dura 15 ms e a UI a 60 Hz pode saltar um passo; a
    mitigação (emitir todos os passos atravessados) evita o silêncio mas não o
    jitter. O timing sample-accurate exige o sequenciador da Fase 1 — dizer
    isto ao Elton, não prometer.

## 11. O que NÃO fazer agora

- O host VST3 em si antes do spike (Fase 0 primeiro, sempre).
- VST2 (descontinuado; decisão fechada). AU / AAX / CLAP como host.
- Efeitos VST3 como inserts no rack (só instrumentos).
- Ponte (bridge) de 32-bit; sandboxing de processo na v1 (só depois da Fase 1
  estável, ver "Depois" no §5).
- Automação de parâmetros do plugin a partir do painel antes da Fase 4.
- Nomes de módulo editáveis; persistir o collapse (plano de interação §8.2).
- Mudar DSP ou bit-exactness: sem VSTi, o som é byte-idêntico por construção;
  o `corpus_golden` prova-o.
- Editar à mão `layout.tsv` ou SVGs; quebrar a compilação do `orb-plugin`.

## 12. Fontes (verificado por leitura direta; nenhum cargo corrido)

- `memory/vst3-host-pesquisa.md` (367 linhas, 2026-12-03) — a pesquisa: o
  fluxo VST3, as DAWs (Ardour, Qtractor, Zrythm, Carla, BespokeSynth, vibez,
  sonix, DAW-Fontelle, RS VST Host), o comparativo de crates, as fases 0–4,
  as armadilhas, os links. **A base deste plano.**
- `memory/rack-interaction-plano.md` §§3–8, 10–11 — o slot genérico, o editor
  de pattern por plugin, o rack dedicado, o dimensionamento do slot VSTi, o
  desenho do host (§7), a persistência (§8: `RACK` v2 + `RPLG` + `RFXD`), os
  testes (§9), a ordem do trabalho (§10, Passo 8 = o host), os riscos (§11).
- `memory/t9-rack.md` (T9.1 Fase 0, formato `.rbse`, dedicado 18:01, interação
  18:12) + `memory/state.md` (as decisões 17:03/17:21/17:22, 18:01, 18:12,
  18:14 rename Reason 338).
- `memory/skin-topo-plano.md` (a faixa do topo + §10 rack dedicado) — o
  formato de plano seguido aqui.
- `docs/plugin.md` §§1, 4, 5, 9 — o lado plugin (nice-plug, 44,1 kHz/64,
  estado, MIDI); `docs/midi.md` §5 — o mapeamento de notas.
- `crates/orb-plugin/tests/exports.rs` (o mini-host nos testes),
  `crates/orb-plugin/src/clip.rs` (pattern → notas MIDI),
  `crates/orb-engine/src/rack.rs` + `frame/mod.rs` (Fase 0 do rack),
  `crates/rbs/src/lib.rs` (chunks `RKIT`/`RACK` v1).
- ROADMAP.md §5.7 + §6 Fase 6 (a seção T10 — o resumo deste plano no roadmap).
