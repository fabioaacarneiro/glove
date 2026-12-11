## Contexto

O mapa do código atual está em `crates/compositor/src/grade.rs`.

- **Desenho da grade:** `draw_grade_grid` monta numa tela do tamanho da área uma cópia de cada ícone (CPU), e `to_tex` manda essa imagem inteira para a GPU. Isso acontece sempre que a chave muda, e o item sob o mouse (`selected`) faz parte da chave.
- **Peças na GPU, já existentes:**
  - o modo de edição (`grade_build_jiggle` + `JIGGLE_SHADER`) usa uma textura por ícone;
  - a animação da pasta (`build_fold_gpu`) usa camadas prontas.
- **Liberação de memória:** depois de 60 s fechada, a grade descarta também os ícones (`tiles`).

## Decisões

### 1. Layout fixo 7 × 5
`Layout::new` passa a ter `cols = 7` e `rows = 5`. Os tamanhos vêm da área livre:
- `tile_w = (largura − 2·margem) / 7`, com margem = 6% da largura (no mínimo 40 pt);
- `tile_h = altura útil / 5`;
- `icon = min(tile_w · 0,62, tile_h − 46)`, limitado a 48..128 pt e arredondado para par.

### 2. Pastas paginadas (7 × 3)
- Novo estado `fpage` (página da pasta).
- A faixa tem `rows = min(3, ⌈n_página/7⌉)` e, com mais de uma página, uma linha de bolinhas (22 pt).
- `grade_slots` devolve só os apps da página atual da pasta; os índices de clique, arrasto e seleção continuam absolutos na lista da pasta (`fpage·21 + k`).
- O arrasto de um app dentro da pasta coloca o espaço na página atual.

### 3. Deslocamento de página contínuo
O estado `view_off` (pontos, positivo = a página atual está deslocada para a direita) substitui a imagem da página que sai. A cada quadro são desenhadas:
- a página `page` em `x + view_off`;
- se `view_off ≠ 0`, também a vizinha (`page − 1` em `view_off − W`, ou `page + 1` em `view_off + W`).

`W` é a largura da área. Os três modos de mudança:
- **Trocar de página** (rodinha, teclado, bolinhas): `view_off += dir · W` e o deslocamento anima até 0 com ease-out cúbico em `slide()` (320 ms; "Reduzir efeitos" encurta).
- **Arrastar:** `view_off = dx` do mouse; nas pontas, `dx · 0,3` (cede pouco).
- **Soltar:** se `|dx| > 15% de W` ou a velocidade passa de 0,6 pt/ms, troca de página. O deslocamento continua de onde está até 0, sem salto.

A pasta tem o mesmo par (`fpage`, `fview_off`), com `W` = largura da área.

### 4. Cena em peças na GPU
O caminho `jiggle` vira o caminho normal (`tiles_on`). Ele vale sempre, menos em três casos:
- pasta aberta junto com edição, arrasto ou renomeação (fica o desenho na CPU, como hoje);
- busca sem resultado (a mensagem);
- animação da pasta (camadas `fold_gpu`).

Cada ícone visível vira um elemento com `(posição, ângulo, zoom, opacidade)`. O destaque do item sob o mouse é uma textura pequena (um retângulo arredondado translúcido), posta por baixo do item. Mudar de item troca só a posição dele.

**Pasta aberta e parada:**
- As camadas `fold_gpu` (página sem a pasta, quadro da pasta, faixa, borda e brilho) passam a valer também com a pasta parada.
- A faixa (`body`) deixa de levar os apps desenhados nela. Os apps da página da pasta são peças à parte, com corte vertical na altura da faixa enquanto ela abre (`mem_part` com recorte).

### 5. Ícones prontos
- **Fechada:** a grade não descarta mais `tiles` (CPU, ~100 kB por ícone a 1,25×). Depois de 60 s, só as texturas da GPU, o fundo e o campo vão embora.
- **No login:** quando a leitura dos apps termina com a grade fechada, `grade_prewarm` começa. A cada 8 ms ele prepara ícones até gastar 4 ms, na ordem da grade (página 1 primeiro, depois os apps das pastas). Ele para quando acaba, quando a grade abre ou quando algo muda.
- **Ao abrir:** `prepare_grade` desenha os que faltam até 6 ms por quadro e pede outro quadro enquanto faltar algum.

### 6. Entrada
- **Botão no fundo:** apertar fora dos itens deixa de fechar na hora. Vira um `Press` com `hit = Empty`, e soltar sem mover fecha (ou fecha a pasta, ou sai da edição), como antes.
- **Arrastar fora do modo de edição:** mover mais de 6 pt na horizontal vira arrasto de página. Na vertical sobre um ícone, continua o arrasto do ícone (entra no modo de edição).
- **No modo de edição:** tudo continua como hoje.

## Quem julga
- **Desempenho:** os números do próprio compositor (`profdump`: `prep_avg`, `prep_p95`, `render_avg`) na sessão oculta, comparados com o binário 0.15.90 instalado, nos mesmos roteiros (script `bat-launchpad.sh`).
- **Visual:** capturas da sessão oculta em tema claro e escuro.
- **Contagem de páginas e da pasta:** testes de unidade.
