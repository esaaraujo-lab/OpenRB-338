# Plano — interação do rack: menus, recolher, slot genérico MIDI/áudio, editor de pattern por plugin, rack dedicado, host VST3 (futuro)

Data: 2026-12-03. Estado: **plano, nada implementado**. Branch main, HEAD `8ebc71a`
(origin/main no mesmo commit). Regra deste plano: ler código apenas; nenhum `cargo`
foi rodado aqui (a VM tem 1,5 CPU compartilhada e builds concorrentes são proibidos).
Nenhum arquivo-fonte foi editado; só este plano.

Decisão aprovada que este plano executa (Elton, 03/12/2026 18:12, registrada em
`memory/state.md` e `memory/t9-rack.md` § "Interaction design"):

1. Adicionar instrumento por botão direito no rack (menu: 303, 808, 909, 3-M4T1C,
   VSTi) **e** botão `+` no fim do rack com o mesmo menu. Botão direito num módulo
   abre o menu dele: duplicar, remover, adicionar rack de FX dedicado, recolher,
   editor de pattern, carregar mod/kit.
2. VSTi ocupa um slot como qualquer instrumento: largura ajusta à do editor do
   plugin, com limite + rolagem horizontal se mais largo que o rack; altura é a
   necessária ao editor. Recolher: botão na barra do módulo; recolhido mostra só o
   cabeçalho com o nome e o nível. Recolher vale para **todos** os módulos.
3. Editor de pattern por plugin via botão direito: editor flutuante ligado àquela
   instância (piano roll/grid, como os editores existentes de 303/808/909). As notas
   viram MIDI e vão para o plugin; o áudio do plugin volta ao canal do módulo,
   passa pelo rack dedicado se houver, depois ao Master. As notas de pattern de cada
   plugin são salvas no `.rbse`, por instância.
4. Futuro: OpenRB vira host VST3 (só VST3; VST2 fora). O que fica pronto **agora**:
   o slot genérico de módulo com entrada MIDI e saída de áudio, e o roteamento
   (módulo → dedicado → Master). O host VST3 em si é a próxima fase — §7 desenha a
   arquitetura, sem implementar.

Nota de nome (Elton, 03/12/2026 18:14, `MEMORY.md`): o produto passa a se chamar
**Reborn 338** (nome de exibição: título, painel, site, README); nomes técnicos
internos não mudam (repo OpenRB-338, crates `orb-*`, binário `orb`, `.rbs`/`.rbse`).
Este plano usa "OpenRB-338" para o código e não propõe nenhuma renomeação.

## Fatos de partida verificados no código (não re-derivar)

- Fase 0 do rack pousou (commits `feace3a` + `f504d95` + `8ebc71a`):
  `crates/orb-engine/src/rack.rs` (`ModuleKind`, `KitSource`,
  `ModuleSpec { kind, id, kit }`, `validate`, `build_modules`, `MAX_MODULES = 8`),
  `Frame.modules` + `Frame::set_modules`
  (`crates/orb-engine/src/frame/mod.rs:1047-1058,1159-1183`),
  `studio::Settings.modules` (`crates/orb-engine/src/studio/mod.rs:45-68`, último
  campo do JSON do Settings), `crates/rbs/src/lib.rs:862-1095,1209-1360` (chunks
  `RKIT` + `RACK` versionados v1 sob `RB40`, depois de `TRKL`; chunk que não parseia
  vira `Unknown` e sobrevive ao save byte a byte; duplicata é erro; música antiga
  carrega com defaults).
- O frame constrói as instâncias mas **não as sequencia nem as soa ainda** (Fase 1):
  o loop de blocos (`Frame::block_taps`, `frame/mod.rs:1305-1550`) renderiza só os
  4 canais fixos; `build_modules` pula `Sampler` (`rack.rs:230`, "continue") e o
  player passa um resolver de kits no-op até a Fase 1.
- O sampler já tem FX por instrumento (`OwnPcfSettings`/`OwnDelaySettings` em
  `crates/orb-engine/src/studio/bus.rs:11-73`, `OwnPcf`/`OwnDelay` em
  `crates/orb-engine/src/studio/s3m_fx.rs`) — o molde dos FX por instrumento.
- Rack dedicado (Elton 18:01, `memory/t9-rack.md` + `memory/state.md`): cada
  instância pode ter o seu rack horizontal (PCF, Delay, Distortion, Compressor, SEM
  Master); instrumento → dedicado (se houver) → Master → exportação; sem ele,
  instrumento → Master. Geometria medida no plano da skin
  (`memory/skin-topo-plano.md` §10): faixa 592x115 logo abaixo da fileira do dono,
  35 controles por rack, rótulo "FX — \<dono\>" de 264 px, `PANEL_H = 740 + 115n`.
- MIDI base existe (marco m-7): `crates/orb-ui/src/midi.rs` (`MidiRuntime`),
  `crates/orb-player/src/midi.rs` (`Parser`, `Message`, `StandardMapping`,
  `ClockSync`, `MidiRouter`), `docs/midi.md`, `docs/standard_midi_mapping.md`.
- Editores de pattern existem para 303/808/909 (`crates/orb-ui/src/pattern_editor.rs`,
  `crates/orb-ui/src/drum_editor.rs`, frame compartilhado em
  `crates/orb-ui/src/editor_frame.rs`); regra T9.3: instrumento novo chega com o seu
  editor ou o rack recusa o slot.
- O plugin é VST3 apenas (`crates/orb-plugin`, `docs/plugin.md`; CLAP descartado
  2026-11-22). **Não existe código de host VST3 no repo** — só o lado plugin
  (`nice-plug 0.4.2` com feature `vst3`, `vst3 0.3.0` só em dev-dependencies para os
  testes de exportação). Ver §7.
- UI: `crates/orb-ui/src/app.rs` (`Panel`, `View`, `App`), `menu.rs` (`Cmd`),
  `controller.rs`, `behavior.rs`, `browser.rs`. `layout_has_every_control` espera
  423 controles (`crates/orb-ui/src/layout.rs:44-55`). O fork tem **cinco** fileiras
  de foco (`controller.rs:165`, `rem_euclid(5)`).
- Plano da skin concorrente (`memory/skin-topo-plano.md`, HEAD `3905ab1` na escrita
  dele): faixa horizontal de efeitos no topo; painel 624x625 → **624x740**; fileiras
  de **115 px** fixas; `PANEL_H` 740; fileiras descem +115 (r0 y165 … sampler y625);
  `ROW_AREA` vira `(16,165,510,115)`; `TR808_ORIGIN`/`TR909_ORIGIN` viram
  `(90,395)`/`(90,510)`. **Este plano não edita esse arquivo.** As interações com
  ele estão marcadas `SKIN:` ao longo do texto.

---

## 1. Menus de contexto

### 1.1 O que existe hoje em orb-ui

- **Não existe nenhum menu de contexto (botão direito) no app.** Grep por
  `context_menu|Popup|Secondary` em `crates/orb-ui/src/` retorna um único hit:
  `error_box.rs:245` (`egui::Popup::close_all(ctx)`) — fechar popups, não abrir.
  Não há `Response::context_menu`, `secondary_clicked`, nem `PointerButton::Secondary`
  em lugar algum. O botão direito hoje não faz nada em nenhuma superfície.
- **O que existe é o menu da barra de menus**, todo em `crates/orb-ui/src/menu.rs`:
  - `Cmd` (`menu.rs:89-177`): enum de comandos — `New/Open/Save/SaveAs/Export/Info`,
    `PatternEditor(usize)`, `DrumEditor(Machine)`, `CutPattern/CopyPattern/PastePattern/
    DuplicatePattern/ClearPattern`, `UseKit(Kit)`, `ChooseModFile`, `SetTheme`,
    toggles de MIDI, etc. `App::command` (`menu.rs:~1440-1530`) despacha cada `Cmd`.
  - `menu_bar` (`menu.rs:2191-2230`): `egui::Panel::top("orb_menu")` + `MenuBar::new()`;
    `menu_items` (`menu.rs:2282-...`) constrói File/Edit/View/Mods/Options/Help com
    `ui.menu_button(...)` e o helper `item`/`item_if`. O comando escolhido vai para
    uma variável local `cmd: Option<Cmd>` e é executado depois (`menu_bar`).
  - **Prompt de confirmação** (o molde para "remover descarta as configurações"):
    `Then` (`menu.rs:60-73`: `Open(path) / Demo(path) / New / Quit`), `prompt_ui`
    (`menu.rs:2067-2130`, `egui::Modal` + teclas S/D/Esc), `asking()` (`menu.rs:2058`).
    Enquanto `asking()` for verdadeiro, `App::show` (`app.rs:1477-1535`) bloqueia
    teclas e cliques no painel. A remoção de módulo com rack dedicado deve reutilizar
    esse molde (um `Then::RemoveModule(id)` novo, ou um `confirm_*` booleano como
    `confirm_init` em `app.rs:190` + `init_song_ui` em `menu.rs:1854`).
- **Onde os cliques roteiam** (`controller.rs`, o controlador único, docs/ui_spec §22):
  - `App::show` (`app.rs:1430-1699`) chama, nesta ordem: `focus_click` (só botão
    primário, `controller.rs:176-210`), `studio_frame`, `panel_input`
    (`controller.rs:213-228` — percorre `layout.controls` em ordem e chama
    `control()` por controle), `drum_strips`, `instrument_selection`.
  - `hit()` (`controller.rs:69-76`): `ui.interact(rect, id, Sense::click_and_drag())`.
    `first_press()` (`controller.rs:79-87`) detecta a descida do primário. Tudo é
    primário; **nenhum `Response` é hoje consultado por botão secundário**.
  - `focus_click` tem a guarda de camada que o menu de contexto precisa copiar:
    um press cuja `layer_id_at(p)` não é a camada do painel não é do painel
    (`controller.rs:190-194`) — sem ela, um clique num item do menu de contexto
    mudaria o foco para a fileira debaixo dele (o bug da task-235, documentado ali).
  - `Panel` é o modelo (`crates/orb-ui/src/model.rs:280-360`): `focus: usize` (0..=4
    com o sampler; o comentário em `model.rs:284` ainda diz 0..=3 e está stale),
    `rows: [Row; 4]`, `synth`, `steps808/909`, `sampler_*`, mapas `knobs/faders/
    toggles/switches/numbers` (privados, povoados por `Panel::new` a partir de
    `layout::controls()`, `model.rs:433-515`).

### 1.2 A peça que falta: egui já tem menu de contexto — usar, não inventar

egui 0.37 (a versão do workspace, `crates/orb-ui/Cargo.toml:42`) oferece
`Response::context_menu(|ui| { ... })`: abre o menu no ponteiro no clique
secundário do `Response`, com `ui.close_menu()` / `ui.close()` para fechar. É o
mecanismo certo; não criar popup próprio nem `egui::Popup` manual. Dois cuidados,
ambos verificáveis na doc da `Response` (docs.rs, egui 0.36/0.37):

1. O `Response` precisa sentir cliques (`Sense::click()` ou `click_and_drag()` —
   o `hit()` do controller já usa `click_and_drag()`, ok).
2. O menu de contexto é **um por `Response`**: o menu do rack vazio, o menu de
   cada módulo e o menu do botão `+` precisam de `Response`s distintos com ids
   distintos (o `hit()` já inclui `(kind, id, n)` no `egui::Id`, `controller.rs:70`).

### 1.3 Onde ancorar cada menu (decisão)

| Gesto | Âncora | Por quê |
|---|---|---|
| Botão direito no rack vazio / fundo | Uma área `interact` invisível sobre o retângulo do painel **fora** de qualquer controle, fileira de foco e logo, instalada em `App::show` **depois** de `panel_input` (para não roubar o clique dos controles) e **antes** da pintura — ou, mais simples e testável, dentro de `panel_input` como passo final: `rack_background_input(ui, view, layout)`. | O painel não tem hoje nenhuma área clicável de fundo: `focus_click` só lê `press_origin` e `layout.row_at`. Reutilizar o `pointer()`/`press_origin()` de `controller.rs:40-50` + `View::to_panel` (`app.rs:73-78`). |
| Botão `+` no fim do rack | Um **controle novo** na tabela do layout (`layout.tsv`, gerado por orb-ui-art): seção `rack_add`, kind `trigger` (ou `button` — ver §1.5), id `rack.add`, parte visual nova em `parts.rs` (um `+` na madeira/placa). | Um controle da tabela ganha de graça: hit-test, `pressed[n]`, pintura pela skin, teste por id (`Harness::center("rack.add")`), e aparece em `layout_has_every_control` (423 → 424, ver §9). Um botão desenhado à mão fora da tabela seria invisível para os testes e para a skin Classic. |
| Botão direito num módulo | O `Response` do **primeiro controle da fileira do módulo** não serve (o menu abriria ao clicar num knob). O certo: uma área `interact` por fileira de módulo, igual à do fundo, mas testando `layout.row_at(p)` / a origem da seção do módulo e resolvendo qual módulo ocupa aquela fileira. | As fileiras dos módulos extras ainda não existem como seções (T9.2): hoje só há as 4 fileiras fixas + sampler. O hit-test por fileira é o que existe (`Layout.rows`, `skin/mod.rs:57-82`, `row_at` em `skin/mod.rs:86-90`); o mapeamento fileira → `ModuleSpec.id` vive no App (ver §1.4). |

**Ordem de hit-test (importante):** controles primeiro (`panel_input`), depois
áreas de módulo, depois fundo do rack. Um botão direito sobre um knob **não** abre
o menu do módulo (o knob consome o clique primário; o secundário sobre ele deve
ser ignorado — ou, decisão a confirmar: abrir o menu do módulo também sobre os
controles? Recomendação: **não** — o menu do módulo abre só no fundo/placa da
fileira fora dos controles, para não conflitar com arrastes futuros de knob com o
botão direito. Registrar a escolha no `Decide` do §11).

### 1.4 O que cada ação muda (estado)

Novo estado no `App` (`app.rs:105-280`, ao lado de `pub modules: Vec<ModuleSpec>`
em `app.rs:123`):

