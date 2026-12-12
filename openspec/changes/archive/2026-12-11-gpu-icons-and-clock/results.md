# Resultados (sessão oculta, GPU emulada forçada)
- Painel de Widgets aberto: preparar o quadro de cada segundo 0,26 ms em média, 0,34 ms no pior (antes ~2–3 ms, o relógio redesenhado inteiro).
- `tools/gpu-audit` (preparar no compositor, média / p95 / pior ms): dock_hover 1,21 / 2,95 / 7,29 → 1,04 / 2,91 / 5,34; os outros cenários sem mudança fora do ruído.
- Capturas: relógio em escala 1 e 1,25 (o ponteiro dos segundos anda entre as capturas), Dock com os ícones do Glove e do Mide.
