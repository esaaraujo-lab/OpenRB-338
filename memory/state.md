# state.md — fullscreen-no-deform

Ordem do Elton (05/12/2026 16:30): o modo tela cheia no APK não pode deformar
os instrumentos — hoje deforma para baixo. Corrigir agora o webapp.

Problema: `Layout::stretched` + `grow_rows` (Frente A/B, no main) estica o
rack de forma anisotrópica para preencher a tela — em celular alto o
esticamento é vertical e os instrumentos deformam para baixo.

Solução: escala UNIFORME no modo tela cheia — o rack escala por igual nos
dois eixos, preserva a proporção original, centraliza na tela; a sobra
preenche com o fundo do app. Vale para webapp e APK (o APK carrega o webapp
ao vivo). Clássico nunca estica — manter.

Base: main 197b566. Branch: fullscreen-no-deform.

PLANO (levantamento 16:31): o caminho da deformação é `App::show` em
`crates/orb-ui/src/app.rs` — `tall_height(area, size)` calcula a altura que
preenche a área na escala da largura, `tall_skin`/`Skin::stretched`/
`Layout::stretched`/`grow_rows` esticam as fileiras na vertical, e o
`View::fit_size` depois encaixa o painel esticado na tela. Numa janela
390x844 o painel vira 624x1350.4 (fileiras 1.825x mais altas) — é o
"deforma para baixo" do Elton. O `View::fit_size` JÁ faz escala uniforme
(min das razões, centralizado) e o `backdrop` JÁ pinta o desk sobre toda a
área — então basta parar de esticar: o painel volta a 624x740, escala
uniforme, desk em cima/embaixo.

Remoção total do caminho de esticar (nada fica para reativar por acidente):
- app.rs: `tall_height` + teste, `TallCached`/`tall_cached`, `tall_skin`,
  bloco do stretch no `frame()` + stretch do crossfade; docs.
- skin/mod.rs: `Layout::stretched`, `grow_rows`, `Skin::stretched`.
  `row_of_section` e ROW_TOP/ROW_H/ROW_COUNT FICAM (o modo foco e o
  rack_layout usam; só o doc perde o framing "tall layout").
- skin/svg.rs: `stretched_skin`, impl `Skin::stretched`, teste
  `the_tall_panel_grows_its_rows`.
- tests/tall_window.rs: reescrito como teste do fit uniforme (base place
  continua valendo; escala igual nos eixos; desk acima/abaixo).
- tests/classic.rs: `the_classic_skin_does_not_stretch` vira teste de fit
  uniforme nas duas skins. tests/collapse.rs: o teste da janela alta usa
  o step da 808 como ponto "não é o step da 909" no lugar do "stretched
  place". layout.rs: rename `the_rows_leave_clean_cuts_for_the_grow`.
- rack_layout.rs:319 e backdrop.rs: só o comentário (o rack modular cresce
  por conteúdo, não por janela — comportamento mantido).
- docs/web.md (Mobile fit) e docs/ui_spec.md §19: texto novo.

Verificação: `cargo check -p orb-ui`, `cargo test -p orb-ui --lib`,
testes de integração tall_window/collapse/classic um por vez
(CARGO_BUILD_JOBS=1, a VM mata builds sob carga), fmt nightly pinado,
clippy, `corpus_golden`.
