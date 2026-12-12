# Resultados (sessão oculta, GPU emulada forçada com GLOVE_GPU_PAINT_SOFTWARE=1)

`tools/gpu-audit`, preparo do quadro pelo compositor na CPU (média / p95 / pior, ms):

| Cenário | 0.15.95 | 0.15.96 |
|---|---|---|
| dock_hover | 1,22 / 3,77 / 6,70 | 1,21 / 2,95 / 7,29 |
| menus | 3,20 / 7,24 / 7,24 | 2,78 / 5,90 / 5,90 |
| expose | 0,30 / 0,34 / 3,09 | 0,26 / 0,28 / 1,91 |

Os ícones (do Dock e da mesa) continuam rasterizados pela CPU dentro da lista (como imagem): o ganho está no texto, nos retângulos e nos painéis. Na GPU emulada os tempos de desenhar não se comparam com a máquina real.

Teste `compositor_pieces_match_cpu`: Forçar Encerrar, rótulo e indicador do Dock, rótulo do Exposé, aviso de volume, roda de saída, barra e botão dos widgets — lista tocada = pixels da CPU (diferença ≤ 4) em claro e moderno-escuro, escalas 1 e 1,25. Capturas conferidas: Dock com rótulo, Painel de Widgets e Exposé.
