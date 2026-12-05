# best-of-three — unir Acid-Recall + F38 + Reborn (plano)

**Ordem:** Elton, 05/12/2026 13:18 — unir o melhor dos três (Acid-Recall +
F38 + Reborn) com skin mista + integrar as funções de cada.
**Aprovado 13:31** (Decide 1) com a spec por máquina (§1, Elton 13:30) +
adendo MIDI (§1b, Elton 13:31) + refinamento do sampler sem delay/PCF
(Elton 13:39). Revisão da skin 13:31–13:39.
**Base:** main `2c919a1` · **Branch:** `best-of-three` ·
**Fase 1:** este plano (estudo + paleta + preview) ·
**Fase 2:** implementação, SÓ depois que o main tiver o merge do clone
808/909 + a correção MIX do sampler (+ o merge MIDI, se aprovado).
**Fonte:** `~/workspace/research_notes/forks-openrb-338-20261205/report.md`
(20 itens P0/P1/P2) + estudos profundos F38, Acid-Recall, AfterBirth e
skin mista (4 frentes, 05/12/2026).

## 0. Regra honesta — NÃO se clona motor

- **F38** (deenbee/OpenRB-338, HEAD `b6580b3`): restart limpo, sem ancestral
  comum com o upstream — não dá cherry-pick. Lê-se o modelo dele e
  reescreve-se a função no nosso motor.
- **Acid-Recall** (smldms/Acid-Recall, HEAD `89e6057`, v1.1): Windows-first
  (DX12, ASIO/WASAPI, WinMM). O algoritmo é portável; o transporte
  reescreve-se por plataforma (web = Web MIDI + AudioContext; Android =
  android.media.midi/Oboe). Atenção: `meter.rs` e `transients.rs` assumem
  44,1 kHz fixo e blocos de 64 frames — parametrizar no porte.
- **AfterBirth** (verytired/afterbirth, v0.3.0): TS + Vite +
  AssemblyScript→WASM. Só a função se porta, nunca o motor.
- **Portam-se as FUNÇÕES para o NOSSO motor** (bit-exato ReBirth + sampler
  909 + MIDI + VST). Bypass bit-exato: nada muda o som de músicas antigas
  sem o usuário ligar. `.rbs` continua abrindo no stock ReBirth;
  `.rbse` = `.rbs` válido + chunk; `.rbsx` continua.
- **Formatos dos outros NÃO entram:** `.recall` não vira formato nosso;
  `.rbr` do F38 vira especificação — no Reborn vai dentro do `.rbse`,
  nunca como arquivo ao lado.

## 1. Skin por máquina — spec aprovada (Elton 13:30/13:31)