```rust
pub modules: Vec<orb_engine::rack::ModuleSpec>,   // já existe (Fase 0)
pub collapsed: HashSet<u32>,                       // §2 — ids recolhidos
pub dedicated_fx: Vec<DedicatedFxSpec>,            // §5 — racks dedicados por dono
pub plugin_patterns: HashMap<u32, PluginPattern>,  // §4 — notas por instância VSTi
pub plugin_editors: HashMap<u32, PluginEditor>,    // §4 — janelas abertas
pub next_module_id: u32,                           // ver abaixo
```

- **Alocação de ids.** Hoje não existe alocador: `validate` (`rack.rs:189-202`)
  só descarta id 0 e duplica
...[truncated 15821 chars]ta o primeiro de cada id, sem alocar nada. `App` precisa de um contador
  (`next_module_id`, inicializado em `adopt_as`/`new_song` como
  `1 + max(id dos módulos carregados e dos 4 fixos — fixos usam ids reservados,
  ver §8)`, e `studio_start`/`sampler_settings` já carrega `modules`).
  Duplicar copia o spec com id novo; remover tira o spec **e** o seu estado
  satélite (collapsed, dedicated, plugin pattern/editor); sem isso, re-adicionar
  um módulo com o mesmo id herdaria estado fantasma.
- **Add (qualquer kind).** `modules.push(spec novo)` → `doc.modified = true` →
  `studio_start()` (o `sampler_settings` em `app.rs:729-800` carrega `modules`
  no `Settings`, que o player drena para `Frame::set_modules`). Hoje isso só
  constrói a instância; soar exige a Fase 1 (§3). O menu mostra VSTi mesmo antes
  do host existir: escolher VSTi sem host abre o seletor de arquivo `.vst3` e,
  sem host, falha com mensagem ("VST3 hosting arrives in the next phase") —
  **não** criar o módulo mudo silenciosamente. Alternativa (a decidir): esconder
  VSTi do menu até o host pousar. Recomendação: mostrar desabilitado com o texto
  "VSTi (next phase)" — descobrível, sem prometer o que não existe.
- **Duplicate.** Copia `ModuleSpec` (kind + kit) com id novo; copia também o
  estado satélite (collapsed? não — duplicata nasce expandida; dedicated? sim,
  copia as settings; pattern? sim para VSTi, §4). Para os 4 fixos, "Duplicate"
  cria um **módulo extra** do mesmo kind (é o ponto do rack: 3ª 303), não duplica
  a fileira fixa. O fixo continua existindo; o módulo novo entra no fim da lista.
- **Remove.** Só módulos da lista (`App.modules`); os 4 fixos **não** têm Remove
  (o original não permite remover a 303-1; remover um fixo quebraria `ROW_DEVICES`,
  `link.patterns() [Vec<u8>; 4]`, `Panel.rows [Row; 4]`). Se o menu for aberto
  sobre um fixo, o item aparece desabilitado ("Remove" cinza) ou nem aparece —
  decidir e testar. Remove com rack dedicado ou pattern pede confirmação
  (molde `Then`, §1.1); sem satélite, remove direto. Após remover: `studio_start()`
  (o `set_modules` no-op quando a lista não muda protege o thread de áudio de
  realocação espúria, `frame/mod.rs:1159-1183`).
- **Add dedicated FX rack.** Toggle: cria `DedicatedFxSpec` com os defaults do
  Master (§5) ou remove o existente (com confirmação se houver settings não-default).
  Invalida a skin/layout (§2.3, §10.6 do plano da skin: a altura viva muda).
- **Collapse.** Toggle em `collapsed: HashSet<u32>` (§2).
- **Pattern editor.** Abre a janela da instância (§4); para 303/808/909 o item
  abre o editor existente (`Cmd::PatternEditor(k)` / `Cmd::DrumEditor(m)`).
- **Load mod/kit.** Só para drums: reutiliza o caminho existente — `Cmd::UseKit(Kit)`
  é global hoje (`use_kit_inner`, `menu.rs:1301-1340`, muda o mod da música
  inteira). O item do módulo precisa de um **novo** `Cmd::LoadKitForModule(id)`:
  abre o browser (`Mode::ChooseMod`, `menu.rs:1463`) e, na volta, escreve
  `spec.kit = KitSource::Mod { name }` (INFO name, nunca o nome do arquivo —
  regra do `KitSource`, `rack.rs:52-60`) e re-resolve via `Frame::set_modules`
  (o `kits` resolver é o gancho da Fase 1; hoje o player passa no-op). Para
  303/sampler/VSTi o item aparece desabilitado (não têm kit).

### 1.5 Novos `Cmd`s (estender `menu.rs:89-177`, despachar em `App::command`)

```rust
AddModule(ModuleKind),          // do menu do rack vazio e do botão +
DuplicateModule(u32), RemoveModule(u32),
ToggleDedicatedFx(u32),         // dono = id do módulo (ou fixo — ver §5)
ToggleCollapse(u32),
OpenPluginPatternEditor(u32),   // VSTi; 303/808/909 usam os Cmds existentes
LoadKitForModule(u32),          // abre o browser; a volta escreve spec.kit
```

Nenhum `Cmd` novo precisa de atalho de teclado. O `+` é um controle `trigger`
da tabela: `control()` em `controller.rs:270-290` já trata `trigger` com
`first_press` → `panel.press(id)`; o `Panel::press` precisaria de um braço
`rack.add` que **não** emite evento de engine — ou o `+` usa kind próprio novo
(`"rackadd"`), com um braço explícito em `control()` que chama
`App::open_add_menu()` e retorna. **Recomendação: kind novo `"rackadd"`** — um
`trigger` genérico cairia no `press()` do modelo e poluiria `Panel::events`.
O menu em si (egui `context_menu`) abre no `Response` do controle; o `+` abre
o mesmo menu por clique primário via `ui.menu_button`-like / `Response::context_menu`
forçado — na prática: o handler do `rackadd` guarda `add_menu_at: Option<Pos2>`
e `App::show` desenha o menu naquela posição no mesmo frame (egui não tem
"abrir context menu por código" direto; o padrão é guardar a posição pedida e
chamar `context_menu` no `Response` seguinte — detalhar na implementação com um
teste de harness que clica no `+` e lê os itens).

### 1.6 O menu "Add instrument" — conteúdo e estado

Itens, nesta ordem: `TB-303`, `TR-808`, `TR-909`, `3-M4T1C`, `VSTi…`.
Regras de habilitação: `MAX_MODULES = 8` (`rack.rs:30`) — com 8 módulos, todos
desabilitados com o texto "Rack full (8 modules)". `Sampler` (3-M4T1C extra):
`build_modules` pula Sampler hoje (`rack.rs:230`) — o item deve aparecer
**desabilitado** ("a second sampler has no home yet", `rack.rs:41-44`) até a
Fase 1 dar-lhe um `Studio` por instância; criar o spec e construir nada seria
o bug silencioso da Fase 0 repetido. VSTi: ver §1.4. O menu mostra o contador
("3 of 8 slots used") no rodapé — dado que `App.modules.len()` já tem.

### 1.7 Testes (harness, `crates/orb-ui/tests/`)

Seguir o padrão dos testes existentes (`interaction.rs`, `menu.rs`, `wired.rs`):
clicar por id (`Harness::center(id)`), nunca por coordenada literal. Novos:
`rack_menu.rs` (a criar): botão direito no fundo abre o menu com os 5 itens;
`+` abre o mesmo menu; escolher 808 adiciona o spec (id novo, `modules.len()+1`,
`doc.modified`); com 8 módulos o menu desabilita tudo; botão direito num módulo
abre o menu dele com os 6 itens; Duplicate cria id novo com mesmo kind/kit;
Remove tira o spec e o satélite; Remove de fixo não existe/desabilitado; Load
mod/kit escreve `spec.kit` (teste com `Kit::Mod` falso via browser mockado, como
`menu.rs` testa o browser). O harness precisa de um clique secundário: hoje só
há clique primário — estender o harness com `secondary_click(rect)` (egui
`PointerButton::Secondary`), sem tocar o app.

---

## 2. Collapse (recolher)

### 2.1 Decisão: estado na sessão (`App`), NÃO no `ModuleSpec`, NÃO persistido

- **Onde:** `App.collapsed: HashSet<u32>` (ids de módulo; para os 4 fixos, ids
  reservados — ver §8: p.ex. 0xFFFF_0001..04, ou um `HashSet<Owner>` onde
  `Owner = Fixed(FixedKind) | Module(u32)`; a segunda forma é preferível porque
  não colide com ids de sessão nem com o `RACK`).
- **Racional:** recolher é apresentação, não som. Não muda DSP, não muda o que
  o engine constrói, não muda o `.rbse` — exatamente como o foco da fileira
  (`Panel.focus`) e a janela aberta do editor, que também vivem só na sessão.
  Persistir no `RACK` obrigaria versionar o chunk por um bit de UI e faria uma
  música soar igual mas "diferir" entre saves — o oposto da regra de que o chunk
  carrega só o que soa. **Não persistir.** Consequência aceita: abrir a música
  mostra tudo expandido; o Elton recolhe de novo. Se ele pedir persistência
  depois, é um campo `u8` por entrada no `RACK` v2 (§8) — nunca inventar agora.
- **O que NÃO fazer:** não pôr `collapsed` no `ModuleSpec` (`rack.rs:120-128` —
  o spec é o que viaja no JSON do `Settings` e no chunk; um bool de UI ali
  contaminaria `validate`, `set_modules` e o teste de JSON
  `settings_json_round_trip_carries_the_module_list`, `rack.rs:375-388`); não pôr
  no `Panel` (`model.rs:280`) — o `Panel` é o estado do painel original (4 fileiras
  fixas), e os módulos extras não têm `Row` nele; o `App` é quem já detém
  `modules` (`app.rs:123`).

### 2.2 O que um módulo recolhido mostra

Só a **barra do módulo**: nome + nível (o fader de nível do mixer daquele módulo,
ou um medidor — a decisão aprovada diz "o nome e o nível"). Concretamente:
- Barra de altura de cabeçalho: usar a altura do header das seções existentes
  (o `header()` de `parts.rs:856` tem ~16-18 px; fixar **24 px** como altura da
  barra recolhida — número a confirmar na implementação contra o `bg` da barra,
  que é arte nova em `orb-ui-art`).
- Nome: "TB-303 3", "TR-808 B", "VSTi — Dexed" (nome de exibição do módulo, §8);
  para os fixos, "TB-303 1" etc. O nível: o valor do fader `mixerN.level` do
  canal do módulo, pintado como número + mini-medidor (reutilizar `meter4` /
  `meter_14x14`, `parts.rs:818`); o fader em si some (não é clicável recolhido).
- Botão de recolher/expandir **na barra**: um controle `trigger` novo por módulo
  (`<sec>.collapse`, 16x16, seta ▸/▾) — é o gesto que o menu "Collapse" duplica.
  Sem o botão, recolher só existiria no menu e expandir exigiria reabrir o menu
  (o menu some quando recolhe — armadilha de UX: o botão na barra é obrigatório).
- Controles escondidos: todos os da fileira (knobs, faders, step keys, displays),
  **exceto** o botão de collapse e o nível. O `Panel` continua com os valores
  (o engine não os perde); só a pintura e o hit-test somem. Implementação: o
  `Layout` gerado em runtime (§2.3) simplesmente não emite os controles da fileira
  recolhida (exceto collapse + nível), ou emite-os com um flag `hidden` que
  `panel_input` (`controller.rs:213-228`) e a pintura respeitam. **Recomendação:
  não emitir** — menos superfície de bug (um controle emitido mas não pintado
  ainda receberia clique). O `Panel::new` continua a povoar os mapas por id a
  partir da tabela do caso-base, por isso a tabela em runtime precisa ser gerada
  **a partir do caso-base + lista de módulos + collapsed** (§2.3).

### 2.3 SKIN: a interação com as fileiras fixas de 115 px — o ponto central

O plano da skin (`memory/skin-topo-plano.md` §1.4, §4.5, §10.6) fixa: fileira =
115 px; painel 624x740 no caso-base; `layout()` em `orb-ui-art/src/layout.rs:207`
é uma função **pura de geometria fixa** (`oy = 50 + 115r`, `ROW_AREA`
`layout.rs:203`); `layout.tsv` commitado é o caso-base; `PANEL_H` é const
(`orb-ui-art/src/layout.rs:20-21`, `orb-ui/src/layout.rs:8-9`).

**Uma fileira recolhida NÃO pode ter 115 px.** Opções medidas:

| Opção | Altura recolhida | Consequência |
|---|---|---|
| A (recomendada): a banda encolhe | 24 px (só a barra) | O cursor de Y do §10.6 do plano da skin vira obrigatório **agora** (não só para racks dedicados): `layout()` ganha um parâmetro (lista de módulos + collapsed + racks dedicados) e avança um cursor em vez de `165+115r`. `PANEL_H` vira a altura do caso-base (740); a altura viva é `740 − 91·c + 115·n + …` (c = recolhidos, n = racks dedicados, …). O TSV commitado continua o caso-base. |
| B: a banda mantém 115 px, vazia | 115 px | Não precisa de cursor — mas deixa um buraco de 91 px de placa vazia por módulo recolhido, que é exatamente o que "recolher" existe para eliminar. Rejeitar: o Elton recolhe para ganhar espaço. |

**Decisão: opção A.** Isto antecipa o §10.6 do plano da skin (cursor de Y +
tabela gerada em runtime) do passo dos racks dedicados para este trabalho — as
duas features precisam do mesmo mecanismo, e fazê-lo duas vezes é pior. O que
muda no plano da skin: o Passo 1 dele ("manter a aritmética `165+115r`") só vale
se este trabalho for depois; se for junto, o Passo 1 já nasce com cursor. O
`layout()` parametrizado é o pré-requisito comum (§10, passo 1).

