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
