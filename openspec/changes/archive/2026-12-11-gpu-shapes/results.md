# Resultados
- `shape_check` (GPU emulada; menu, Forçar Encerrar, calculadora, calendário, mostrador do relógio, aviso de volume, rótulo do Dock; temas claro, moderno, moderno-escuro e grafite; escalas 1, 1,25 e 2): diferença máxima por canal de 10 a 54, só em pixels da borda (no máximo 28 pixels por peça acima de 24).
- `tools/gpu-audit` (preparar no compositor, média / p95 / pior ms): dock_hover 1,04 / 2,91 / 5,34 → 0,28 / 0,34 / 4,77; expose pior 3,55 → 0,49; os outros cenários sem mudança fora do ruído.
