## Decisões
- **`auto_scale(px, mm)`:** a classe de resolução vem do lado menor, que vale também para a tela girada. A diagonal vem de `screen_inches(mm)`, que devolve `None` quando o tamanho não é confiável; nesse caso a tela conta como grande.
- **Conferência:** um timer de 400 ms (`DISPLAY_CHECK`), armado ao criar o backend DRM, chama `Drm::configure` de novo. Essa função já relê os conectores e só muda o que mudou: resolução, escala e posição. O registro mostra o antes e o depois.
- **Painel de início:** `Glove::display_checked` começa `false` no DRM (`true` no winit e no aninhado). `startup_tick` segura a barra 50 ms antes do fim enquanto a conferência não acaba, e o painel só some depois dela.

## Quem julga
- O teste `escala_automatica` cobre todas as linhas da tabela, as telas sem tamanho e a tela girada.
- O registro "monitores conferidos" mostra o resultado na máquina do usuário.