Detalhes do cursor (somar por banda, na ordem do rack):
- Fileira expandida: 115. Fileira recolhida: 24 (barra). Faixa dedicada: 115
  (§10.2 do plano da skin). Slot VSTi: altura do editor (§6). Fileira do sampler:
  115. Faixa do topo: 115. Transport: 50.
- A `row` area (`Layout.rows`, `skin/mod.rs:57-82`) de um módulo recolhido tem
  24 px de altura e **não** dá foco de teclado/editor (não há pattern para focar
  — o foco continua 5 fileiras, `controller.rs:165 rem_euclid(5)`; ver §2.4).
- `TR808_ORIGIN` / `TR909_ORIGIN` (`orb-ui/src/layout.rs:33-34`) deixam de poder
  ser consts — viram valores do layout gerado (o plano da skin §10.6 item 5 já
  prevê isto para os racks dedicados; o collapse impõe o mesmo).
- `View::fit_size` (`app.rs:54-68`) já aceita qualquer tamanho — o caminho de
  renderização não muda, só a origem da tabela. O cache `OnceLock` do
  `svg::modern()` (`skin/svg.rs:378`) vira um cache invalidado quando
  `modules` / `collapsed` / `dedicated_fx` mudam (open / new / add / remove /
  collapse). `embed.rs:250,272-275` (`window_height`, `corner_size`) e
  `orb-plugin/src/editor.rs:54-55` (tamanho inicial do editor) precisam ler a
  altura **viva** (`layout.size.y`), não o const `PANEL_H` — senão a janela nasce
  com a altura errada quando há módulos recolhidos.
- **Classic:** a skin Classic (`crates/orb-ui/src/skin/classic.rs`, 624x510,
  bitmaps do kit) não tem fileiras de módulos nem recolher — o collapse é
  Modern-only. O teste `the_classic_skin_has_the_modern_controls`
  (`classic.rs:676`) compara só `(id, kind)`; os ids novos (`rack.add`,
  `<sec>.collapse`, `fx_*`) precisam do mesmo filtro que hoje exclui `s3m_*` /
  `ondamoler.` / `mixer5.` (`classic.rs:686-693`), estendido com os novos
  prefixos — senão o teste quebra.

### 2.4 Foco (5 fileiras) — sem mudança

O foco continua 5 fileiras (`controller.rs:165`, `keys.rs:142-143` Up/Down).
Um módulo recolhido **não** é uma fileira de foco: se o foco estava nele quando
recolheu, o foco vai para a fileira visível mais próxima acima (regra a
implementar no toggle). As fileiras dos módulos extras (T9.2, expandidos)
também **não** entram no `rem_euclid(5)` nesta fase — o foco de teclado/editor
continua nas 5 fileiras originais, e o editor de um módulo extra abre-se pelo
menu, não por Ctrl/Cmd+E. Estender o foco para N fileiras é trabalho futuro
(depende das fileiras geradas existirem) e está fora deste plano; registar como
pergunta aberta (§11): o Elton pode esperar que ↓ percorra os módulos extras.

### 2.5 Testes

- Collapse de cada kind (303, 808, 909, sampler fixo, VSTi sem host — o slot
  vazio recolhe a barra): a fileira some da tabela gerada (só barra + nome +
  nível + botão), a altura viva cai 91 px por recolhido, os controles escondidos
  não recebem clique (clicar onde estava o knob não muda nada), o botão expande
  de volta, o foco migra se estava no módulo.
- `layout_has_every_control` vira parametrizado: 423 no caso-base (n=0 módulos,
  c=0 recolhidos) + controles dos módulos − controles escondidos por recolhido.
  O TSV commitado continua o caso-base.

---

## 3. Slot genérico de módulo com MIDI in + áudio out (o NOW)

### 3.1 O que existe no engine

- `ModuleInstance { spec, device: ModuleDevice, samples }` (`rack.rs:212-221`).
  `ModuleDevice` (`rack.rs:204-210`): `Channel(Box<dyn ChannelDevice>)` |
  `Insert(Box<dyn InsertEffect>)` | `Send(Box<dyn SendEffect>)` — os mesmos
  papéis do rack fixo.
- `ChannelDevice` (`frame/mod.rs:268-360`): `process(&mut bus, ctx)` (renderiza
  UM bloco de 64 frames para dentro de `bus`, sobrescrevendo-o),
  `process_split` (saídas próprias, task-300), `playing_pattern`,
  `patterns_mut`, `live_note_on/off/notes_off` (notas MIDI em modo parado,
  task-200), `gate/set_gate` (task-218), `set_drum_bank`, `sounding`.
- `InsertEffect` (`frame/mod.rs:455-474`): `process(bus)`, `process_stereo`,
  `update`. `SendEffect` (`frame/mod.rs:475-485`): `process(send, l, r)`.
- `Frame` (`frame/mod.rs:1047-1110`): `devices: Devices` (fixos), `modules`,
  `studio: Option<Studio>`, `bus: Block` (o bus de canal reutilizado), `seq:
  Sequencer`. `Frame::block_taps` (`frame/mod.rs:1305-1550`): por canal fixo
  (0..4): `process` → inserts roteados (`dist/pcf/comp` por `ch.routing`) →
  tap → send → pan/mix em `l/r`; depois o sampler (`studio.route_sampler`,
  `frame/mod.rs:1500-1514`), o delay partilhado, `studio.mix`, o compressor
  master, o ganho master.
- `Devices::implemented` (`frame/mod.rs:540-580`): constrói os fixos; `build_modules`
  (`rack.rs:216-276`) constrói os módulos do mesmo código (Tb303 novo, Tr808/909
  com o `SampleSet` resolvido, Pcf/Dist/Comp/Delay).
- `studio::Settings` (`studio/mod.rs:45-68`): o carrier do wire; `modules` é o
  último campo, `#[serde(default)]`, validado por `Settings::sanitize`
  (`studio/mod.rs:91-104`).

### 3.2 O que falta — a lista exata

1. **Os módulos não são sequenciados.** `Sequencer::tick` (`seq.rs:927`) só
   conhece os 4 dispositivos fixos (`Devices`, `song::Device`). Não há
   `pattern_bank` por slot, nem `Track` por módulo (as `TRAK` são 9, fixas:
   `rbs/src/lib.rs:1270-1280`). Um módulo 303 extra hoje não tem de onde tirar
   os seus passos. **Isto é a Fase 1, não este plano** — mas o slot genérico
   tem de ser desenhado para a receber: ver §3.4.
2. **Os módulos não são renderizados.** `Frame::block_taps` itera
   `self.state.channels` (4 fixos); `self.modules` nunca é tocado no loop.
   Falta o loop de módulos (§3.3).
3. **Não há entrada MIDI por módulo.** `ChannelDevice::live_note_on/off` existe
   mas só funciona com a música parada (`Engine::live_note`,
   `frame/mod.rs:1944-1962`, ignora enquanto toca) e só para os 4 fixos
   (`song::Device` → canal 0..3). Um VSTi precisa de notas **enquanto toca**,
   vindas do seu editor de pattern — um caminho novo (§3.4).
4. **Não há saída de áudio por módulo separada do bus partilhado.** O `Frame`
   tem UM `bus: Block` reutilizado por canal; um módulo que renderiza para o
   seu canal precisa do mesmo tratamento (renderizar no `bus`, passar o seu
   dedicado, misturar). Não é preciso um bus por módulo — reutilizar o `bus`
   do frame no loop de módulos, como o loop fixo faz.
5. **O sampler extra não tem casa.** `build_modules` pula `Sampler`
   (`rack.rs:230`); um segundo `Studio` por instância não existe
   (`Frame.studio` é `Option<Box<Studio>>`, singular). O slot genérico cobre
   303/808/909/VSTi; o sampler extra fica para a Fase 1 (o item 3-M4T1C do menu
   fica desabilitado até lá, §1.6).

### 3.3 A API mínima (proposta)

No `rack.rs`, ao lado de `ModuleInstance`:

```rust
/// Uma nota MIDI com o seu tempo dentro do bloco, para um módulo.
/// Reutiliza orb_player::midi::Message (NoteOn/NoteOff) — ver §3.5.
pub struct MidiEvent {
    pub frame: u32,              // 0..64, o frame do bloco em que a nota cai
    pub message: orb_player::midi::Message, // só NoteOn/NoteOff entram aqui
}

/// O que um módulo genérico precisa para além do device: a sua fila de MIDI
/// (escrita pela UI, lida pelo áudio) e o seu canal de mistura.
pub struct ModuleSlot {
    pub instance: ModuleInstance,
    pub midi: crossbeam_queue::SegQueue<MidiEvent>, // SPSC, sem alocação no áudio
    pub channel: u8,             // índice do strip do mixer (4..; os fixos são 0..4)
    pub dedicated_fx: Option<DedicatedFxState>,    // §5
}
```

Notas de desenho (cada uma é uma decisão a confirmar na implementação):

- **Fila, não chamada direta.** A UI (editor de pattern) e o áudio vivem em
  threads diferentes; o engine já usa esse padrão (o `Link`/`Player` drena
  `Command`s; `Frame::set_modules` é no-op quando a lista não muda para não
  realocar no áudio). A fila tem de ser lock-free, bounded e sem alocação no
  `process` — `crossbeam_queue::SegQueue` é o candidato (verificar se já está
  no `Cargo.lock`; se não, `std::sync::mpsc` **não** serve no caminho de áudio
  por alocar/lockar — usar um ring buffer SPSC próprio, como o `wire.rs` do
  player faz para os comandos). A fila é drenada **uma vez por bloco**, no
  início do loop do módulo, e os eventos com `frame` dentro do bloco são
  aplicados por ordem de frame; eventos atrasados (frame < 0) tocam no frame 0
  do bloco seguinte — documentar, não tentar compensar.
- **Onde o MIDI entra no device.** Duas vias, e é preciso escolher UMA por kind:
  (a) para os kinds nativos (303/808/909): as notas do editor de pattern do
  módulo **não** vão por `live_note_*` (só parado) — vão pelo **sequenciador**
  da Fase 1 (o pattern do módulo vira passos, como os fixos). O slot genérico
  só precisa da fila para o VSTi; (b) para o VSTi: a fila alimenta o host VST3
  (§7), que traduz `Message::NoteOn/Off` em eventos VST3 (`Event::NoteOn/Off`
  do bus de eventos). **Decisão: a fila existe no slot para todos, mas só o
  VSTi a consome na Fase 1; os nativos consomem-na só em modo parado, via
  `live_note_*`, para audição no editor (preview de nota).** Isto evita dois
  caminhos de nota no engine.
- **Áudio out.** `ModuleSlot` não precisa de buffer próprio: o loop de módulos
  em `Frame::block_taps` faz, por módulo `Channel`:
  1. `device.process(&mut self.bus, &ctx)` (o bus do frame, como os fixos);
  2. inserts do rack dedicado, se houver (§5), em série no `bus`;
  3. tap (ReWire/task-300: o tap do módulo é `taps[4 + i]` — estender `Taps`);
  4. send + pan/mix em `l/r` com o `MixerState` do canal do módulo
     (estender `state.channels` de 4 para 4+N, ou um `module_channels` paralelo —
     ver §3.4; o `mixer_update` em `frame/mod.rs:1224-1280` hoje itera 4 canais).
- **Ordem no bloco.** Os módulos soam **depois** dos 4 fixos e **antes** do
  sampler/delay partilhado? Ou intercalados por ordem do rack? Decisão: **por
  ordem do rack** (a lista `App.modules` é a ordem; os fixos são os 4 primeiros
  canais). Justificação: o utilizador ordena o rack e espera que o som siga a
  ordem; mas o loop fixo atual é 0..4 e o sampler vem depois — mudar a ordem dos
  fixos entre si quebraria o bit-exact. Concretamente: fixos 0..4 na ordem atual,
  depois os módulos na ordem da lista, depois sampler → delay → master. Os
  inserts partilhados (dist/pcf/comp) continuam a ser os mesmos objetos para
  fixos e módulos (o `ch.routing` por canal decide) — **não** duplicar os
  inserts partilhados por módulo.

### 3.4 O que a Fase 1 ainda tem de fazer (fora deste plano, mas o slot prepara)

- `Sequencer`: um `pattern_bank` por slot (o `RACK` chunk mapeia slot → banco;
  `memory/t9-rack.md` T9.1/T9.3). Hoje `link.patterns()` é `[Vec<u8>; 4]`
  (`link.rs:687`) e `link.pattern(row, p)` indexa 0..4 — o VSTi **não** pode usar
  o `Link` para os seus patterns; as notas do plugin vivem no `App` (§4) e
  chegam ao engine por um `Command` novo (ver §4.4), não pelo `Link`.
- `MixerState.channels`: de `[Channel; 4]` para N (ou um vec paralelo de canais
  de módulo com o mesmo `mixer_update`). O `MIXR` do `.rbs` continua com 4
  canais — os canais dos módulos **não** vão para o `MIXR`; vão para o chunk do
  §8 (nível/pan por módulo). Um `.rbse` sem esses dados usa os defaults (nível
  800, pan 500 — os mesmos defaults do `Panel::new`, `model.rs:488-495`).
- `song::Device`: o enum de dispositivos fixos não ganha variantes para módulos
  (os módulos endereçam-se por `id: u32`, não por `Device`); `Engine::live_note`
  continua só para os fixos.

### 3.5 Que representação de evento MIDI reutilizar

**`orb_player::midi::Message`** (`crates/orb-player/src/midi.rs:54-100`):
`NoteOn { channel, note, velocity }`, `NoteOff { channel, note, velocity }`,
mais CC/Program/PitchBend/System/RealTime. Já existe, já é testada, já é o que
o `Parser` produz e o `MidiRouter` consome. **Reutilizar, não criar outra.**
Regras de uso no slot:
- Só `NoteOn`/`NoteOff` entram na fila do módulo (o resto é filtrado na UI);
  `NoteOn` com velocity 0 é note-off (a convenção já usada em
  `Engine::live_note`, `frame/mod.rs:1944-1962`, e em `docs/midi.md` §5.5).