**Status: Decide 1 APROVADO em 05/12/2026 13:31** ("Aprovo a paleta e o
plano"), com a ressalva desta spec por máquina — ela SUBSTITUI a skin
mista do preview anterior (303 gunmetal). O preview anterior fica como
registro (a 303 gunmetal foi descartada).

**Preview:** `~/workspace/your_files/skin-mista-preview.jpg` (2126×1592,
rack completo: FX no topo + 4 fileiras + legenda da spec) ·
**Script:** `~/workspace/tools/reborn-rack-pillow/skin_mista_preview.py`
(re-rodável). Nome sempre **Reborn 338**, nunca F38/OpenRB.

| Máquina | Skin | Detalhe |
|---|---|---|
| TB-303 (×2) | Moderna do PROJETO ORIGINAL (upstream) + melhorias dos forks | Painel claro (creme/prata), knobs prata de ponteiro laranja, zona de steps/piano creme, LFO + GENERATE + LEDs de step (ORB) |
| TR-808 | BLACK | Painel preto metálico, LEDs vermelhos, steps vermelho→amarelo. SEM a tela/placa dos Mods — a placa "Pitch Black Edition" do Acid-Recall NÃO entra |
| TR-909 | ORIGINAL padrão Roland | Creme `#dcd9d0` + laranja `#f08a24`, texto escuro, layout Roland original |
| 3-M4T1C (sampler) | Layout padrão 909 com as NOSSAS cores | Dark + onda verde (o padrão que já usamos); janela de wave; pattern igual ao da 909; LOAD MANUAL por lane/botão (samples carregados à mão). **Sem delay, sem PCF na fileira do sampler** (refinamento Elton 13:39) — a coluna MIX da fileira perde DELAY e PCF (fica DIST/COMP) |
| Rack de efeitos (topo) | NOSSO padrão | Faixa horizontal no topo (PCF / Delay / Dist / Comp + Master), como no nosso mockup |
| Coluna PATTERN + Mixer lateral direito | Padrão da skin moderna do projeto original | Geometria e visual do upstream moderno; FUNÇÕES do ORB (MIX teal, PAN/fader, DIST/PCF/COMP, SOLO/MUTE) |

Paleta (a mesma da mistura anterior — as cores não mudam, só a
atribuição por máquina):

| Cor | HEX | Origem | Onde usa |
|---|---|---|---|
| Gunmetal | `#1B1D1F` | Nossa base industrial | Fundo dos painéis, coluna PATTERN |
| Gunmetal claro | `#232527` | Nossa base | Gradiente do corpo 303 |
| Navy | `#2C3542` | F38 moderno (topo) | Barra superior, corpo MIX |
| Navy claro | `#3B4656` | F38 moderno (corpo MIX) | Degradê do corpo MIX |
| Teal | `#438D92` | F38 moderno (header MIX) | Header da coluna MIX |
| Laranja | `#F08A24` | Comum aos dois | Acentos, headers PATTERN, ponteiros, logo "338" |
| Laranja 808 | `#FF6A1F` | Nossa base | Reserva de acento (808) |
| Madeira | `#6A4228` | F38 (bochechas) | Bochechas laterais do rack |
| Prata | `#C9CBD1` | Nossa base | Knobs, displays |
| Creme | `#ECEBE5` | F38 moderno (303 clara) | Zona de steps/piano da 303 |
| Texto claro | `#D7D9DC` | Nossa base | Rótulos sobre gunmetal/navy |
| Vermelho clip | `#E5484D` | Acid (medidor 0 dBFS) | Medidor de pico (semântica Acid) |

**O que a spec por máquina muda vs a skin atual:** (1) a 303 deixa o
gunmetal e volta ao painel claro do upstream moderno (a mistura anterior
foi descartada); (2) a 808 vira BLACK sem nenhuma placa de mod; (3) a
909 volta ao creme+laranja Roland original; (4) o sampler é a 909 com
nossas cores e sem delay/PCF na fileira; (5) o rack de efeitos fica no
topo no nosso padrão; (6) PATTERN + MIX seguem o upstream moderno com
as funções do ORB. Geometria e controles não mudam (o layout clonado do
ORB fica).

**Notas:** o Acid não traz cor nova (mesmo art set do F38 moderno —
verificado em `~/workspace/your_files/acid-recall/acid-screenshot.png`:
topo navy, 303s claros com knobs laranja, MIX teal, FX azuis; diferenças:
headers laranja nas lanes da 909 e placa "Pitch Black Edition" na 808).
ORB-338X é a skin que já clonamos. iOpenRB-338: repo dá 404, skin não
verificável. WebBuild = mesma do upstream. A chave TEXTURE do F38
(SKIN 1/2/3 + 5 madeiras com gradientes) encaixa no esquema de 2 skins
do Reborn — avaliar na construção (baixo-médio). O header MIX
dourado-oliva da skin clássica do F38 (`#9E9643`) foi descartado — o
teal moderno ganhou. O painel 303 gunmetal da mistura anterior foi
descartado — a 303 volta ao painel claro do upstream moderno.

## 1b. Escopo aprovado — funções MIDI (adendo Elton 13:31)

A aprovação do plano (13:31) inclui as funções MIDI que o Elton pediu
nesta madrugada (05/12):

(a) **Standalone — PRONTO no branch `midi-standalone`** (HEAD `2d54b5e`,
QC APROVADO): sync master/slave, leitura nativa de teclados
(auto-detect, re-scan), MIDI Learn + mapa adaptativo por máquina (303 =
funções de tecla, 808/909 = triggers de bateria, sampler como 909).
**O merge NÃO está decidido aqui** — continua pendente de aprovação
separada do Elton; só o escopo está registrado.

(b) **No VST:** notas de teclado/pads via host, gravação no pattern,
MIDI Learn, mapa adaptativo — parte da construção final do VST3
(Fase 6/7 do ROADMAP).

(c) **P0-12 (MIDI clock por áudio) é endurecimento do sync** que o
Reborn já tem — não é coisa nova.

## 2. Funções a portar — ordem P0 (Fase 2, item por item, deploy por item)

Cada item: frente própria (ou sub-frente), gates + QC + revisor
independente antes de oferecer o merge, deploy por item (ver §5).

### P0-1. Tracker ORB-TKR (F38) — esforço alto — maior valor
- **O que é:** editor tracker da música inteira em janela própria
  (`crates/orb-ui/src/tracker.rs`, 1.734 linhas). Linhas = semicolcheias;
  visões Song (música inteira, PAT = automação de pattern) e Pattern (16
  linhas). Colunas PAT + NOTE/acento/slide por 303, PAT + canal por
  instrumento de bateria, uma track por controller de cada track RBS.
  Entrada por teclado no layout clássico (Z S X D C V G B H N J M + Q W E…,
  2 oitavas). Compact: canal vazio estreita para 14 px com o nome.
- **Porte:** UI pura sobre setters que o Reborn já tem
  (`set_tb303_step`, `Link::set_pattern`, automação por
  `delete/insert_track_events`). Save = `.rbs` 4.2 normal — nenhum formato
  novo. Adaptar nomes `Link`/`song` aos nossos. 5 testes no arquivo.
- **Aceitação:** abrir o tracker, editar nota/acento/slide/pattern por
  teclado, salvar e reabrir byte-idêntico no `.rbs`; Compact funciona;
  teste com a Reborn AI gerando a track (é a casa dela — editor de arranjo).

### P0-2. Master Rack (F38) — esforço alto — EQ+comp+limiter+presets numa frente
- **O que é:** rack de saída estéreo pós-master (`docs/master_rack.md`,
  `docs/master_rack_dsp.md`, `crates/orb-engine/src/master_rack.rs` 1.994
  linhas + 1.162 de testes, `masterrack.rs` 2.779 linhas). Regra de ouro:
  motor intocado, bypass = saída bit a bit, latência zero. Cadeia: trim
  ±12 dB → Sub Clean (HP 24 dB/oct, 20–40 Hz) → ORB-EQ1 (6 bandas RBJ,
  shelf 80 Hz/11 kHz, bells 250/900/3000/6500 Hz, ganho ±12 dB, Q 0,3–10,
  alvo Stereo/Mid/Side, low/high-cut) → width 0–200% + bass-mono 60–150 Hz
  → saturação tanh com ADAA → compressor VCA (knee, release auto,
  sidechain HP, makeup, mix paralelo) → limiter ORB-LIMAX (lookahead 64
  amostras, true-peak 4×, teto −3 a −0,1 dBTP, soft-clip opcional) →
  medidores (pico in/out, GR, LUFS momentâneo/curto BS.1770, correlação).
- **Porte:** reescrever o DSP no nosso `orb-engine` (Rust puro,
  determinista, `no_alloc` — manter). Settings e presets = copiar os
  valores (rack: Default, Console Glue, Acid Club Punch, 90s Warehouse
  Rave, Wide & Loud, Clean & Transparent, Warm Analog Tape; EQ: 12;
  Vinyl: 9). `.rbr` (TOML) vira especificação dentro do `.rbse`.
  Export 24-bit (`hires.rs`: `wav24`, resampler 44,1→48 kHz polifase)
  portável quase direto — vai junto (baixo-médio).
- **Vinyl fica para depois** (+1 frente): o mais caro e o menos essencial;
  o doc admite que o caráter é de desenho, não medido.
- **Aceitação:** bypass bit-idêntico (corpus_golden); ativo muda o som
  como o F38 (comparar renders); presets carregam; export 24-bit sai
  24-bit 44,1/48 kHz; latência compensada no export.

### P0-3. Piano Roll v1 + autoplay (F38) — esforço médio-alto
- **O que é:** editor piano-roll por 303 (`tb303_editor.rs`, 1.236 linhas):
  16 steps × 37 semitons (C1–C4), ferramentas Arrow/Pencil/Eraser, notas
  vermelhas estilo Reason. Autoplay: toca a nota editada via preview
  (mesmo mecanismo do pitch preview que o Reborn já tem).
- **Porte:** UI sobre `Step303` + preview existente. Nada de motor.
- **Aceitação:** editar nota por drag/duplo clique, autoplay soa a nota,
  pattern salvo é `.rbs` padrão.

### P0-4. Patterns TR 32/64 + COPY/PASTE/DUP/FOLLOW (Acid) — médio-alto
- **O que é:** só 808/909 (TB continua 16). LENGTH 16/32/64 revela 2/4
  páginas de 16 steps; COPY/PASTE/DUP + FOLLOW; rack e knobs fixos.
  Modelo: `PATTERNS=32`, `EXTRA_STEPS=48`; os 16 primeiros steps ficam
  nos bytes nativos `.rbs` (194 bytes/pattern); steps 17–64 vão no Bank.
- **Porte:** modelo de dados puro, totalmente portável. No Reborn vai no
  `.rbse` (extensão sobre o `.rbs`) — mesmo desenho do `.recall` deles
  (container com checksum), sem adotar o formato `.recall`.
- **Aceitação:** pattern 32/64 toca inteiro, salva e reabre; `.rbs`
  padrão exportado toca os 16 primeiros steps em qualquer versão.

### P0-5. Arpejadores TB chord + pattern (Acid) — médio
- **O que é:** dois arpejadores independentes, só UI (`arpeggiator.rs`,
  331 linhas + `docs/arpeggiator.md`): 9 acordes, 6 ordens, oitavas 1–3,
  length 1–16, ritmo `every`, `accent_every`, slides, seed. Preview
  não-destrutivo → "Apply to pattern" gera pattern TB normal (98 bytes).
  Função `render()` pura e determinística.
- **Porte:** 100% portável, função pattern→pattern. Undo de 1 nível por TB.
- **Aceitação:** preview não altera o pattern; Apply gera pattern válido;
  mesma seed = mesmo resultado.

### P0-6. Playheads + BPM estimate + marcadores no sampler (Acid) — médio
- **O que é:** a janela de wave que o Elton pediu (12:53). Playheads
  source/musical (linha branca 2px + bolinha); trim por arrastar alças
  (duplo clique reseta 0–1); BPM estimate por envelope de novidade +
  autocorrelação 50–200 BPM (viés p/ 120, interpolação parabólica);
  botões ÷2/×2; `USE ~N BEATS`; marcadores assistidos (máx. 16, detecção
  por transientes); histórico com undo/redo e coalescência de gestos.
- **Porte:** portável; adaptar playheads ao sampler motor-909; parametrizar
  o 44,1 kHz fixo. Alimenta direto a frente sampler-MIX (janela de wave).
- **Aceitação:** abrir a wave de uma lane, ver playhead andando, estimar
  BPM, aplicar metade/dobro e marcadores, trim persistido no SMPL.

### P0-7. Bitcrusher F38-BCSH (F38) — médio — ganho rápido
- **O que é:** DSP pequeno e autocontido (`master_rack.rs` l. 409–478):
  3 modos (Bitcrush / High Crush / Sine Crush), rate 0–1 → 44,1 kHz a
  1 kHz em curva exponencial, bits 1–16 contínuo, mix, level −24 a +6 dB.
  High Crush só tritura acima de 250 Hz (graves limpos). UI: display de
  LEDs + knobs RATE/BITS + seletor + MIX + fader LEVEL.
- **Porte:** vive dentro do Master Rack no F38 — implementar como unidade
  dele (P0-2), mas o DSP pode ir antes sozinho.
- **Aceitação:** 3 modos soam diferentes; bypass = silêncio no efeito;
  salvo no `.rbse`.

### P0-8. Medidores de pico + CLIP latch (Acid) — baixo-médio
- **O que é:** `meter.rs` (93 linhas): medição por sample, release
  24 dB/s, hold de pico 1 s, latch CLIP 3 s, clip em 0 dBFS. UI: escala
  de 10 segmentos, vermelho ≥0 dB, laranja ≥−6 dB, verde abaixo.
- **Porte:** lógica portável, só trocar as constantes (44,1 kHz, bloco 64).
  Alimenta o medidor do Master Rack (P0-2) e a faixa MIX.
- **Aceitação:** pico/hold/clip com os tempos certos; NaN/Inf acende clip
  em vez de sumir.

### P0-9. Stems WAV + WAV master (AfterBirth) — médio
- **O que é:** export WAV 16-bit stereo master + stems em zip sem
  compressão (`00-master.wav`, `01-ab-303-1.wav` … `05-ab-606.wav`,
  `06-delay-return.wav`), sample-aligned, pós-fader/inserts, com o
  contrato "stems somam de volta ao master" (testado por e2e lá).
- **Porte:** adaptar ao nosso motor (nossas 5 máquinas: 2×303, 808, 909,
  3-M4T1C — sem 606 por enquanto). Vídeo fica para depois (só existe no
  navegador via `getDisplayMedia` + `MediaRecorder`).
- **Aceitação:** zip com as faixas; soma das stems = master (antes do
  COMP e fader master); nomes por máquina.

### P0-10. UP/DN por step + STEPS polimétrico (AfterBirth) — médio
- **O que é:** por step da 303, botões UP/DN (oitava ±1); STEPS 1–16 por
  máquina — pattern mais curto faz loop próprio (polimetria entre
  máquinas). 32 patterns por máquina (A1–D8), troca em fila, SHUFFLE por
  pattern.
- **Porte:** UI do editor + lógica de comprimento por pattern no nosso motor.
- **Aceitação:** step sobe/desce oitava; máquinas com STEPS diferentes
  andam em polimetria sem quebrar o sync.

### P0-11. Melhoria do GENERATE (Acid) — baixo-médio
- **O que é:** motivo de 4 notas + peso de acorde nas batidas fortes,
  consonância LINK TB no ciclo completo, gramáticas de bateria
  (Techno/IDM/Break). Melhoria do GENERATE que o Reborn já tem — não
  substituto.
- **Aceitação:** GENERATE com a opção ligada soa mais musical; desligado,
  comportamento antigo idêntico.

### P0-12. MIDI Clock por áudio (Acid) — baixo-médio
- **O que é:** `clock.rs` (323 linhas): master com acumulador de fase
  fracionária (24 ppq, Start/SPP/Continue/Stop/Clock, sem alocação na
  thread de áudio); slave com média de 96 intervalos, rejeição de jitter
  (janela 6–130 ms, mudança de tempo só após 3 intervalos consistentes
  desviando >8%), timeout 500 ms → CLOCK LOST, IN offset ±500 ms.
- **Porte:** algoritmo portável; transporte WinMM reescreve por
  plataforma. Endurecimento do sync master/slave que o Reborn já tem.
- **Aceitação:** sync estável com jitter; CLOCK LOST após 500 ms sem clock.

### P0-13. Modelo CI/Pages (AfterBirth) — baixo
- **O que é:** um workflow só — job `check` (typecheck + testes + e2e)
  com `upload-pages-artifact`, job `deploy` com `needs: check`, só de
  `main`, nunca de PR; job `release` só em tag `v*` (notas = mensagem da
  tag anotada); `base: './'` relativo.
- **Porte:** adaptar o `pages.yml` do Reborn: gate de testes antes do
  deploy, deploy só de main, release por tag anotada.
- **Aceitação:** PR não deploya; main só deploya com os testes verdes.

## 3. P1/P2 — depois da Fase 2

| Item | De | Esforço | Nota |
|---|---|---|---|
| Acessibilidade NVDA (modo leitor de tela) | dengopaiv/accessible (115 commits) | Alto | Frente inteira; precisa de teste NVDA no Windows; NÃO copiar a remoção do VST3 |
| Saídas por máquina no plugin (Mix + 303-1/2, 808, 909) | Upstream | Médio | É a história dos 4 canais independentes na DAW |
| `orb to-json` / `from-json` + `orb levels` | Upstream | Baixo-médio | Ajuda a Reborn AI (música como texto) e o QC |
| Splash animada + TEXTURE + madeiras | F38 | Baixo-médio | Acabamento; combina com o "logo grudado" |
| Multi-toque + áudio em fundo (lição iPad) | tocoloro/iOpenRB-338 | Médio | Ponto para Android/web |
| 606 (máquina nova, 7 vozes, zero knobs) | AfterBirth | Médio | DSP pequeno (~110 linhas TS); depois |
| C ABI orb-ffi (embutir motor+UI) | skottieb | Alto | Caminho DJ/Traktor; longo prazo |
| Tocar 303 por teclado no VST (legato/accent/velocidade) | SolidJoke/rebirth-vst | Baixo-médio | Adotar a semântica, não o código (base velha) |
| Export de vídeo (captura de aba) | AfterBirth | Baixo-médio | Só web |
| MODS Devil Fish / DBS | AfterBirth | Alto / médio | Depois, como per-instance mods; LADDER não entra |
| FX avulsos (PCF/Distort/Delay) como plugins | gitribs | Médio-alto | Linha de produto, não função |
| Song em texto + AUTO | AfterBirth | Médio | Formato de troca/gravação; depois |
| Snaps + exe avulso | F38 | Baixo | Distribuição; baixa prioridade |
| Firmware FM-1 (pedal) | stevexfer/teddai | Muito alto | Curiosidade de longo prazo |

## 4. NÃO portar

| Item | De | Motivo |
|---|---|---|
| Sampler com warp / gater / sidechain | Acid-Recall | Elton descartou; o 3-M4T1C é motor-909 |
| Remoção do plugin VST3 | dengopaiv/accessible | Direção oposta à do Reborn |
| Rebrand para F38 / nome novo | deenbee | O nome é Reborn 338 |
| Projetos `.recall` como formato | Acid-Recall | O Reborn tem `.rbse`/`.rbsx` |
| Motores (F38 / Acid / AfterBirth) | — | Sem ancestral comum / Windows-first / TS-WASM |
| Transporte WinMM / default DX12 | Acid-Recall | Só Windows |
| Filtro LADDER (Moog) | AfterBirth | Fora do escopo 303 |
| `.rbr` como arquivo ao lado | F38 | Vai dentro do `.rbse` |
| ~30 cópias paradas (`ahead 0`) | demais forks | Nada novo |
| Kyoaikun/android, renewid | — | Vazio / snapshot antigo |

## 5. Fase 2 — procedimento

1. **Esperar o main ter:** merge do clone 808/909 + correção MIX do
   sampler (+ merge MIDI, se o Elton aprovar). Não começar a implementação
   antes — a base muda.
2. **Rebase** da branch `best-of-three` no main atualizado.
3. **Item por item, na ordem do §2** (recomendação: abrir com P0-7 +
   P0-8 — bitcrusher e medidores são baratos e alimentam o Master Rack;
   o resto segue a ordem dada). Cada item: frente própria, commit cedo +
   push do branch, gates (`cargo +nightly-2026-10-18 fmt --check`,
   clippy, testes-alvo + `corpus_golden`), QC skill, **revisor
   independente antes de oferecer o merge** (regra 05/12/2026: confere o
   branch contra a ORDEM ORIGINAL do Elton com evidência; o supervisor
   não se auto-revisa).
4. **Deploy por item:** `gh workflow run pages.yml` manual + verificação
   ao vivo no site (um por vez, iterar, deploy, próximo — ordem 04/12).
5. **Compatibilidade em cada item:** músicas antigas byte-idênticas sem a
   função ligada; `.rbs` abre no stock ReBirth; nada de formato novo dos
   outros.

## 6. Decides em aberto (Elton)

1. **Paleta da skin mista** — APROVADO 05/12/2026 13:31 ("Aprovo a
   paleta e o plano"), com a ressalva da spec por máquina (§1) e o
   adendo MIDI (§1b).
2. **Abertura da sequência** — bitcrusher + medidores primeiro (recomendado)
   ou ordem P0 estrita (tracker primeiro)?
3. **Vinyl no Master Rack** — depois (recomendado; caráter não medido).
4. **606** — depois da Fase 2 (recomendado).
5. **Acessibilidade NVDA** — frente separada, precisa de teste no Windows.

## 7. Fontes

- Relatório de forks: `~/workspace/research_notes/forks-openrb-338-20261205/report.md`
- F38: `/tmp/f38` (deenbee/OpenRB-338, HEAD `b6580b3`) — tracker
  `crates/orb-ui/src/tracker.rs`; Master Rack `docs/master_rack.md`,
  `docs/master_rack_dsp.md`, `crates/orb-engine/src/master_rack.rs`,
  `crates/orb-ui/src/masterrack.rs`; Piano Roll
  `crates/orb-ui/src/tb303_editor.rs`; skin `assets/modern_ui/`
- Acid: `/tmp/acid-recall` (smldms/Acid-Recall, HEAD `89e6057`) — patterns
  `crates/orb-engine/src/studio/drums.rs`; arp
  `crates/orb-ui/src/arpeggiator.rs`; sampler
  `crates/orb-engine/src/studio/sampler.rs`, `studio/transients.rs`,
  `studio/warp_editor.rs`; medidores `crates/orb-engine/src/studio/meter.rs`;
  clock `crates/orb-player/src/clock.rs`; gerador
  `crates/orb-ui/src/generator.rs`
- AfterBirth: `/tmp/afterbirth` (verytired/afterbirth, v0.3.0) — grade
  `src/tb303.ts`, `src/drums.ts`; 606 `src/dsp/tr606.ts`; export
  `src/record.ts`, `src/lib.ts`; MODS `src/tb303.ts:21-33`; CI
  `.github/workflows/ci.yml`
- Screenshots: `~/workspace/your_files/f38/` (F38 clássica + moderna),
  `~/workspace/your_files/acid-recall/acid-screenshot.png`,
  `~/workspace/your_files/afterbirth/afterbirth-screenshot.png`
- Preview da skin mista: `~/workspace/your_files/skin-mista-preview.jpg`
