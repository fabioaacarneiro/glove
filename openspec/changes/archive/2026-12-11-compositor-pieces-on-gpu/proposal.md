## Why

O usuário pediu (11/12/2026) que tudo o que ainda é desenhado pela CPU passe para a GPU, para ter o menor tempo de resposta possível. A Fase 27 já levou para a GPU os menus, a barra de menus, a Busca Rápida, os títulos das janelas e os apps do kit. As outras peças do compositor ainda são pintadas pixel a pixel pela CPU (tiny-skia) antes de virar textura: Dock (prateleira, rótulo, separador, indicador, ícones), ícones da mesa, retângulo de seleção, Exposé (rótulos, faixa das mesas), alternadores de app e janela, Forçar Encerrar, Central de Controle, avisos de volume e brilho, painel de bloqueio, telas de saída, avisos, Mission/mesas, Launchpad (fundo, bolinhas, pastas) e outros.

## What Changes

- `glove_paint::chrome::gpu_canvas` (público): a tela das peças do compositor em modo gravação quando a GPU está ligada; a lista de comandos vai para a textura pelo desenhista GLES do compositor (`to_tex` já aceita listas).
- Todas as peças do compositor que viram textura por `to_tex` passam a usar `gpu_canvas`, no glove-paint e no próprio compositor.
- Ficam na CPU, de propósito: os cursores (vão para o plano de cursor da placa como pixels), o que lê os próprios pixels depois de pintar (recortes do painel de início, miniaturas de captura, papel de parede, protetor de tela, miniaturas de janelas) e a reserva sem GPU.
- Bateria: a auditoria da Fase 27 (`tools/gpu-audit`) antes e depois, e os quadros de primeiro uso.

## Capabilities

### New Capabilities
- `gpu-drawing`: o que o compositor desenha pela GPU e o que fica pela CPU.

### Modified Capabilities

## Impact

`ui/crates/paint/src/chrome.rs`, `widgets.rs`; `crates/compositor/src/{grade,mesas,avisos,minimize,shell}.rs`. Sem mudança de configuração; `GLOVE_NO_GPU_CHROME=1` e Preferências ▸ "Desenhar sem a placa de vídeo" continuam valendo para todas.