- `channel`: o canal MIDI do módulo (0 por defeito; o editor de pattern do
  plugin escreve sempre o canal 0; um futuro "canal por módulo" é outro `Decide`).
- **Não** reutilizar `MidiRouter`/`StandardMapping` para as notas do pattern:
  o router mapeia entrada externa para **controles do painel** (`Action`,
  `midi.rs:223-278`) e relógio; as notas do pattern não são entrada externa nem
  movem o painel — vão diretas da UI para a fila do módulo. O `Parser` só é
  reutilizado se um dia se aceitar MIDI externo por módulo (fora do âmbito).
- A conversão pattern → `Message` vive na UI (§4.4), não no engine: o engine
  recebe eventos prontos e não sabe o que é um pattern de plugin.

### 3.6 Testes (engine, `crates/orb-engine`)

- `ModuleSlot` com fila: enfileirar NoteOn/NoteOff fora do áudio, drenar no
  bloco, a ordem por `frame` é respeitada; fila cheia descarta sem bloquear
  (contar descartes — nunca alocar nem bloquear no áudio).
- Um módulo 303 construído por `build_modules` renderiza no loop novo e o seu
  áudio chega a `l/r` (com o pattern vazio / silencioso, o bus é zero — o teste
  afirma a mistura, não o som: usar um `Silent` substituído por um device de
  teste que escreve uma constante, como `frame/tests.rs:18-48` faz).
- Sem módulos, `Frame::block_taps` é byte-idêntico (`corpus_golden` verde).
- O `set_modules` no-op continua: trocar só o pattern do plugin não reconstrói
  os módulos (a fila é o canal; a lista de specs não muda).

---

## 4. Editor de pattern por plugin

### 4.1 Como funcionam os editores existentes

- **303** (`crates/orb-ui/src/pattern_editor.rs`, 981 linhas): janela flutuante
  (`egui::Window`, via `editor_frame::show_window`, `editor_frame.rs:150-230`):
  título "303-1 Pattern Editor" / "303-2 Pattern Editor", `guess: vec2(480, 340)`
  (`pattern_editor.rs:615`), nem redimensionável nem colapsável
  (`editor_frame.rs:175-180`), lugar guardado nas settings
  (`settings.pattern_editor_303_1_pos`, `pattern_editor.rs:596-600`). Grade de
  16 passos × 13 pitches (piano roll, `PITCHES = 13`, `pattern_editor.rs:39`),
  4 fileiras de flags (Up/Down/Accent/Slide), botões de banco, número do pattern
  com setas, Copy/Paste/Clear, Length, Shuffle, Shift, Transpose. Estado em
  `App.editors: [Editor; 2]` (`app.rs:173-176`); abrir: `App::open_pattern_editor(k)`
  (`pattern_editor.rs:340-353`, nada sem link); foco: `App.editor_focus`
  (`app.rs:179-182`); cada mudança é **uma escrita inteira do pattern** via
  `App::write_pattern` (`menu.rs:1571-1596` → `Link::set_pattern`, msg 41 sub 44
  para o engine; Undo de um nível; um drag é uma mudança).
  Funções puras sobre os bytes do pattern (`with_note`, `with_pause`, `with_flag`,
  `shifted`, `transposed`, `pattern_editor.rs:100-180`); `Act` é o que a janela
  pede, `App::editor_act` (`pattern_editor.rs:437`) executa.
- **808/909** (`crates/orb-ui/src/drum_editor.rs`): o mesmo frame (`editor_frame`),
  `guess: vec2(520, 385/360)` (`drum_editor.rs:837`); `DrumEditor { open, pattern,
  entry, win: Placing, gesture, … }` (`drum_editor.rs:540-570`); grade de 12
  colunas (instrumentos) × 16 passos + fileira AC; `Machine` enum
  (`drum_editor.rs:53`) com `menu_item()`, `title()`, `salt()`; abrir:
  `App::open_drum_editor(m)` (`drum_editor.rs:610-622`).
- **Frame partilhado** (`editor_frame.rs`): `Placing` (3 frames de colocação,
  `PLACE_FRAMES = 3`, `editor_frame.rs:24`), `show_window` (coloca no lugar
  guardado ou centrado, traz para a frente, guarda o lugar ao largar),
  geometria da grade (`CELL_W = 22`, `CELL_H = 19`, `KEY_W = 66`,
  `ARROW = (24, 20)`, `HEAD_H = 14`, `SPLIT_H = 9`), `cell_at`/`cell_rect`/
  `step_pattern` (A1..D8). Cada editor acrescenta só as suas fileiras, células e
  o que um clique nelas faz.
- **Regra T9.3** (`memory/t9-rack.md`): "new instruments ship with their editor
  or the rack refuses the slot" — o editor do plugin é condição de aceitação do
  slot VSTi, não um extra.

### 4.2 O editor do plugin — o que reutiliza e o que é novo

**Reutiliza:** `editor_frame::show_window` + `Placing` (colocação, frente,
lugar guardado — guardar por `id` do módulo nas settings, como os 303 fazem);
a geometria da grade (`CELL_W/CELL_H/KEY_W`, `cell_at/cell_rect`); o padrão
`Act` + `App::*_act` (a janela pede, o App executa); o padrão Copy/Paste/Clear/
Length/Shift/Transpose (adaptado a notas MIDI); o padrão de Undo de um nível
(`menu.rs:1571`, `write_pattern` — mas ver §4.3: o Undo do plugin não pode usar
o `Undo { row, pattern, bytes }` dos fixos).

**Novo:** um ficheiro `crates/orb-ui/src/plugin_editor.rs` (a criar), com:

```rust
/// Uma nota do pattern de um plugin: o passo, a nota MIDI, a velocidade, a
/// duração em passos (1 = uma semicolcheia; 0 = até ao próximo note-off).
pub struct PluginNote { pub step: u8, pub note: u8, pub velocity: u8, pub len: u8 }

/// Um pattern de plugin: 16 passos (1..=16 de comprimento, como os 303),
/// as notas por passo; vazio = silêncio.
pub struct PluginPattern {
    pub length: u8,                 // 1..=16
    pub notes: Vec<PluginNote>,     // ordenado por (step, note)
    pub shuffle: bool,              // reutiliza o shuffle do transporte? ver §4.3
}

/// O editor de uma instância: a janela + qual pattern mostra (0..=31, como A1..D8).
pub struct PluginEditor { pub open: bool, pub pattern: u8, pub win: Placing, … }
```

- **Grade:** piano roll 16 passos × 128 notas é inutilizável; usar a janela de
  **2 oitavas + scroll** ou, melhor, a gama do piano roll da 303 estendida:
  mostrar 2 oitavas (24 semitons, C2..B3 por defeito) com setas de oitava
  (reutilizar o `Number` + setas do `editor_frame`). A gama visível é estado da
  janela, não do pattern. As células são (passo, nota); um clique põe uma nota
  (velocity 100 por defeito), clicar numa nota existente apaga-a; arrastar pinta;
  velocity edita-se com Shift+arrastar vertical (a decidir na implementação;
  registar). Duração: por agora `len = 1` sempre (nota dura um passo; o
  note-off vai no passo seguinte) — **não** inventar notas ligadas nesta fase;
  a duração por nota é trabalho futuro e mudaria o chunk (§8).
- **Quantos patterns por plugin:** 32 (A1..D8), como os fixos — o seletor de
  pattern (número + setas + bancos A-D) é copiado do `editor_frame`
  (`step_pattern`). Só o pattern selecionado soa (o transporte escolhe-o, como
  nos fixos: o `Panel.rows[r].pattern` tem equivalente por módulo — ver §4.3).
- **Título da janela:** "VSTi — \<nome\> Pattern Editor" (o nome de exibição do
  módulo, §8). O `salt` do id da janela inclui o id do módulo
  (`egui::Id::unique(("plugin_editor", id))`), para dois plugins não partilharem
  a janela.
- **Sem host, sem editor?** Não: o editor abre e edita **mesmo sem o host VST3**
  (as notas guardam-se no `.rbse`); o que não existe sem host é o som. O editor
  mostra "No VST3 host yet — notes are saved, sound comes in the next phase" na
  barra de estado. Isto é importante: o trabalho de pattern não se perde à espera
  do host.

### 4.3 Onde vivem as notas (modelo + engine)

- **Modelo (UI):** `App.plugin_patterns: HashMap<u32, [PluginPattern; 32]>`
  (id do módulo → 32 patterns; `HashMap` porque os ids são esparsos; o array de
  32 é o mesmo tamanho dos bancos dos fixos). O pattern **selecionado** por
  módulo vive em `App.plugin_selected: HashMap<u32, u8>` (ou um campo no
  `PluginEditor` + um `selected` no `App` — o editor mostra o selecionado, como
  `editor_follow` faz para os 303, `pattern_editor.rs:424-428`).
- **Engine:** as notas **não** vivem no `Frame` como dados de pattern. O engine
  recebe-as como **eventos MIDI na fila do slot** (§3.3), gerados na UI a cada
  mudança de pattern selecionado / a cada passo do transporte. Porquê não guardar
  o pattern no engine? Porque o engine não tem sequenciador de módulos (Fase 1,
  §3.4) e duplicar o pattern nos dois lados criaria duas fontes de verdade. A
  UI é a fonte; o engine é o sumidouro de eventos.
- **Mas então quem dispara as notas enquanto toca?** A UI, a cada frame, a partir
  do `Snapshot` do player (posição/barra/passo — o `Snapshot` já carrega o passo
  a tocar para os 303/808/909 e o sampler: `playing_step*` em `model.rs:295-310`,
  alimentado por `link.sync`). O `App::show` já corre a cada frame; um
  `plugin_notes_frame()` novo: lê o passo atual do transporte, compara com o
  último passo emitido por módulo, e para cada nota do pattern selecionado cujo
  `step == passo atual` enfileira `NoteOn` (+ o `NoteOff` correspondente no passo
  seguinte, ou no fim da duração) na fila do módulo — **via um `Command` novo**
  (ver §4.4), não por acesso direto ao `Frame` (a UI nunca toca no áudio).
  **Risco aberto** (§11): a UI corre a ~60 Hz e o passo a 120 BPM dura 125 ms —
  chega; mas a 999 BPM o passo dura 15 ms e a UI pode saltar um passo. A solução
  correta (Fase 1) é o sequenciador do engine disparar as notas; a solução desta
  fase é a UI com um **relógio de passos por módulo** que emite todas as notas
  dos passos atravessados desde o último frame (nunca saltar), aceitando jitter
  de um frame. Documentar o limite: o timing é de UI nesta fase, não de
  sample-accurate.
- **Undo:** um nível, como os fixos, mas com um `Undo` próprio
  (`PluginUndo { module: u32, pattern: u8, notes: Vec<PluginNote>, what }`) —
  o `Undo` existente (`menu.rs:180-193`) tem `row: usize, pattern: u8, bytes:
  Vec<u8>` e assume fileiras fixas; estendê-lo com um enum seria contaminar o
  caminho dos fixos. Um `plugin_undo: Option<PluginUndo>` separado no `App`,
  com o item Edit > Undo a mostrar o nome certo, é mais limpo. A decidir na
  implementação; registar.

### 4.4 O fluxo completo

```
editor (clique na grade)
  → PluginAct (NoteDown/NoteMove/Erase/Length/…)
  → App::plugin_editor_act(id, act)          [plugin_editor.rs, novo]
  → App.plugin_patterns[id][p] muda; doc.modified = true
  → App::plugin_notes_frame() (a cada frame, se a tocar)
      → para cada nota do passo atual: Command::ModuleMidi { id, events }
  → Link::send_extension / Player drain
  → Frame::set_modules? NÃO — a fila do slot (o Command entrega os eventos
    à fila; ver §3.3) — o Command novo é:
      Command::ModuleMidi { module: u32, events: Vec<TimedMidi> }
    com wire code novo (o wire já tem códigos 34..36 para o Studio;
    o próximo livre é o 37 — confirmar em wire.rs antes de escrever)
  → Frame (áudio): drena a fila do slot no início do bloco
  → host VST3 (§7): Message → evento VST3 → process → áudio estéreo
  → ModuleSlot: áudio no bus do frame → dedicado (§5) se houver → canal/mix
  → Master (delay partilhado → comp master → ganho master)
  → exportação (o Master, como sempre)
```

**Sem host (esta fase):** o `Command::ModuleMidi` chega ao engine, a fila do
slot enche, mas não há consumidor — o `Frame` drena e **descarta** (contando
descartes, sem falhar). O teste do fluxo (§9) usa um device de teste no lugar
do host (um `ChannelDevice` que regista as notas recebidas), para provar o
caminho sem o VST3.

### 4.5 Persistência das notas — ver §8

Resumo: vão para o chunk novo `RPLG` (ou dentro do `RACK` v2 — decisão no §8),
por instância, 32 patterns × notas. Sem o chunk, o plugin tem patterns vazios.

---

## 5. Rack de FX dedicado — roteamento no engine

### 5.1 Como o sinal anda hoje

`Frame::block_taps` (`frame/mod.rs:1305-1550`), por canal fixo c (0..4):
1. `devices.channels[c].process(bus)` — o instrumento enche o `bus`.
2. Inserts **partilhados** roteados por `ch.routing` (`mixer_update`,
   `frame/mod.rs:1224-1280`): `(dist, pcf, comp)` na ordem dist → pcf → comp
   (`frame/mod.rs:1425-1436`), cada um `InsertEffect::process(bus)`. Os
   inserts são **objetos únicos partilhados** por todos os canais (o `Devices`
   tem um `dist`, um `pcf`, um `comp`); o que muda por canal é só o roteamento
   (o botão do mixer). Isto é o DSP do original e **não muda**.
3. Tap, send (`ch.send`), pan/mix em `l/r`.
4. Depois dos 4 canais: sampler (`studio.route_sampler`), delay partilhado
   (`devices.delay.process(send, l, r)`), `studio.mix`, compressor master
   (`process_stereo`, só se `master_comp`), ganho master.

