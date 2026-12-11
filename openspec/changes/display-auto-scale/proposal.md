## Why

Ao ligar o computador, a tela de entrada aparece com a escala errada. A regra atual escolhe a escala pela densidade de pontos e deixa uma tela Full HD de 15,6" em 1×, com tudo miúdo.

O usuário definiu uma regra por resolução nativa e tamanho da tela. Pediu também que o Glove confira e ajuste a tela sozinho assim que a GPU começa a desenhar, mantendo a tela de "Iniciando sessão" até tudo estar certo.

## What Changes

- **Resolução nativa:** cada monitor liga na sua resolução nativa (a preferida do EDID), salvo escolha do usuário nas Preferências.
- **Nova escala automática.** Telas abaixo de 1080p ficam em 1×. Sem tamanho confiável no EDID, a tela conta como grande.

  | Resolução nativa | Tela < 16" | Tela ≥ 16" |
  |---|---|---|
  | 1080p | 1,25× | 1× |
  | 2K | 1,5× | 1,25× |
  | 4K | 1,75× | 1,5× |
  | 8K | 2× | 1,75× |

- **Conferência quando a GPU começa a desenhar.** 400 ms depois de ligar, o compositor relê os monitores (o EDID pode chegar tarde no boot) e reaplica resolução e escala. Vale na tela de entrada e na sessão. Na sessão, o painel "Iniciando sessão" espera essa conferência antes de sumir.

## Capabilities

### New Capabilities
- `display-scale`: resolução nativa, escala automática pela tabela e conferência ao começar a desenhar.

## Impact
- `ui/crates/config/src/lib.rs` (`auto_scale`, `screen_inches`).
- `crates/compositor/src/udev.rs` (conferência).
- `crates/compositor/src/startup.rs` (o painel espera).
- As Preferências mostram a escala "automática" nova (o mesmo `auto_scale`).

## Fora do escopo
- Escala diferente por app.
- Mudar a resolução que o usuário escolheu à mão.
