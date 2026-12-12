## Why
Continuação do pedido de 11/12/2026: levar para a GPU o que ainda era pintado pela CPU. Depois da 0.15.96, sobravam duas coisas. Os ícones entravam na lista de comandos como pixels copiados a cada desenho. O relógio do Painel de Widgets era redesenhado inteiro a cada segundo, gastando cerca de 2 a 3 ms.

## What Changes
- `gpu::Pic` (pixels compartilhados, sem cópia) e `Canvas::draw_frozen`: na GPU, só a referência entra na lista; a placa guarda a textura (por id) e a reposiciona.
- O cache de ícones do Glove e o dos temas de ícones (Mide e outros) passam a usar `draw_frozen`. Vale para o compositor e para os apps.
- O relógio do Painel é dividido em mostrador, ponteiros e vidro. Os ponteiros são texturas que a GPU gira com o shader do leque de Downloads (`turned`), e a CPU não desenha nada por segundo. Se o programa não compilar, o relógio volta a ser desenhado inteiro pela CPU.

## Capabilities
### New Capabilities
### Modified Capabilities
- `gpu-drawing`

## Impact
`ui/crates/paint/src/{gpu,draw,icons,sysicons,widgets}.rs`; `crates/compositor/src/{render,dashboard}.rs`.