O sampler é a exceção que prova o molde: o seu `Bus::route`
(`studio/bus.rs:170-176`) corre **primeiro** os seus próprios inserts
(`own_pcf.process`, `own_delay.process`) no `dry` do bus, **depois** os
inserts partilhados (espelhos `[Distortion; 2]`, `[Pcf; 2]`, `[Compressor; 2]`
em `bus.rs:131-149` — espelhos por lado, não DSP novo). A ordem dentro do
sampler é own_pcf → own_delay → (dist → pcf → comp partilhados).

### 5.2 O que muda — por dono, em série, antes do Master

Novo tipo no engine (`crates/orb-engine/src/studio/dedicated.rs`, a criar —
ou em `rack.rs`, a decidir; recomendação: ficheiro próprio, como `s3m_fx.rs`):

```rust
pub struct DedicatedFxSettings {           // serde, #[serde(default)]
    pub pcf: OwnPcfSettings,               // reutilizar bus.rs:35 (freq/q/amt/dec/mode/pattern)
    pub delay: OwnDelaySettings,           // reutilizar bus.rs:56 (+ triplet, Task 2)
    pub dist: OwnDistSettings,             // NOVO: amount, shape (os params do Distortion)
    pub comp: OwnCompSettings,             // NOVO: ratio, threshold (os params do Compressor)
}
pub struct DedicatedFxState {              // o estado por dono, no Frame
    pub pcf: OwnPcf, pub delay: OwnDelay,
    pub dist: [Distortion; 2], pub comp: [Compressor; 2],  // espelhos, como o sampler
}
```

- **Ordem dentro do rack dedicado (decisão a confirmar pelo Elton, §10.2 do
  plano da skin): PCF → Delay → Dist → Comp** (esquerda → direita na faixa).
  Justificação: é a ordem do sampler (own_pcf → own_delay) estendida com
  Dist → Comp depois; e **nunca reordenar own_pcf → own_delay do sampler**
  (mudaria o som de músicas que já usam S·PCF/S·DLY).
- **Onde vive o estado:** por dono, no `Frame` — `HashMap<Owner, DedicatedFxState>`
  (ou um `Vec` paralelo a `modules` + um mapa para os 4 fixos + sampler; a
  forma exata é da implementação; o requisito é: o estado é por dono, não
  global, e sobrevive a `set_modules` quando a lista não muda — o estado é
  criado com o módulo e destruído com ele, nunca reconstruído por uma troca de
  settings que não toque nos módulos).
- **Onde vive a settings:** `studio::Settings` ganha um campo novo
  (`dedicated: Vec<DedicatedFxSpec>` — ver §8 para o formato; `#[serde(default)]`,
  validado por `sanitize()`, como `SamplerBusSettings::sanitize`,
  `bus.rs:99-113`). O wire carrega `Settings` como JSON — o campo novo vai para
  o fim, como `modules` (`studio/mod.rs:68`), e a web/herda de graça.
- **O caminho novo no `block_taps`:** depois do passo 1 (o instrumento enche o
  `bus`) e **antes** dos inserts partilhados, se o dono tem rack dedicado:
  `dedicated.process(bus, settings, frames_per_step)` (pcf → delay → dist →
  comp, cada um no `bus` em série). Depois, o resto é igual: os inserts
  partilhados continuam a aplicar-se (o roteamento do mixer não muda — decisão
  (i) do plano da skin §10.4 item 5: os botões do canal continuam no Master;
  a alternativa (ii) — os botões passarem a endereçar o dedicado — muda a
  semântica de um controle existente e é um `Decide` para o Elton).
- **Dist/Comp por instrumento é trabalho novo** (o sampler só tem own_pcf/
  own_delay): mas **não é DSP novo** — reutilizar `dist::Distortion` e
  `comp::Compressor` como espelhos por lado, exatamente como o `Bus` do sampler
  já faz (`bus.rs:132-149`). O que é novo é a settings (amount/shape,
  ratio/threshold nas escalas do protocolo) e a instância por dono.
- **O sampler é um caso especial:** o rack dedicado DO SAMPLER é `own_pcf` +
  `own_delay` (já existem, nas placas Task 2) + `own_dist` + `own_comp` (novos).
  As placas Task 2 (`s3m_pcf`/`s3m_delay`, plano da skin §5.2) **são** o embrião
  do rack dedicado do sampler — hoje dentro da fileira; no passo do rack
  dedicado mudam-se para a faixa abaixo da fileira (ids `s3m_pcf.*` /
  `s3m_delay.*` **não** mudam, só a origem) e ganham `s3m_dist`/`s3m_comp`.
  A Task 2 **não** vai já para a faixa (está decidida in-row); a dupla-mudança
  é custo aceite (plano da skin §10.4 item 4).
- **Sem rack dedicado:** o caminho é byte-idêntico ao de hoje **por construção**
  (nenhum insert novo no caminho). O `corpus_golden` prova-o.

### 5.3 UI do rack dedicado (resumo — o detalhe geométrico é do plano da skin)

- Secções `fx_<dono>_pcf|delay|dist|comp` (plano da skin §10.3), controlos com
  os **mesmos nomes** do Master (`freq/q/amt/dec`, `steps/triplet/pan/feedback`,
  `amount/shape`, `ratio/threshold`, `on`, `meter`, `pattern`, `gr1..9`) —
  ex.: `fx_tr808_pcf.freq`. O modelo casa por `(secção, nome)` como `s3m_*` hoje.
- `Panel::new` (`model.rs:433-515`): braços por dono com os defaults do Master
  (faders PCF: ver Task 2 — 0/550/999/300, `FADER_MAX = 999`, não 1000);
  `set_fader`/`set_knob`/`set_switch` por dono emitem `StudioUiEvent::Edit`
  (como o braço `s3m` em `model.rs:666-672,715`); `behavior::switch_position`
  (`behavior.rs:113-119`) estende o caso especial `pcf.mode` para
  `fx_*_pcf.mode`.
- Add/remove pelo menu do módulo (§1.4); o rótulo "FX — \<dono\>" é `bg`, não
  controle (plano da skin §10.2-10.3).
- Contagens: **35 controlos por rack** (PCF 10 + Delay 8 + Dist 4 + Comp 13);
  switches 12 + 2n (base 12 pós-Task 2).

### 5.4 Testes (engine + UI)

- 808 com dedicado: o sinal passa **só** pelo dedicado e depois pelo Master
  (teste com `OwnPcf`/`OwnDelay` com settings que mudam o som de forma
  mensurável + `Distortion`/`Compressor` com amount/ratio não-default; afirmar
  que o Master sozinho não produz o mesmo).
- 808 sem dedicado: direto ao Master (byte-idêntico ao corpus).
- A exportação completa passa pelo Master nos dois casos.
- `.rbse` round-trip (§8): guardar com dedicados, recarregar, cada instância
  mantém o rack e as settings.

---

## 6. Dimensionamento do slot VSTi

### 6.1 O que existe hoje em dimensionamento

- `View::fit` / `fit_size` (`app.rs:48-68`): o painel é uma forma fixa
  (`PANEL_W` × `PANEL_H`, 624×625 hoje, 624×740 no plano da skin); a escala é
  `min(avail.w/size.x, avail.h/size.y)`; o painel é letterboxed (centrado, com
  desk à volta). **Tudo é um retângulo de proporção fixa.**
- `embed.rs:249-275`: `window_height(width)` (altura exata do fit:
  `((w − 2·MARGIN_X) · PANEL_H/PANEL_W).round() + MENU_H + 2·MARGIN_Y`) e
  `corner_size(desired)` (o canto de resize pede o fit exato do painel).
- `orb-plugin/src/editor.rs:54-55`: `DEFAULT_SIZE = (PANEL_W + 2·MARGIN_X,
  PANEL_H + MENU_H + 2·MARGIN_Y)` = 656×647 hoje; `resize_hint()` (qualquer
  tamanho ≥ 536×485, sem proporção) e `adjust_logical` (aceita o tamanho do
  host, letterbox dentro — a decisão da task-234, documentada em
  `editor.rs:82-105`: responder com outro tamanho quebrou o Live/Bitwig/REAPER).
- `orb-ui-art/src/layout.rs:20-21`: `PANEL_W/PANEL_H` consts; `layout(parts)`
  (`layout.rs:207`) constrói o `Layout` com um `Builder` de origens fixas.
- **Não existe nenhum slot de largura/altura variável no repo.** Não há scroll
  horizontal em lado nenhum da UI (o `browser.rs` tem scroll vertical de lista;
  nada de scroll de painel). Não há nenhuma `ScrollArea` de egui no app.
- O editor do **plugin** (o lado inverso — o nosso plugin dentro de um host)
  já resolveu o problema espelhado: o host dá um tamanho qualquer, o nosso
  editor aceita-o e faz letterbox (`adjust_logical`, `editor.rs:82-105`).

### 6.2 O que tem de mudar para um slot de largura/altura variável

1. **A altura do painel deixa de ser const** — já decidido no §2.3 (cursor de Y
   + tabela gerada em runtime). O slot VSTi contribui com a sua altura para o
   cursor: altura da banda = altura do editor do plugin (+ barra do módulo).
   Sem editor carregado (VSTi sem plugin escolhido, ou host ainda inexistente):
   a banda tem a altura de uma fileira normal (115 px) com um placeholder
   ("No plugin loaded — right-click → Load plugin…").
2. **A largura é o problema maior.** Tudo no plano assume painel de 624 px de
   largura. Um editor de plugin com 800 px de largura não cabe. A decisão
   aprovada: **limite + rolagem horizontal**. Concretamente:
   - Limite: a largura do slot é `min(largura do editor, LARGURA_MAX)`, onde
     `LARGURA_MAX` é a largura interior do painel (592 px, x 16..608 — a mesma
     medida do plano da skin §4.1). Editores mais largos são cortados e roláveis.
   - Rolagem: uma `egui::ScrollArea::horizontal()` **dentro da banda do slot**,
     só para o conteúdo do editor do plugin (não para o painel). O resto do
     painel não rola. A barra de scroll é egui nativa (o tema escuro do app
     aplica-se; não inventar scroll próprio).
   - **O editor do plugin não é pintado pela skin**: é uma janela nativa do
     plugin (HWND/NSView/X11 — §7) embebida num retângulo da banda. A rolagem
     horizontal move o retângulo (o host reposiciona a janela nativa); a
     pintura egui por cima não existe. Isto é o ponto mais delicado da
     implementação e é o motivo pelo qual o slot mecânico (§6.3) vem **antes**
     do host (§7): o slot tem de existir e ser testável com um editor falso.
3. **O `Layout` precisa de uma banda de largura variável.** Hoje cada `Ctl` tem
   `(x, y, w, h)` fixos na tabela. O slot VSTi precisa de: `(x, y, w, h)` da
   banda + `editor_w` (a largura pedida) + `scroll_x` (o deslocamento atual).
   Proposta: o `Ctl` do slot é um kind novo (`"vsti"`, secção `vsti_<id>`) com
   `w = min(editor_w, 592)` e um param `editor_w=` na tabela gerada em runtime;
   o `scroll_x` vive no `App` (estado de UI, não persistido). O hit-test do
   slot usa `x + scroll_x`.
4. **A altura do editor pode mudar em runtime** (o plugin pede resize via
   `IPlugView::onSize` / `setSize`). O host (§7) tem de propagar o resize para
   o `App` (invalidar o layout, como o collapse) — com debounce (um resize por
   frame no máximo; sem ele, o Live/Bitwig pedem resize a cada evento do rato,
   a lição da task-234 em `editor.rs:82-105`).

### 6.3 Slot mecânico sem plugin real (o que se faz nesta fase)

- Um `VstiSlot` falso (mock) no engine + na UI: um retângulo com a largura e a
  altura pedidas (configuráveis por teste), sem DSP, que prova: a banda cresce,
  o limite corta, a rolagem move o conteúdo, o collapse encolhe para 24 px, o
  layout invalida-se. **Sem isto, o §7 não tem onde embebeder.**
- O `MIN_WINDOW_W/H` (`layout.rs:17-18`, 536×485) não muda: os editores de
  pattern (461 de altura) continuam a ser o caso maior; um slot VSTi alto
  empurra a janela, não o mínimo.
- `controls_are_inside_the_panel` (`art.rs:83`) passa a receber a lista de
  módulos (a altura é a da tabela gerada, não o const) — já previsto no plano
  da skin §10.6 item 4.

### 6.4 Perguntas abertas de dimensionamento (§11)

- O limite é 592 px (a largura interior) ou o painel alarga? (Recomendação:
  592 — alargar o painel muda `PANEL_W`, `View::fit`, `MIN_WINDOW_W`, o editor
  do plugin e todos os testes com o literal 624; o plano da skin §4.4 já
  rejeitou alargar para os 5 canais de mixer pelo mesmo motivo.)
- A rolagem horizontal é só do editor ou da banda inteira (incluindo a barra do
  módulo)? Recomendação: só do editor; a barra (nome/nível/collapse) fica fixa.

---

## 7. Host VST3 — FUTURO, só desenho (não implementar)

> Esta secção é o desenho a colar em `memory/t9-rack.md` + ROADMAP como trabalho
> futuro. **Nada aqui se implementa nesta fase.** A base pronta agora é o §3
> (slot genérico MIDI in + áudio out) + §5 (roteamento).

### 7.1 O que o repo já tem do lado plugin (não confundir com host)

- `crates/orb-plugin`: `nice-plug 0.4.2` (features `vst3`, `editor`), o fork
  comunitário do nih-plug; as bindings VST3 são o crate `vst3` (o `nice-plug`
  usa-o; `orb-plugin` só o tem em dev-dependencies, `vst3 0.3.0`, para os testes
  de exportação em `tests/exports.rs`, que carregam a biblioteca construída como
  um host faria). `OrbPlugin` implementa `Plugin` + `Vst3Plugin`
  (`lib.rs:158-291`), `VST3_CLASS_ID` (`lib.rs:47`), estado em `instance.rs`
  (`STATE_VERSION`, `filter_state`/`migrate_state`), `docs/plugin.md` §5 (o
  estado: parâmetros por id + documento JSON + `remote_*` + `routing`).
