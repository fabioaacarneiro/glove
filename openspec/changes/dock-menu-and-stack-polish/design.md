## Decisões
- **Bico:** em `menu_with_pointer`, no tema moderno, o bico usa a cor `theme.menu_bg_a` opaca (para não somar transparência com o corpo) e começa 1 pt acima do fim do menu, cobrindo a linha da borda debaixo dele. A borda do bico usa o tom da borda do menu moderno (branco 36 no escuro, preto 46 no claro).
- **Dock:** em `update_hover`, `pilha.is_some()` entra em `pointer_keep`. Ao fechar a pilha (`close_pilha`, `toggle_pilha`), `update_hover` roda de novo, para o Dock poder se esconder sem esperar o mouse mexer.

## Quem julga
- Captura do menu do Dock no Moderno e no Moderno Escuro (pixel do bico igual ao do menu, com tolerância de 6 por canal).
- Captura com a ocultação automática e o mouse no topo do leque: o Dock está na tela.
