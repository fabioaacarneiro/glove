## Context
A Fase 27.7 criou o caminho: `chrome_canvas` (privado) grava em vez de pintar quando `set_chrome_gpu(true)`; `shell::to_tex` guarda a lista; o render chama `gpuchrome::render` uma vez e usa a textura (com volta à CPU se falhar). Caminhos, degradês e imagens dentro da lista ainda são pintados pela CPU como "pedaços" (patches): o ganho é maior em texto e retângulos.

## Decisions
- Tornar `chrome_canvas` público (`gpu_canvas`) e usá-lo em toda peça consumida por `to_tex`. Nenhum caminho novo: o mesmo desenhista, a mesma reserva.
- Excluir quem lê pixels (`pixmap()` depois de pintar) e os cursores.
- Medir com `tools/gpu-audit` e com `GLOVE_GPU_PAINT_SOFTWARE=1` na sessão oculta (força a GPU emulada) para conferir os pixels; os tempos de CPU contam a gravação.

## Risks
- Peça cuja lista seja quase toda "pedaço" (ícones) não ganha nada: aceitável, sem perda.
- Textura com lista é desenhada no primeiro uso: o preparo do splash já aquece texturas (`startup_warm_gpu`).
