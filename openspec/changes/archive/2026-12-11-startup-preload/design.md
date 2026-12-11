## Contexto
A abertura já prepara a mesa por etapas: no primeiro quadro só o splash, depois o papel de parede, depois a barra e, por fim, tudo. Ela já espera a conferência dos monitores (`display_checked`). O Launchpad já tem um pré-aquecimento (`grade_start_prewarm`) que começa quando a lista de apps fica pronta.

## Decisões

**Splash em peças.**
- **Barra:** `chrome::startup_bar()` e `screens::startup_modern_bar()` (glove-ui) dão o retângulo da barra no painel.
- **Texturas:** o compositor guarda `base`, o painel do passo com a barra vazia (refeito na troca de passo ou de tema), e `full`, o painel com a barra cheia (feito uma vez).
- **Quadro:**
  - `base` inteiro;
  - o corpo da barra, recortado de `full` entre `bx` e `bx + w·p − cap`;
  - a ponta, as últimas `cap = altura` colunas de `full`, posta em `bx + w·p − cap`.
  
  Isso mantém a ponta arredondada sem redesenhar nada.
- **Recorte:** `mem_rect` é um recorte retangular qualquer (o `mem_part` atual só recorta na vertical).

**Papel de parede.**
- **Cache:** `wallpaper::decoded(path)` guarda as imagens abertas (`Arc<Pixmap>`, chave caminho + data + tamanho, até 3).
- **Em segundo plano:** `wallpaper::prefetch(paths)` abre as imagens numa linha de execução separada, e `wallpaper::pending(path)` diz se a abertura ainda não terminou.
- **No compositor:** logo ao criar o estado ele chama `prefetch` com o papel geral e o de cada monitor. Na etapa do papel, enquanto `pending`, a etapa espera, e o splash segue animado sobre o fundo liso.
- **Usuários:** `render_part` (mesa, monitores, bloqueio) e o fundo do Launchpad usam o cache.

**Pré-carregamento.**
- **Fila:** `Startup.preload` é uma fila de etapas, cada uma uma função que devolve "pronta" ou "falta". `prepare_startup`, já na etapa "tudo", roda etapas enquanto o quadro tiver menos de 6 ms gastos.
- **Etapas:**
  1. menus: desenha numa tela descartável o menu do Glove e os menus do app em frente (o cache de letras e ícones fica quente);
  2. Dashboard: `dashboard_build_widgets` (a parte de `prepare_dashboard` que faz as texturas), sem depender da opacidade;
  3. Launchpad: o pré-aquecimento até a página 1 e o fundo prontos (o resto continua depois, como hoje);
  4. Busca Rápida: o painel vazio.
- **Fim:** `startup_tick` segura a barra no fim enquanto `display_checked` for falso ou a fila não estiver vazia, até 4 s.

**Disco.** Uma linha de execução com prioridade baixa (`nice` 19 e `ioprio` idle) lê o binário `glove-apps`, o `index.theme` e os ícones de 32 a 128 px do tema, e as fontes do Glove, com `posix_fadvise(WILLNEED)`. Ela não segura o splash.

## Riscos
- **Esperas no splash:** com muito trabalho, o splash fica mais tempo. O teto de 4 s limita isso, e o que faltar continua depois, como hoje.
- **Memória:** o cache de imagens decodificadas fica com até 3 imagens.
