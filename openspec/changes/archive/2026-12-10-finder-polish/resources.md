# Recursos

## Código de referência

- `../mide-ui/src/storage/thumbnails.rs`, função `text_page`: a folha com as primeiras linhas
  e a extensão em letras grandes (projeto do usuário; é a referência visual da prévia de texto).
- `crates/mail/src/main.rs`, a divisória entre a lista e a mensagem: o arraste com `ui.hit` e o
  cursor de redimensionar, reaproveitado para a barra lateral e as colunas.
- `ui/crates/paint/src/chrome.rs`, seção "O leque": a curva atual da pilha (`fan_dx`,
  `fan_pos`, `stack_fan`, `fan_hit`).
- `crates/compositor/src/render.rs`, `ThemeFade` (0.15.76): o esmaecimento por foto da tela,
  mesma ideia das transições do Arquivos, agora dentro da janela.

## Referência de comportamento

- Finder do Mac OS X (10.4 a 10.6) e macOS atual: arraste das divisórias de coluna, largura da
  barra lateral, "Nova Pasta" ("untitled folder", "untitled folder 2"...; aqui o usuário pediu a
  numeração a partir de 1), Stacks em leque com os itens inclinados acompanhando a curva.

## Ferramentas de verificação

- `cargo test -p glove-files`, `-p glove-ui`, `-p glove-paint`, `-p glove-config`,
  `-p glove-i18n`.
- Sessão oculta (Xvfb + backend winit + `GLOVE_DEBUG_CTL`): comandos `move`, `down`, `up`,
  `click`, `type`, `key`, `shot`; leitura de pixels das capturas com Python (PIL) para medir
  valores intermediários das transições e o ângulo do leque.
