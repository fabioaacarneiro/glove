## Why
Continuação do pedido de 11/12/2026. Os retângulos arredondados, os círculos, as elipses e os degradês dentro das peças ainda eram pintados pela CPU e enviados como imagem. Exemplos: o destaque dos menus, os botões da calculadora, os círculos do relógio e a prateleira do Dock.

## What Changes
- `rrect4`, `circle` e `oval` lembram a geometria do caminho que fizeram. No modo GPU, `fill` e `stroke` desses caminhos, com cor lisa ou com degradê linear ou radial de até 8 paradas, viram `GCmd::Shape`.
- Um programa GL novo desenha cada forma pela distância até a borda, com 1 px de suavização, e calcula o degradê por pixel (cores misturadas sem o alfa, como o tiny-skia).
- Na CPU, a forma é pintada pelo mesmo caminho e a mesma tinta de antes (pixels iguais). Sem o programa, ela vira imagem.
- Exemplo `shape_check` (glove-ui): cada peça cheia de formas, desenhada pela GPU, contra a mesma lista tocada na CPU.

## Capabilities
### Modified Capabilities
- `gpu-drawing`

## Impact
`ui/crates/paint/src/{draw,gpu,gl}.rs`, `ui/crates/ui/src/gpu.rs`, `ui/crates/ui/examples/shape_check.rs`.
