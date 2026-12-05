# MIDI standalone (R1) — plano

Ordem do Elton (05/12 04:00, 04:14): roda EM PARALELO com o clone da 808/909 e o
rework do sampler, porque não depende das skins e do layout. Sequência geral:
clone/sampler → MIDI → VST3 → versão DJ.

Base: `docs/midi.md`, `docs/standard_midi_mapping.md`,
`crates/orb-player/src/midi.rs` (Parser, StandardMapping, ClockSync, ClockMaster,
MidiRouter), `crates/orb-player/src/midi_io.rs` (portas via midir 0.11),
`crates/orb-ui/src/midi.rs` (MidiRuntime), `crates/orb-ui/src/settings.rs`
(MidiSettings, Options > MIDI), o note mode do plugin como modelo
(`docs/plugin.md` §9, `crates/orb-plugin/tests/note_mode.rs`).
Critério de aceite R1 (eng-plano): teclado/controlador alimenta o Standard
Mapping pela porta escolhida na UI; clock slave para em 500 ms sem pulso;
offset IN / delay OUT como settings; porta e canal em Options > MIDI.

## O que já existe (verificado no main 0d7d8ea)

- Parser MIDI + Standard Mapping (`midi.rs`, 1859 linhas): um canal (padrão 1),
  modo Select Patterns; alimenta `Action`s com `Command` ou mudança de vista.
- ClockSync escravo (task-184) + ClockMaster (mestre) + MidiRouter (parser,
  clock, mapping; `sync`/`remote`); `MidiRouter::message` só trata real-time e
  SPP — as channel-voice vão para o Standard Mapping pelo chamador.
- Portas: `MidiInputPort::list/open/drain`, `MidiOutputPort::list/open/send`
  (`midi_io.rs`); feature `midi` opcional no orb-player (midir + crossbeam),
  ligada no orb-ui.
- MidiRuntime no standalone: abre/fecha portas por MidiSettings, drena a entrada
  a cada idle, roda o router, emite o clock mestre (0xF8 + Start/Stop/Continue);
  LED de MIDI; `App::set_midi_settings`; Options > MIDI existe.
- `Command::ModuleMidi { module, events }` existe e chega ao motor
  (`orb-player/src/lib.rs:1092` → `orb_engine::rack::MidiEvent`); a fila
  `ModuleSlot.midi` (ArrayQueue) existe.
- O plugin já toca o dispositivo por nota (note mode, task-200): pitch = nota,
  accent = velocity, slide = notas sobrepostas; canais 1–4 = 303-1, 303-2, 808,
  909; Standard Mapping num canal fora de 1..4 (16 por padrão).

## O que falta (lacunas, com evidência)

1. **Tocar ao vivo no standalone não existe.** `Device::midi_event` é no-op por
   padrão (`crates/orb-engine/src/frame/mod.rs:338`); só o VSTi implementa
   (`crates/orb-engine/src/vsti.rs:143`). As 303/808/909 nativas ignoram
   `MidiEvent`. O original também não tocava por nota (`docs/midi.md` §4:
   task-194 Decide → task-195 implementa se escolhido).
2. **MIDI Learn não existe.** Não há modo Learn nem tabela de mapa aprendido.
3. **Mapeamento adaptativo não existe.** Nada completa as demais teclas a partir
   de uma âncora aprendida.
4. **Auto-detect não existe.** `MidiRuntime::configure` abre a porta nomeada ou
   cria a porta virtual quando `input_port` é None — nunca prefere um teclado
   real plugado, nem re-escaneia.
5. **Clock escravo sem parada por falta de pulso.** Não há timeout de 500 ms em
   `ClockSync` (nenhum "500"/"timeout" em `midi.rs`). Offset IN / delay OUT
   também não existem como settings.
6. **UI de MIDI incompleta para isto.** Options > MIDI tem porta/sync/remote/
   canal; falta lista com auto-detect, Learn, âncora adaptativa, offset/delay.

## Decisões (fixadas aqui; não reabrir sem o Elton)

- **D1 — task-194 DECIDIDA: tocar ao vivo SIM.** Ordem direta do Elton
  (05/12 04:00): as teclas tocam os dispositivos no standalone. Registre a
  decisão em `docs/midi.md` §4.3 e no state.md.
- **D2 — canais dos dispositivos = os do plugin** (`docs/plugin.md` §5.1):
  ch 1 = 303-1, ch 2 = 303-2, ch 3 = 808, ch 4 = 909, **ch 5 = sampler
  3-M4T1C**. O Standard Mapping fica num canal fora de 1..5 (16 por padrão).
  Uma nota num canal de dispositivo TOCA o dispositivo; no canal do mapping,
  faz função de painel.
- **D3 — caminho da nota ao vivo.** O router ganha um caminho de notas:
  NoteOn/NoteOff num canal de dispositivo vira `LiveNote { device, note,
  velocity, on }`; o MidiRuntime traduz device → id do módulo no rack (mapa
  passado pelo App na configuração) → `Command::ModuleMidi`. O router fica
  agnóstico ao motor; o motor só recebe `MidiEvent`.
- **D4 — convenções da nota ao vivo = as do note mode do plugin.**
  303: pitch = nota, accent = velocity, slide = notas sobrepostas. 808/909:
  a nota dispara a voz do lane (velocity → accent/nível quando a voz aceita).
  Sampler 3-M4T1C: igual à 909 (cada nota dispara um sample) — depende da
  frente sampler-909; NÃO mexer no código do sampler aqui: se o módulo ainda
  não trata `MidiEvent` quando esta frente integrar, registre a lacuna no
  state.md e não invente o handler.