- **Nada disto é um host.** O `nice-plug` não tem API de host; o `vst3` é só as
  bindings cruas (COM-like, `IPluginFactory`, `IComponent`, `IAudioProcessor`,
  `IEditController`, `IPlugView`). O host tem de ser construído sobre o `vst3`
  diretamente, ou sobre uma biblioteca de host.

### 7.2 Levantamento de bibliotecas de host VST3 em Rust (pesquisa web, 2026-12-03)

Verificado por pesquisa na web nesta sessão (não por código corrido — nenhum
crate foi adicionado nem compilado):

| Crate / projeto | O que é | Veredito para OpenRB-338 |
|---|---|---|
| **`vst3-host`** (crates.io / docs.rs) | Biblioteca Rust para hospedar VST3: `simple::load_plugin(path)` + `play` / `process_audio` com `AudioBuffers` próprios, MIDI (`send_midi_note`, `MidiChannel`), `Vst3Host::builder()` (sample rate, block size, `with_process_isolation`, scan paths, `discover_plugins_safe`), módulo `embed` ("Embed a plugin editor inside a host window (e.g. an egui/eframe window), as an alternative to the standalone `PluginWindow`"). | **Primeiro candidato.** É o único host VST3 Rust com API simples + embed + isolamento opcional. A verificar antes de adotar: versão e manutenção, licença, se o `embed` cobre egui 0.37 + baseview/wgpu (o nosso editor usa `nice-plug-egui`), se o `process_audio` aceita o nosso bloco de 64 frames a 44,1 kHz, e se a nota "correctness-first, not yet lock-free/real-time-tuned" do áudio invalida o uso no nosso callback (ver §7.6). |
| **`vst3`** (0.3.0, já no `Cargo.lock` via `orb-plugin` dev-deps) | Só as bindings cruas da API C++ do VST3 (Steinberg, MIT desde 2025). | Plano B: construir o host à mão sobre ele (mais trabalho, controlo total, sem dependência externa de host). É o que os testes de exportação já usam para carregar o nosso plugin. |
| **`vst-audio` / `vst-audio-worker`** | Hospeda VST2 e VST3 em processos separados (worker por plugin, IPC de áudio com limites, editor nativo no worker, `Host::new(worker_path)` + `spawn_async`). Testes em Windows/macOS/Linux + 4 GUIs (egui incluído). | Candidato se o isolamento de processo for requisito (um plugin que crasha não derruba o app). Custo: um executável worker a distribuir + protocolo IPC; e "Native editor embedding inside an application's window is a separate, platform-specific capability" — ou seja, o editor embebido **não** vem incluído. |
| **Summoner** (Signals & Sorcery, `summoner-plugin-host`) | Host VST3/AU fora de processo, com supervisão; ainda **"In preparation"**, crates noutro repositório, API ilustrativa não final. | Observar, não adotar agora (imaturo). |
| **nih-plug / `clack`** | Frameworks para **criar** plugins, não para hospedar. O `nih-plug` tem `vst3` por baixo mas não expõe host. | Não servem como host. |

**Recomendação:** avaliar `vst3-host` primeiro (spike: carregar um VST3 de teste,
processar um bloco de 64 frames, embebeder o editor numa janela egui de teste);
se o `embed` ou o realtime não servirem, cair para o `vst3` cru. Registar a
avaliação como spike no backlog antes de escrever o host. **Nota:** existe uma
pesquisa concorrente de DAWs no GitHub com hospedagem VST3 (mencionada no
`MEMORY.md` como `memory/vst3-host-pesquisa.md`); **esse ficheiro não existe
neste checkout no HEAD `8ebc71a`** (verificado por leitura direta — o ficheiro
não foi encontrado). Se ele pousar depois, confrontar com esta tabela e ficar
com a avaliação mais recente; não duplicar o trabalho.

### 7.3 Carregar um `.vst3` (layout do bundle por plataforma)

- **Linux:** um diretório `<nome>.vst3/` (ou ficheiro `.so` dentro dele); o
  ponto de entrada é `GetPluginFactory` exportado pela biblioteca partilhada
  (o `libloading 0.8.9`, já no `Cargo.lock` via `orb-plugin` dev-deps, é o
  carregador).
- **macOS:** um bundle `<nome>.vst3/` (pacote `.bundle` com `Contents/MacOS/`
  + `Info.plist`); o ponto de entrada é o mesmo símbolo, resolvido dentro do
  bundle.
- **Windows:** `<nome>.vst3/` (diretório com o `.dll` dentro) ou `.dll` direto.
- Em todos: `GetPluginFactory` → `IPluginFactory` → enumerar classes →
  `createInstance` da classe `kVstAudioEffectClass` (o `VST3_CLASS_ID` do
  plugin) → `IComponent` + `IAudioProcessor` + `IEditController` (dois
  objetos, ou um só com as duas interfaces — o VST3 permite os dois; o host
  tem de suportar ambos). O `vst3-host` já faz isto; sobre o `vst3` cru, é
  código nosso.
- **Onde procurar plugins:** caminhos padrão por plataforma (`~/.vst3`,
  `/usr/lib/vst3`, `~/Library/Audio/Plug-Ins/VST3`,
  `C:\Program Files\Common Files\VST3`) + pastas do utilizador nas settings.
  **Scan/allowlist (§7.7).**

### 7.4 Embebeder o editor (o inverso do que o `orb-plugin` já faz)

- O nosso plugin hoje é **hóspede**: o host dá-lhe um `ParentWindowHandle` e o
  `nice-plug-egui` (baseview) cria a janela egui dentro dele (`editor.rs`).
  Como **anfitrião**, o OpenRB faz o inverso: dá ao plugin um handle de janela
  pai (o retângulo do slot, §6) e o plugin cria a sua janela filha dentro dele.
- **Por plataforma** (o `IPlugView::attached` recebe o handle nativo):
  - Windows: `HWND` da janela egui/eframe (winit expõe-o via
    `raw-window-handle 0.6.2`, já no `Cargo.lock`).
  - macOS: `NSView*` (via `objc2 0.6.4`, já dependência do `orb-plugin` em
    macOS).
  - Linux: **X11** (`Window`, via `x11rb 0.13.2`, já dependência do
    `orb-plugin` em Unix). **Wayland é o risco aberto** (§11): um plugin VST3
    que só fale X11 precisa de XWayland; um host egui/eframe em Wayland puro
    não tem `Window` X11 para dar. O `vst3-host` diz ter "window management
    libraries for each platform" — verificar o que faz em Wayland antes de
    adotar. Decisão provisória: suportar X11 (com XWayland) e documentar o
    limite; Wayland nativo fica para depois do host.
- **Resize:** o plugin pede-o via `IPlugView::onSize` / `IHostApplication` +
  `canResize` / `checkSizeConstraint` — o host responde com o tamanho do slot
  (§6.2 item 4) e propaga-o ao cursor de Y com debounce.
- **DPI:** o tamanho do editor é em pontos lógicos; o host converte com o
  `pixels_per_point` do egui (o mesmo `ppp` do `View::fit_size`).

### 7.5 MIDI in / áudio out (o `process`)

- **MIDI in:** o bus de eventos VST3 (`IEventList`): `Event::NoteOn/NoteOff`
  com `sampleOffset` dentro do bloco (0..64 — o nosso `BLOCK` é 64, ver
  `frame/mod.rs`), `channel`, `pitch`, `velocity` (0..1 em float no VST3, não
  0..127 — converter: `v/127.0`). Os eventos vêm da fila do slot (§3.3) +
  do `Command::ModuleMidi` (§4.4). O `process` do VST3 corre **por bloco de
  64 frames** — o nosso `BLOCK` é 64 (`frame/mod.rs`), por isso o bloco do
  host é 1:1 com o bloco do engine; se um plugin exigir outro tamanho, o host
  tem de re-blocar (acumular) — registar como requisito do spike.
- **Áudio out:** `AudioBusBuffers` estéreo float (o VST3 processa em f32; o
  engine em f64 com `Block = [f32; 64]` — ver `frame/mod.rs`: o `Block` já é
  f32, por isso a cópia é direta). O host dá ao plugin os buffers de saída
  (o `bus` do frame, ou um buffer temporário por módulo copiado para o `bus`
  depois do dedicado — ver §3.3) e o plugin escreve neles.
- **Parâmetros:** o editor do plugin edita-os diretamente (o `IEditController`
  é do plugin); o host não precisa de os conhecer para a Fase 1. Automação de
  parâmetros a partir do painel OpenRB é futuro (não há controle do painel que
  os enderece).

### 7.6 Threading / realtime

- **O `process` do plugin corre no thread de áudio do OpenRB** (o mesmo que
  `Frame::block_taps`). Regras do repo que se aplicam: sem alocação, sem lock,
  sem I/O, sem chamada ao host que bloqueie. O `vst3-host` avisa que o seu
  caminho de áudio é "correctness-first, not yet lock-free/real-time-tuned" —
  **é o maior risco de adotar essa biblioteca** (§11): se o `process_audio`
  dela alocar ou lockar, não serve no nosso callback e o host tem de ser sobre
  o `vst3` cru com buffers pré-alocados.
- **Carregar/descarregar nunca é no áudio:** o `load_plugin` corre na UI (ou
  num worker); o `Frame` só recebe o `ModuleInstance` já construído via
  `set_modules` (o padrão da Fase 0, `frame/mod.rs:1159-1183`).
- **O editor vive na UI:** nenhuma chamada de editor no áudio. A comunicação
  editor ↔ process faz-se pelos canais normais do VST3 (`IComponentHandler` /
  mensagens do `IEditController`), nunca por partilha direta de memória nossa.
- **Crash de plugin:** sem isolamento de processo, um plugin que crasha derruba
  o app. A decisão de isolar (worker, `vst-audio-worker` / Summoner) é um
  `Decide` para o Elton **antes** do host — tem custo de distribuição (um
  executável worker por plataforma) e muda o embedding. Recomendação: v1 do
  host **sem** isolamento (in-process, como a maioria dos DAWs pequenos), com
  o isolamento como fase seguinte se os crashes aparecerem.

### 7.7 Estado, scan e allowlist

- **Estado do plugin → `.rbse`:** o VST3 guarda o seu estado como um blob
  opaco (`IBStream`, `IComponent::getState` / `setState`). Guardá-lo no `.rbse`
  é: `RPLG` (§8) com um sub-blob por instância (tamanho + bytes). **Não**
  tentar interpretar o blob. Sem blob guardado, o plugin abre com os defaults.
  O blob pode ser grande (samples embutidos) — impor um teto (p.ex. 16 MiB) e
  recusar guardar acima dele com aviso. A versão do plugin que escreveu o blob
  também se guarda (nome + versão); ao carregar, se a versão diferir, tentar
  `setState` na mesma e avisar se falhar.
- **Scan:** varrer as pastas padrão + as do utilizador, carregar cada bundle
  num **processo separado de scan** (nunca no app — um bundle mau não pode
  derrubar o scan; o `vst3-host` tem `discover_plugins_safe` / probe com
  timeout — reutilizar o conceito), e guardar a lista (nome, fabricante,
  versão, caminho, class id, é instrumento?) num ficheiro de cache nas settings
  (não no `.rbse`). Re-scan manual + ao arrancar (só o que mudou, por mtime).
- **Allowlist:** por defeito, **só plugins escaneados com sucesso** aparecem no
  menu "Add instrument → VSTi…" (o submenu lista os instrumentos escaneados;
  "Load plugin file…" permite escolher um `.vst3` fora da lista, que é
  escaneado na hora). Não há blocklist nesta fase. Um plugin que falhe a
  carregar 3 vezes seguidas é marcado "failed" na cache e some do menu até ao
  próximo re-scan.

### 7.8 O que o host NÃO faz (fora do âmbito, mesmo no futuro)

- VST2 (descontinuado; decisão fechada). AU / AAX / CLAP como host (só VST3).
- Efeitos VST3 no rack (só instrumentos — `kVstAudioEffectClass` com
  `Vst3SubCategory::Instrument`; um VST3 de efeito como insert é outro projeto).
- Ponte (bridge) de 32-bit, sandboxing de processo na v1 (§7.6).
- Automação de parâmetros do plugin a partir do painel OpenRB (futuro).

---

## 8. Persistência — o desenho coerente (.rbse)

### 8.1 Decisão: estender o `RACK` para v2 + um chunk novo `RPLG`

Duas peças, não uma — porque misturar "que módulos existem" com "como soam os
seus patterns/FX" num só chunk quebraria o parse estrito do `RACK`
(`rbs/src/lib.rs:1033-1067`, trailing bytes = erro → `Unknown`) e obrigaria a
re-escrever o `RACK` v1 por cada pattern editado.

| Chunk | Versão | Conteúdo |
|---|---|---|
| `RACK` | **v2** | O que a v1 já tem (kind + id + kit de drum) **+ por entrada**: `u8` flags (bit 0 = tem rack dedicado; bit 1 = tem patterns de plugin; bits 2..7 reservados, zero) + **se bit 0**: os 4 blocos de FX dedicado (§5.2, mesmos campos e escalas do protocolo: faders 0..1000 → `u16`, knobs 0..1000 → `u16`, steps 1..16 `u8`, pattern 1..25 `u8`, mode/triplet `u8`, enabled `u8`) + **se bit 1**: um `u16` count de patterns não-vazios seguido dos patterns (ver `RPLG` abaixo — na prática, os patterns vão sempre para o `RPLG`; o bit 1 no `RACK` é só um índice rápido). |
| `RPLG` | v1 (novo) | Os patterns de plugin, por instância: `u16` versão=1 + `u8` count de instâncias + por instância: `u32` id do módulo + `u8` pattern selecionado + `u8` count de patterns não-vazios + por pattern: `u8` nº do pattern (0..31) + `u8` length (1..16) + `u8` shuffle + `u16` count de notas + por nota: `u8` step + `u8` note + `u8` velocity + `u8` len. |

