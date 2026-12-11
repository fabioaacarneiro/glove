# Fontes

- **Referência de comportamento:** o Launchpad do macOS (10.7 a 10.15). Grade de 7 colunas × 5 linhas por página. Pasta aberta em faixa com 7 × 3 por página e bolinhas próprias. Páginas que seguem o arrasto e assentam com freio. É a regra que o usuário pediu em 11/12/2026.
- **Smithay 0.7** (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/smithay-0.7.0`): `TextureRenderElement`, `TextureShaderElement`, `GlesRenderer::compile_custom_texture_shader`.
- **Código de referência no próprio Glove:**
  - `JIGGLE_SHADER` e `jiggle_elements` (render.rs): peças giradas na GPU, já usadas no modo de edição.
  - `FAN_SHADER` (render.rs): o leque de Downloads, 0.15.90.
- **Medição:**
  - `GLOVE_PROF=1` com `profmark`/`profdump` pelo controle de depuração (`crates/compositor/src/prof.rs`), na sessão oculta (Xvfb + winit).
  - Teste de unidade ignorado `bench_launchpad_frame` (GLOVE_LAUNCHPAD_BENCH=1).
