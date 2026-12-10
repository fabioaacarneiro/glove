## Why

O Arquivos já cobre o dia a dia, mas ainda falta o acabamento que o usuário espera de um Finder:
as colunas da lista e da visão em colunas não se ajustam, a barra lateral tem largura fixa, "Nova
Pasta" cria a pasta sem perguntar o nome, nada se anima (abrir uma pasta, trocar de visão,
abrir um triângulo da lista), a pilha de Downloads do Dock tem a curva mas não o "leque" (os
itens não inclinam) e os arquivos de texto aparecem com o ícone genérico, sem a prévia do começo
do conteúdo com a extensão (".TXT", ".JS"...), que o mide já tem.

## What Changes

- Colunas redimensionáveis arrastando as divisórias: na visão Lista (cabeçalho) e na visão em
  Colunas (a borda de cada coluna). As larguras ficam guardadas.
- Barra lateral redimensionável arrastando a divisória; a largura fica guardada.
- "Nova Pasta" abre uma janela pequena pedindo o nome, já preenchido com "Pasta sem título"
  (ou "Pasta sem título 1", "2"... se já existir) e todo escolhido; Enter cria, Esc cancela.
- Transições animadas no Arquivos: troca de visão e navegação (abrir pasta, voltar, avançar)
  com esmaecimento; abrir/fechar um triângulo da lista com as linhas deslizando; a visão em
  Colunas rolando suave até a coluna nova.
- Uma opção nas Preferências (Aparência) para desligar as animações das janelas; "Reduzir
  efeitos" também as desliga.
- Pilha do Dock em leque: cada item (ícone e nome) inclina acompanhando a curva, como no Mac.
- Prévia de arquivos de texto: uma folha com as primeiras linhas e a extensão em letras
  grandes, no Arquivos (ícones e coluna de detalhes), na mesa e na pilha do Dock.

## Capabilities

### New Capabilities
- `files-finder`: colunas e barra lateral redimensionáveis, janela de Nova Pasta, transições
  animadas do Arquivos e a prévia de arquivos de texto.
- `window-animations`: a opção que liga e desliga as animações das janelas.
- `dock-stack-fan`: a inclinação dos itens no leque da pilha do Dock.

### Modified Capabilities

## Impact

- `crates/files` (lista, colunas, barra lateral, janela de Nova Pasta, transições, prévias,
  preferências do Arquivos).
- `ui/` (glove-ui): tabela com divisórias arrastáveis; foto de uma área da janela e desenho
  com transparência, para as transições; prévia de texto no glove-paint; a opção nova no
  glove-config.
- `crates/compositor/src/pilha.rs` e `ui/crates/paint/src/chrome.rs` (leque e prévias na
  pilha); `crates/files/src/mesa.rs` (prévias na mesa); `crates/prefs` (a opção nova).
- Traduções novas em `locales/en.po` e `ui/locales/en.po`.

## Pronto quando

- Testes automáticos passam: nomes da Nova Pasta, larguras das colunas (mínimos, soma e
  gravação), ângulos do leque, a decisão de prévia de texto e a folha gerada (tem linhas
  escuras e a extensão), o andamento das transições e o desligamento pela opção.
- Na sessão oculta, capturas mostram: uma coluna da lista e a barra lateral mais largas depois
  do arraste e assim ao reabrir; a janela de Nova Pasta com o nome escolhido; um quadro no meio
  de cada transição (valores intermediários) e nenhum com a opção desligada; o leque com o item
  de baixo reto e o de cima inclinado entre 8° e 18°; a folha com ".TXT"/".RS" na visão de ícones.
- Cada transição dura no máximo 250 ms.

## Fora do escopo

- Prévias de imagens, vídeos e PDFs na visão de ícones (só texto nesta mudança).
- Animações em outros apps além do Arquivos (a opção já vale para eles quando vierem).
- Redimensionar colunas com Alt para todas de uma vez (como no Mac).