**Racional da divisão:** o `RACK` v2 continua a ser "o rack" (a lista + o som
dos seus FX, que são settings do módulo como o kit); o `RPLG` é "os dados de
pattern" (volume variável, potencialmente grande, e só existe para VSTi).
Um leitor v1 que encontre um `RACK` v2 **não o parseia** (versão 2 ≠ 1 →
`Err` → `Unknown`, `rbs/src/lib.rs:1239-1247`) e **sobrevive byte a byte** ao
save — é o mecanismo já provado para `RKIT`/`RACK` (`rbs/src/lib.rs:1738-1755`).
Um leitor v2 que encontre v1 lê-o como hoje (sem dedicados, sem patterns).
**Alternativa rejeitada:** chunk novo `RFXD` só para os dedicados (proposta do
plano da skin §10.5) + `RPLG` para os patterns — três chunks para o mesmo
módulo. A v2 do `RACK` é melhor porque o dedicado **pertence** ao módulo (a
entrada sem o módulo não faz sentido; um `RFXD` órfão teria de ser ignorado
por dono desconhecido, a regra que o §10.5 já prevê — com a v2, o problema nem
existe: sem a entrada, não há dedicado).

### 8.2 Regras (as mesmas do `RACK` v1, estendidas)

- **Ordem de escrita:** `RKIT`, `RACK`, `RPLG` — os chunks do fork vão por
  último, depois de `TRKL` (`Song::write`, `rbs/src/lib.rs:1341-1356`; juntar
  o `RPLG` ao mesmo bloco). Sem módulos, não se escreve `RACK` (byte-limpo,
  como hoje, `document.rs:163-172`); sem patterns de plugin, não se escreve
  `RPLG`; sem dedicados, o `RACK` v2 escreve-se com os flags a zero (ou, se
  nada mais mudou, escreve-se v1? **Não** — a partir do momento em que o
  `RACK` v2 existe, o fork escreve sempre v2 quando há módulos; a v1 só se lê.
  Isto muda os bytes de um save com módulos face à v1 — aceite, porque o
  conteúdo é o mesmo e o leitor v1 preserva-o como `Unknown`).
- **Versão desconhecida → `Unknown`:** a música abre, o chunk sobrevive ao save
  (`Song::parse`, `rbs/src/lib.rs:1222-1247`).
- **Dono desconhecido → ignorar só esse item** (não falhar a música): no
  `RPLG`, uma instância cujo id não está no `RACK` é ignorada; no `RACK` v2,
  uma entrada com kind desconhecido continua a ser erro do chunk inteiro (a
  regra v1 — o chunk vira `Unknown` e nada se perde).
- **IDs:** os ids do `RACK` são `u32` de sessão; o `RPLG` referencia-os. Se o
  utilizador duplicar um módulo, o duplicado ganha id novo e **não** herda os
  patterns do original no ficheiro até o `App` os copiar (§1.4 — a cópia é no
  `App`, antes do save; o chunk nunca inventa ids).
- **Os 4 fixos não entram no `RACK`** (continuam nos chunks originais); os seus
  dedicados, se existirem, precisam de um dono endereçável: o `RACK` v2 ganha
  entradas de kind fixo? **Não** — os dedicados dos fixos vão para um chunk
  próprio `RFXD` v1 (a proposta do plano da skin §10.5, restrita aos fixos +
  sampler): `u8` count + por rack: `u8` owner (0=tb303_1, 1=tb303_2, 2=tr808,
  3=tr909, 4=sampler) + 4 blocos de efeito. Isto mantém o `RACK` só para módulos
  e evita "entradas fantasma" no `RACK` para os fixos. O sampler usa o mesmo
  `RFXD` (o seu dedicado é own_pcf/own_delay + dist/comp novos, §5.2).
- **Nível/pan por módulo** (canal do mixer, §3.4): vão para o `RACK` v2 como
  dois `u16` por entrada de instrumento (nível 0..1000, pan 0..1000, defaults
  800/500). Sem eles, defaults.
- **Compat com o original:** a mesma assunção não provada do `RACK` (o original
  ignora chunk desconhecido em nível RB40 — `memory/t9-rack.md`, "Compatibility";
  o teste de abrir no ReBirth 2.01 original continua obrigatório antes do
  release; fallback `USRI`, ROADMAP 5.2). O `RPLG`/`RFXD` não pioram o risco:
  são mais chunks no mesmo mecanismo.
- **Exportar `.rbs` padrão:** `compose` sem os chunks do fork (a ação planeada
  em `memory/t9-rack.md`, ainda não implementada) — sem `RACK`/`RPLG`/`RFXD`,
  o ficheiro é o `.rbs` limpo; o `.rbse` fica intacto.
- **Nomes de exibição** ("808 A", "VSTi — Dexed"): **não** vão para o chunk.
  São derivados (kind + ordem + nome do plugin escaneado). Se o Elton quiser
  nomes editáveis, é outro campo — não inventar agora.
- **Collapse:** não persistido (§2.1). **Nível do módulo recolhido:** o nível
  mostra-se na barra (§2.2) mas o valor vive no canal do mixer (§3.4) e persiste
  como nível/pan acima — não como parte do collapse.

### 8.3 Onde o código muda (persistência)

- `crates/rbs/src/lib.rs`: `Rack::VERSION = 2` + parse/build v2 (com o parse
  v1 mantido como ramo — ler as duas versões, escrever só v2); `Rplg` novo
  (parse/build/round-trip, mesmo padrão de `Rack`); `Rfxd` novo (só fixos);
  `Song { rack, rplg, rfxd, unknown }` + `Song::parse` (ramos novos com
  `keep_unknown` em caso de falha) + `Song::write` (os três por último).
- `crates/orb-engine/src/rack.rs`: `ModuleSpec` ganha os campos de persistência
  do módulo? **Não** — o `ModuleSpec` continua kind/id/kit; os dedicados e os
  patterns vivem em tipos próprios (`DedicatedFxSpec`, `PluginPattern`, §5/§4)
  com `to_rbs`/`from_rbs` próprios, como `ModuleSpec::to_rbs` (`rack.rs:131-160`)
  é o molde. O `Settings.modules` continua a carregar só a lista; os dedicados
  e os patterns viajam no `Settings` em campos novos (`dedicated`, `plugin_patterns`),
  também no fim do JSON, `#[serde(default)]`.
- `crates/orb-ui/src/document.rs`: `modules_of`/`rack_of` (`document.rs:147-172`)
  ganham `dedicated_of`/`rplg_of`/`rfxd_of` + os inversos; `compose`
  (`document.rs:195-370`) escreve os três chunks (só quando há conteúdo, como
  o `RACK` hoje); `adopt_as` (`menu.rs:704-760`) lê-os para o `App`.
- **Byte-identical:** uma música antiga sem módulos/dedicados/patterns escreve
  **zero** chunks novos (o `compose` só escreve o que existe) — o teste
  `corpus_golden` + o teste de `document.rs` (`modules_of`/`rack_of` vazio →
  `None`, `document.rs:439-489`) provam-no.

---

## 9. Testes (por aceitação)

| # | Aceitação | Onde / como |
|---|---|---|
| 1 | Add/remove/duplicate de módulo via menu | `crates/orb-ui/tests/rack_menu.rs` (novo): menu abre, item adiciona spec com id novo, Duplicate copia kind/kit com id novo, Remove tira spec + satélite; `App.modules` + `doc.modified`; sem link, nada acontece (como `open_pattern_editor` sem link). |
| 2 | O botão `+` abre o mesmo menu | Mesmo ficheiro: `Harness::center("rack.add")` → clique primário → os mesmos 5 itens; o menu é o mesmo código (não uma cópia). |
| 3 | Collapse mostra barra+nome+nível e esconde os controlos, para **cada** kind | `rack_menu.rs` + `layout` gerado: por kind (303, 808, 909, sampler fixo, VSTi mock), recolher → só barra + nome + nível + botão; os controlos não estão na tabela gerada; clicar onde estava um knob não muda nada; a altura viva cai 91 px; expandir repõe. |
| 4 | Slot genérico MIDI in → áudio out | `crates/orb-engine`: enfileirar NoteOn/NoteOff → drenar no bloco → o device de teste regista as notas por `frame`; o áudio do módulo chega a `l/r` (device de teste com constante). |
| 5 | Notas do pattern → MIDI → áudio → dedicado → Master | Engine + UI: editor com 1 nota → `Command::ModuleMidi` → fila → device de teste → dedicado com PCF não-default → Master; afirmar que o áudio final difere do sem-dedicado e que passa pelo Master (ganho master 0 = silêncio). |
| 6 | `.rbse` round-trip por instância, incl. patterns | `crates/rbs` + `document.rs`: guardar com 2 módulos (um com dedicado, um VSTi com patterns) → recarregar → cada instância mantém kind/id/kit/dedicado/patterns/selecionado; abrir pelo caminho sem chunk → tudo default; exportar `.rbs` padrão → sem os chunks. |
| 7 | Música antiga byte-idêntica | `corpus_golden` verde + `document.rs`: `compose` de música sem módulos escreve zero chunks novos; `Song::write` de música sem os chunks é byte-igual ao original. |
| 8 | Sem dedicado → caminho Master | Engine: módulo sem dedicado soa igual ao corpus (o `block_taps` sem dedicado não toca no `bus` extra); o teste do §5.4. |
| 9 | Contagens | `layout_has_every_control` parametrizado (423 caso-base + 1 `rack.add` + 35n dedicados + controlos dos módulos − escondidos por recolhido); switches 12 + 2n; `controls_are_inside_the_panel` com a tabela gerada. |
| 10 | Menu com rack cheio / sampler extra / VSTi sem host | `rack_menu.rs`: 8 módulos → itens desabilitados; 3-M4T1C extra desabilitado (sem casa); VSTi sem host → mensagem, sem módulo mudo. |
| 11 | Foco e Classic intactos | `keyboard.rs` / `interaction.rs`: 5 fileiras, wrap `rem_euclid(5)`; `classic.rs`: o filtro de ids modernos estendido (`rack.*`, `fx_*`, `vsti_*`, `*.collapse`) — o Classic não muda de geometria. |
| 12 | Plugin continua a compilar | `cargo check -p orb-plugin` + `cargo test -p orb-plugin` (o editor usa `PANEL_H` via const — com a altura viva, os call sites de `embed.rs`/`editor.rs` têm de ler `layout.size.y`; o teste `embed.rs:755` com os números 625→740 do plano da skin prova-o). |

Gates (regra do repo, `AGENTS.md`): `cargo +nightly-2026-10-18 fmt --all --check`
(só essa nightly; stable diverge), `cargo clippy --all-targets -- -D warnings`,
`cargo test -p orb-ui-art`, `-p orb-ui --lib`, `-p orb-ui` (integração),
`-p orb-engine` (+ `corpus_golden`), `-p rbs`, `-p orb-plugin`, e por fim
`cargo test --workspace`. **Nunca correr cargo em paralelo com outro job**
(1,5 CPU; a regra que este plano cumpriu ao não correr nenhum).

---

## 10. Ordem do trabalho (passos numerados, com dependências)

**Pré-condição:** o `cargo test -p orb-ui` da sessão-pai terminou; trabalho em
branch própria; **um commit por task do backlog** (regra do repo: To Do → Done
no seu único commit; assunto `<area>: <what>` ≤ 72 chars).

### Passo 0 — Decisões que travam o resto (pedir ao Elton ANTES de codar)

1. VSTi no menu antes do host: mostrar desabilitado ("next phase") ou esconder? (§1.4)
2. Botão direito sobre um controle abre o menu do módulo, ou só no fundo da fileira? (§1.3)
3. Ordem do rack dedicado: PCF → Delay → Dist → Comp? (§5.2)
4. Botões do mixer com dedicado presente: continuam no Master (i) ou passam ao dedicado (ii)? (§5.2)
5. Host VST3 com ou sem isolamento de processo na v1? (§7.6)
6. O nome de exibição dos módulos ("808 A") é derivado ou editável? (§8.2)
7. (Skin) Mixer na faixa: 4 ou 5 canais? — é do Passo 0 do plano da skin; sem ela, a geometria da faixa não fecha, mas **este** trabalho não precisa dela para começar (os passos 1-4 abaixo não tocam na faixa).

### Passo 1 — Layout dinâmico (o pré-requisito comum; depende do plano da skin §10.6)

1. `orb-ui-art/src/layout.rs::layout(parts)` ganha o parâmetro (módulos +
   collapsed + dedicados) e vira cursor de Y; sem nada, o resultado **é** o
   layout do plano da skin §§4-5 (caso-base 740).
2. `orb-ui`: a skin moderna é (re)construída em runtime a partir da tabela
   gerada (`SvgSkin::new(tabela, PartSet::embedded())`); o `OnceLock` vira
   cache invalidável; o TSV commitado continua o caso-base.
3. Os call sites de `PANEL_H` passam a ler a altura viva (`app.rs:49`,
   `main.rs:111`, `embed.rs:250,272-275`, `orb-plugin/src/editor.rs:54-55`).
4. `TR808_ORIGIN`/`TR909_ORIGIN` deixam de ser consts.
5. Gate: `cargo test -p orb-ui-art` + `-p orb-ui --lib` (caso-base 423+1
   `rack.add`? — o `rack.add` entra no passo 2; aqui o caso-base é 423).

**Depende de:** nada deste plano; **é dependência de:** passos 2, 3, 5, 6.
**Com a skin:** se a skin for junto, este passo **é** o Passo 1 dela (já com
cursor); se for depois, a skin refatora depois. Decidir no Passo 0 da skin —
refatorar duas vezes é pior que esperar. (O plano da skin §8.2 lista os
literais de Y; este passo toca nos mesmos pontos.)

### Passo 2 — Menus + botão `+` (UI; depende do passo 1 para o `+` existir na tabela)

