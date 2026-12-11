# Fontes
- **Pedido do usuário (11/12/2026):** desempenho, fluidez, baixa latência e pré-carregamento no splash de entrada.
- **Medição:** `first-use.sh` (sessão oculta), que usa cada recurso duas vezes logo depois do splash e registra o `profdump` de cada uso. Foi feita com cronômetros por seção em `prepare_chrome`.
- **Regras do projeto:** tudo que anima ou desenha vai na GPU; cada animação termina com uma bateria de desempenho.
