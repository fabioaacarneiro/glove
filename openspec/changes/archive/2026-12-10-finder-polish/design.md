## Context

O Arquivos (`crates/files`) desenha em modo imediato com o glove-ui. A janela pode ser pintada
de três jeitos (parcial anotado, inteiro na CPU, ou pela placa de vídeo: `gpu_paint`, o comum
nas máquinas reais). Fontes e referências: ver `resources.md`.

## Goals / Non-Goals

**Goals:** as seis melhorias pedidas (colunas, Nova Pasta, transições, leque, barra lateral,
prévia de texto) e a opção de desligar as animações.

**Non-Goals:** prévias de imagem/vídeo/PDF nos ícones; animações em outros apps.

## Decisions

### Transições sem foto do quadro anterior
Com a pintura pela placa de vídeo, o canvas da CPU não guarda o quadro anterior: uma foto do
conteúdo antigo dentro do app não é confiável. As transições usam só operações de desenho
comuns, que valem nos três modos:
- **Troca de visão:** o conteúdo novo entra esmaecendo. Por cima dele vai um véu da cor do
  painel, com transparência de 1 a 0 em 180 ms (curva suave).
- **Navegação** (abrir pasta, Voltar, Avançar, barra lateral): o mesmo véu, mais o conteúdo
  deslizando 24 pontos, da direita ao avançar e da esquerda ao voltar. O deslocamento é
  desenhado dentro de um recorte da área do conteúdo, em 200 ms.
- **Triângulo na Lista:** os itens da pasta aparecem em cascata. A cada quadro entram as
  linhas proporcionais ao andamento, e a última que entra esmaece; ao fechar, saem de baixo
  para cima. Tudo em 200 ms, por mais itens que a pasta tenha.

  Alternativa descartada: deslocar as linhas por pixel dentro da tabela. Isso exigia desenhar
  a tabela duas vezes por quadro, com ids e cliques duplicados, ou mudar as camadas de rolagem
  da tabela (subsuperfícies da GPU).
- **Visão em Colunas:** a rolagem horizontal mostrada corre até o alvo em 220 ms.

O andamento é um `Transition { start, dur }` no glove-ui, com uma curva suave e
`ui.wake_after(16 ms)` enquanto corre. Clique e teclado continuam valendo durante a
transição, porque nada fica bloqueado: o estado já é o novo.

### A opção das animações
`appearance.window_animations` (padrão `true`) fica no glove-config e é gravada num atômico
dentro de `Config::load()`, como já acontece com `reduce_effects`. Os apps leem a função
`glove_config::window_animations()`, que só vale `true` com a opção ligada e "Reduzir
efeitos" desligado. Como `Config::load()` roda quando a configuração muda (inotify ou a
conferência periódica), a mudança chega às janelas abertas. A caixa de marcar fica nas
Preferências, em Aparência, ao lado de "Reduzir efeitos".

### Colunas e barra lateral
- **Tabela do glove-ui:** as divisórias do cabeçalho ficam arrastáveis numa faixa de ±4
  pontos, com o cursor `ColResize`. A faixa tem prioridade sobre o clique de ordenar. A
  resposta traz `widths: Option<Vec<f32>>` com as frações novas. O arraste move só a divisória
  (uma coluna cresce, a vizinha encolhe), respeitando os mínimos em pontos.
- **Visão em Colunas:** a borda direita de cada coluna é arrastável.
- **Barra lateral:** a faixa entre ela e o conteúdo é arrastável.
- **Gravação:** as larguras ficam nas preferências do Arquivos (`preferencias.rs`), gravadas
  ao soltar o botão.

### Nova Pasta numa janela
Uma janela fixa do próprio Arquivos (`NEW_FOLDER_WIN`), como o Quick Look, com título "Nova
Pasta", o campo e os botões Cancelar/Criar. O nome proposto vem de uma função pura
`untitled_name(existe)`: "Pasta sem título", depois "Pasta sem título 1", "2", e assim por
diante. Ela é testada sem disco.

### Leque inclinado
O ângulo do item na posição `s` acompanha a tangente da curva `dx = bend·s²`:
`θ = atan(2·bend·s / FAN_STEP) · 0,6`, limitado a 18°. Com a curva cheia (bend 1,25) e 12
itens, o topo fica em ≈ 15°. O item é desenhado na própria camada e posto girado em torno do
centro do ícone, com `Transform::from_rotate_at`. O teste de clique gira o ponto ao contrário
antes de testar a caixa reta. O painel ganha margem em cima para a etiqueta girada do topo.

### Prévia de texto
A folha e a decisão "é texto" ficam no glove-paint (`textpage.rs`), para servir ao Arquivos,
à mesa e ao compositor, em três partes:
- `is_text(path)`: extensões de texto e de código, ou o começo em UTF-8 sem bytes nulos.
- `read_head(path)`: no máximo 8 KB.
- `render(texto, extensão, lado_px)`: a folha com o canto dobrado, as linhas em fonte
  monoespaçada e a extensão grande, como o `text_page` do mide.

O Arquivos ganha um cache de prévias com uma thread, chave (caminho, data, tamanho), que só
vale para ícones de 32 pontos ou mais. A pilha do Dock usa a mesma thread de miniaturas que já
tem para as imagens.

## Quem julga
- **Testes automáticos**, independentes do desenho:
  - nomes da Nova Pasta;
  - frações das colunas (mínimos e soma 1);
  - ângulo do leque por posição, e o clique na etiqueta girada;
  - `is_text` com arquivos de texto e binários;
  - a folha gerada: pixels escuros nas linhas e a extensão desenhada;
  - o andamento da transição, que vale 1 com as animações desligadas.
- **Capturas na sessão oculta:**
  - a cor de um ponto do conteúdo em quadros no meio da transição precisa ser intermediária
    entre a do véu e a do conteúdo final;
  - o ângulo do topo do leque é medido pelos pixels da etiqueta (inclinação da borda de cima).

## Risks / Trade-offs
- **Cascata no triângulo em vez de deslize por pixel:** é mais simples e robusta, mas menos
  fiel ao Mac. Fica registrada para uma melhoria futura na tabela.
- **Rodar a etiqueta do leque:** a rotação borra levemente o texto. Mitigação: o filtro
  bilinear só na camada girada, e ângulo zero no item de baixo.