1. `Cmd`s novos (§1.5) + `App::command` + `App.modules` mutations + `next_module_id`.
2. `rack_background_input` + áreas por módulo (controller) + `Response::context_menu`.
3. `rack.add` na art (`parts.rs` + `layout.rs` da art, `gen` + `check`) + kind
   `"rackadd"` no controller.
4. `LoadKitForModule` (browser + `spec.kit` + `set_modules`).
5. Gate: `rack_menu.rs` (aceitações 1, 2, 10, 11).

### Passo 3 — Collapse (UI + layout; depende do passo 1)

1. `App.collapsed` + toggle (menu + botão na barra) + migração do foco (§2.4).
2. A tabela gerada omite os controlos da fileira recolhida (exceto barra/nível/botão).
3. Arte da barra recolhida (`orb-ui-art`: `bg` novo + botão collapse; só
   `layout.rs`/`parts.rs` (+ `svg.rs` paleta) — **nunca** editar `layout.tsv` ou
   SVGs à mão, `gen` no fim).
4. Gate: aceitação 3.

### Passo 4 — Slot genérico MIDI/áudio (engine; independente dos passos 2-3)

1. `MidiEvent` + `ModuleSlot` (fila SPSC) em `rack.rs`.
2. Loop de módulos em `Frame::block_taps` (fixos → módulos → sampler → delay → Master).
3. `Command::ModuleMidi` + wire code (confirmar o próximo livre em `wire.rs`).
4. Device de teste + testes do §9.4 (aceitação 4).
5. Gate: `cargo test -p orb-engine` + `corpus_golden` verde (sem módulos, byte-idêntico).

### Passo 5 — Rack dedicado (engine → persistência → UI; depende dos passos 1 e 4)

1. **Engine:** `DedicatedFxSettings`/`DedicatedFxState` + `OwnDist`/`OwnComp`
   (espelhos) + estado por dono no `Frame` + aplicação no `block_taps` +
   `sanitize()`. (Depende do passo 4 para o ponto de inserção no loop.)
2. **`rbs` + `document`:** `RACK` v2 + `RFXD` (fixos) + `compose`/`adopt_as`.
3. **UI — menu:** toggle no menu do módulo + `App.dedicated_fx` + invalidação da skin.
4. **UI — layout/modelo:** `fx_sections()` partilhado topo/dedicado + placa de
   rótulo (`bg_fx_label`, 264x115, plano da skin §10.2) + braços por dono em
   `Panel::new`/`set_fader`/`set_knob`/`set_switch` + `behavior::switch_position`.
5. Gate: aceitações 5, 8, 9.

### Passo 6 — Editor de pattern por plugin (UI + persistência; depende dos passos 2 e 4)

1. `plugin_editor.rs`: `PluginNote`/`PluginPattern`/`PluginEditor` + `Act` +
   `App::plugin_editor_act` + janela (`editor_frame::show_window`).
2. `App.plugin_patterns`/`plugin_selected` + `plugin_notes_frame()` (emissão por
   passo, com o limite de timing documentado, §4.3) + `Command::ModuleMidi`.
3. `RPLG` (`rbs` + `document`) + round-trip.
4. Gate: aceitações 5, 6.

### Passo 7 — VSTi slot sizing (UI; depende dos passos 1 e 6)

1. `VstiSlot` mock (largura/altura configuráveis) + kind `"vsti"` na tabela
   gerada + `ScrollArea` horizontal na banda + limite 592 px.
2. Propagação de resize do editor (debounce) → invalidação do layout.
3. Gate: mock prova limite/rolagem/collapse; sem plugin real, nada mais a provar.

### Passo 8 — Host VST3 (futuro; depende de tudo acima + spike §7.2)

1. Spike: avaliar `vst3-host` (carregar, processar 64 frames, embebeder em egui
   de teste) vs `vst3` cru; registar no backlog; `Decide` do Elton (isolamento, §7.6).
2. Só depois do spike: o host (carregar, embebeder, MIDI, áudio, estado, scan).
3. **Não é deste round.** Fica registado em `memory/t9-rack.md` + ROADMAP (§7).

### Passo 9 — Entrega

1. `cargo +nightly-2026-10-18 fmt --all --check` + clippy + `cargo test --workspace`.
2. Commit único por task (`ui: ...`, `engine,ui: ...` conforme o âmbito, ≤ 72 chars).
3. Registar em `memory/state.md` (padrão do repo) + espelhar no Drive
   (`bash ~/workspace/tools/backup-drive/sync_drive.sh` — regra permanente do
   `AGENTS.md`).
4. Colar o §7 em `memory/t9-rack.md` + ROADMAP como trabalho futuro.

---

## 11. Riscos / perguntas abertas

1. **A altura variável é o risco nº 1.** Tudo no repo assume painel de proporção
   fixa (`View::fit`, `embed.rs`, `editor.rs`, testes com literais 625/740). O
   cursor de Y + tabela em runtime (passo 1) é a maior refatoração deste plano e
   toca nos testes de `layout.rs`/`embed.rs`/`interaction.rs` (os números do
   plano da skin §7.1-§7.4, com 740 como caso-base). Se o cursor falhar, nada
   disto funciona — fazer o passo 1 primeiro e sozinho, com o caso-base verde
   antes de qualquer menu.
2. **egui `context_menu` num `Response` que também arrasta.** Os controlos usam
   `Sense::click_and_drag()`; um clique secundário sobre um knob não pode
   iniciar um arraste nem abrir o menu do módulo por acidente. Verificar na
   implementação que `Response::secondary_clicked()` não dispara `first_press`
   (que só olha `is_pointer_button_down_on`, primário — confirmar na versão
   0.37; se disparar, guardar o botão no `Gesture`).
3. **O botão `+` quando o rack está cheio (8 módulos).** O controle existe
   sempre (é da tabela); com o rack cheio, o clique mostra o menu com tudo
   desabilitado + "Rack full (8 modules)" — ou o botão some? Recomendação: fica
   e mostra o menu desabilitado (descobrível); esconder um controle da tabela
   por estado é mais código e mais testes.
4. **Onde vive o `+` quando o rack cresce para baixo?** "No fim do rack" = a seguir
   à última fileira (depois do sampler, ou depois do último módulo). Com o cursor
   de Y, a posição é `y = pé da última banda`; a tabela gerada coloca-o lá. Com
   módulos recolhidos/dedicados, o `+` desce sempre — é o comportamento certo.
   **Pergunta:** o `+` fica também no fim da faixa do topo? Não — só no fim do
   rack (a faixa do topo é efeitos, não instrumentos).
5. **Timing das notas do plugin por UI (§4.3).** A 999 BPM o passo dura 15 ms e
   a UI a 60 Hz pode saltar um passo; a mitigação (emitir todos os passos
   atravessados) evita o silêncio mas não o jitter. O timing sample-accurate
   exige o sequenciador da Fase 1 — dizer isto ao Elton, não prometer.
6. **Fila SPSC no áudio (§3.3).** Confirmar que `crossbeam-queue` (ou equivalente)
   já está no `Cargo.lock`; se não, o ring buffer próprio é código novo com os
   seus testes. Nunca `std::sync::mpsc` no caminho de áudio.
7. **VST3 editor em Linux/Wayland (§7.4).** X11 é o caminho; Wayland puro não tem
   handle nativo para dar ao plugin. Verificar no spike o que o `vst3-host`
   faz; se nada, documentar "XWayland obrigatório" e não prometer Wayland.
8. **Realtime do `vst3-host` (§7.6).** A nota "correctness-first, not yet
   lock-free/real-time-tuned" pode invalidar a biblioteca no nosso callback.
   É o ponto a provar no spike antes de qualquer decisão de dependência.
9. **O `RACK` v2 muda os bytes de saves com módulos (§8.2).** Um save com
   módulos feito pela v2 difere do feito pela v1 (mesmo conteúdo lógico). O
   leitor v1 preserva-o como `Unknown` — mas um utilizador com dois forks (v1 e
   v2) verá o rack "desaparecer" (não soar) ao abrir na v1. Aceite (é o mecanismo
   desenhado para isso), mas registar nas notas de release.
10. **A assunção do original ignorar chunks (§8.2).** Continua não provada; o
    teste no ReBirth 2.01 original é obrigatório antes do release (fallback
    `USRI`, ROADMAP 5.2). Cada chunk novo (`RPLG`, `RFXD`, `RACK` v2) aumenta a
    superfície dessa assunção — mas não muda a sua natureza.
11. **Foco nos módulos extras (§2.4).** ↓/↑ e Ctrl/Cmd+E continuam nas 5 fileiras
    originais. Se o Elton esperar percorrer os módulos extras com o teclado, é
    outro passo (fileiras geradas no `Panel` + `rem_euclid(N)`).
12. **Serigrafia "Reason 338" no painel** (Elton, 03/12/2026 18:15, `MEMORY.md` —
    chegou durante a escrita deste plano): o nome vai serigrafado no painel
    (estilo hardware, no cabeçalho do rack/faixa do topo), na **próxima build,
    depois** da build da skin em curso. Não é deste plano; não desenhar a
    serigrafia aqui — mas o sítio que ela vai ocupar (o cabeçalho da faixa do
    topo) é o mesmo onde vive o rótulo "FX — \<dono\>" e o botão `+` não vive.
    Coordenar com o skin planner para a serigrafia não colidir com a placa de
    rótulo do dedicado nem com o `rack.add`.
13. **Testes já vermelhos (não são regressão).** `wired.rs:1180, 1230/1268/1296/541`,
    `skin.rs:133/259`, `part_textures.rs:88` falham desde as rounds 2/5
    (`memory/state.md`, Round 5 verdict) — o fork nunca teve a suíte totalmente
    verde. Comparar antes/depois; não os perseguir neste trabalho.

---

## 12. O que NÃO fazer agora

- O host VST3 em si (§7 — só desenho).
- VST2 (descontinuado; decisão fechada).
- Efeitos VST3 como inserts; AU/AAX/CLAP como host; bridge 32-bit; sandboxing
  de processo na v1.
- Segundo sampler (3-M4T1C extra) — sem casa no engine até à Fase 1.
- Remover fileiras fixas; reordenar módulos por arrastar (o menu não tem
  reorder — é T9.2 futuro; a ordem é a da lista).
- Persistir o collapse; nomes de módulo editáveis; automação de parâmetros do
  plugin; notas ligadas (duração > 1 passo) no editor de plugin.
- Mudar DSP ou bit-exactness: sem módulos/dedicados/patterns, o som é
  byte-idêntico por construção; o `corpus_golden` prova-o.
- Editar à mão `layout.tsv` ou SVGs; editar `crates/orb-ui-art/src/{layout.rs,
  parts.rs}` para outra coisa que não arte (regra do briefing: arte só nesses
  ficheiros + `svg.rs` paleta); mudar/retirar um controle real em silêncio;
  quebrar a compilação do `orb-plugin`.

---

## Fontes (verificado por leitura direta; nenhum cargo corrido)

- `crates/orb-engine/src/rack.rs` (417 linhas, Fase 0 completa, testes
  `rack.rs:280-417`); `crates/orb-engine/src/frame/mod.rs:268-360` (traits),
  `:1047-1183` (`Frame`, `set_modules`), `:1305-1550` (`block_taps`),
  `:1944-1981` (`live_note`); `crates/orb-engine/src/studio/mod.rs:45-104`
  (`Settings`); `crates/orb-engine/src/studio/bus.rs:11-176`;
  `crates/orb-engine/src/studio/s3m_fx.rs`.
- `crates/rbs/src/lib.rs:855-1095` (chunks do fork), `:1209-1360` (parse/write).
- `crates/orb-ui/src/app.rs:38-80` (`View`), `:105-280` (`App`),
  `:606-800` (`studio_*`, `sampler_settings`), `:1430-1699` (`show`);
  `menu.rs:60-177` (`Then`, `Cmd`), `:609-640` (`kit_for_ref`, `samples_for`),
  `:704-760` (`adopt_as`), `:1301-1340` (`use_kit`), `:1571-1596`
  (`write_pattern`), `:2067-2130` (`prompt_ui`), `:2191-2400` (`menu_bar`);
  `controller.rs` (inteiro, 443 linhas); `model.rs:280-360` (`Panel`),
  `:433-515` (`Panel::new`); `pattern_editor.rs` (inteiro, 981 linhas);
  `drum_editor.rs:540-660`; `editor_frame.rs:1-230`; `layout.rs:1-55`;
  `skin/mod.rs:57-90`; `embed.rs:233-275,416-470,511-515`; `midi.rs`.
- `crates/orb-player/src/midi.rs:47-100` (`Message`), `:1551-1660` (`MidiRouter`);
  `crates/orb-player/src/lib.rs:179-323` (`Command`, incl. `Note`,
  `StudioSettings`); `crates/orb-ui/src/link.rs:687-724` (`patterns`).
- `crates/orb-plugin/Cargo.toml` (`nice-plug 0.4.2`, `vst3 0.3.0` dev-deps);
  `crates/orb-plugin/src/editor.rs:54-105` (`DEFAULT_SIZE`, `adjust_logical`);
  `docs/plugin.md` §5, §9-10; `docs/midi.md` §5.
- `memory/skin-topo-plano.md` (§§1.4, 4.1-4.5, 5, 10 — geometria e cursor);
  `memory/t9-rack.md` (T9.1 Fase 0, formato `.rbse`, dedicado 18:01, T9.2/T9.3);
  `memory/state.md` (18:12, skin, Task 2); `ROADMAP.md` §T9.
- Pesquisa web (2026-12-03): egui `Response::context_menu` (docs.rs, egui
  0.36/0.37); `vst3-host` (docs.rs — API simples, `embed`, `discover_plugins_safe`,
  nota de áudio correctness-first); `vst-audio-worker` (crates.io — worker por
  plugin); Summoner (signalsandsorcery.com — "In preparation").
- **Não encontrado neste checkout:** `memory/vst3-host-pesquisa.md` (mencionado
  no `MEMORY.md` como pesquisa concorrente de DAWs com hospedagem VST3) — o
  ficheiro não existe no HEAD `8ebc71a`; confrontar com o §7.2 quando pousar.