- **D5 — mapa adaptativo = âncora + faixa contígua (derivado, não tabela).**
  Aprende-se UMA tecla por dispositivo (a âncora); o resto é derivado:
  303: a âncora é a nota mais grave e as 24 seguintes mapeiam cromaticamente
  (2 oitavas de pitch). 808: a âncora é o lane 0 e as 11 seguintes mapeiam os
  lanes na ordem do painel (AC BD SD LT MT HT RS CP CB CY OH CH). 909: a
  âncora é o lane 0 e as 10 seguintes mapeiam os lanes (BD SD LT MT HT RS HC
  CH OH CR RD). Sampler: igual à 909, por lane de sample. Aprender uma segunda
  tecla no mesmo dispositivo substitui a âncora. "Limpar" reseta. O mapa
  (tipos + derivação) mora em `crates/orb-player/src/midi.rs`, não no UI —
  é o lugar que o VST vai reutilizar depois; não bloqueie esperando o VST.
- **D6 — MIDI Learn.** Modo Learn em Options > MIDI + campo do último
  aprendido. Com o Learn ligado, a próxima mensagem (CC ou nota) vincula ao
  alvo selecionado (knob, botão ou âncora de nota). O mapa aprendido persiste
  no arquivo de settings (tabela `[midi.learn]`) e o router o consulta ANTES
  do Standard Mapping (aprendido vence). Alvos do passo 1: knobs, botões e
  âncoras de nota; funções de pattern/step seguem a tabela do Standard Mapping.
- **D7 — auto-detect.** Sem porta escolhida, prefira a primeira porta de
  entrada REAL se existir; só crie a virtual quando não houver nenhuma real.
  Re-escaneie a cada tick: se um dispositivo novo aparecer e a entrada atual
  for virtual/fechada, abra-o sozinho; se a porta aberta sumir, volte a cair
  (erro uma vez, sem travar). Mostre a porta ativa em Options > MIDI.
- **D8 — clock.** Escravo para 500 ms após o último pulso (R1). Offset IN
  (aplica ao tempo das mensagens que chegam) e delay OUT (atrasa o clock
  mestre) viram settings. Verifique o travamento do knob de tempo enquanto
  segue o clock + o LED de Sync (existem: `router.syncing()`); se o knob não
  trava, trave.
- **D9 — compatibilidade.** Sem entrada MIDI, as músicas soam byte-idênticas
  (`corpus_golden` verde); settings antigos carregam (campos novos com
  padrão); build web sem mudança (feature `midi` continua opcional e fora da
  web). Nenhuma mudança de som em música existente sem ordem.

## Passos (nesta ordem)

0. **Re-verificar as lacunas no branch** — o plano acima foi lido no main
   0d7d8ea; confirme cada evidência antes de codar.
1. **Motor: tocar ao vivo.** `midi_event` na 303 (liga/desliga a voz com
   pitch/accent/slide, convenções D4) e nas 808/909 (dispara a voz do lane).
   Testes unitários + `corpus_golden` (nada muda sem MIDI).
2. **Router: caminho de notas.** Canais de dispositivos (D2), `LiveNote`,
   tradução device → módulo no MidiRuntime, `Command::ModuleMidi`. Testes no
   router (nota toca o dispositivo certo; canal do mapping não toca; velocity-0
   é note-off).
3. **Learn + adaptativo.** Mapa aprendido em `orb-player/src/midi.rs`
   (D5/D6) + persistência em settings + consulta antes do Standard Mapping.
   Testes: âncora 303 cromática, âncora 808/909 por lane, segunda tecla
   substitui a âncora, limpar reseta.
4. **Auto-detect.** Preferência por porta real, re-scan por tick, fallback
   (D7). Teste: lista com/sem dispositivo (mock da lista onde der).
5. **Clock.** Parada em 500 ms sem pulso + offset IN / delay OUT + travar o
   tempo enquanto segue (D8). Testes do ClockSync.
6. **UI.** Options > MIDI: lista de portas com a ativa, toggles master/slave,
   canal do mapping, Learn (liga/desliga, último aprendido, lista, limpar),
   âncora adaptativa por dispositivo, offset/delay. LED já existe.
7. **Docs + entrega.** `docs/midi.md` §3 (a camada agora inclui tocar ao
   vivo + Learn + adaptativo) e §4.3 (task-194 decidida, com a data e a ordem
   do Elton); `state.md`; skill de QC; gates; commit + push.

## Gates (antes de reportar)

- `cargo +nightly-2026-10-18 fmt --all --check` (100 col, nightly pinada).
- `cargo clippy --all-targets -- -D warnings` (o que a VM deixar rodar).
- `cargo test -p orb-player --lib midi` (testes novos + existentes).
- `cargo test -p orb-ui --lib midi` + `crates/orb-ui/tests/midi.rs`.
- `cargo test -p orb-engine --test corpus_golden` (byte-idêntico sem MIDI).
- Suíte orb-ui completa vs a base conhecida (lib 230/0 + os 6 `wired`
  conhecidos — a lista NÃO cresce).
- `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`; nada de build concorrente com
  as outras frentes.

## Fora do escopo

- Skins/layout (frentes paralelas — não tocar).
- Sampler 3-M4T1C por dentro (frente sampler-909; só rotear para ele, D4).
- VST (frente própria; o mapa adaptativo fica no lugar reutilizável, D5).
- Quick Mapping editável (20 CCs, task-188) e Program Synth from Keyboard
  (task-189) — próximos passos do R1, não deste plano.
- Versão DJ / Traktor — depois do VST3.
