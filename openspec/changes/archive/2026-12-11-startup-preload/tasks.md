## 1. Medição
- [x] 1.1 Bateria de primeiro e segundo uso (`first-use.sh`) e cronômetro dos quadros do splash, na versão atual (linha de base)

## 2. Splash e papel de parede
- [x] 2.1 glove-ui: `startup_bar`/`startup_modern_bar`; `wallpaper::decoded`, `prefetch` e `pending`; `render_part` usando o cache
- [x] 2.2 Compositor: splash em peças (`base`, `full`, corpo e ponta) com `mem_rect`
- [x] 2.3 Compositor: `prefetch` ao iniciar; a etapa do papel espera a imagem sem travar; o Launchpad usa o cache

## 3. Pré-carregamento
- [x] 3.1 Fila de etapas no splash (menus, Dashboard, Launchpad, Busca) com 6 ms por quadro; o splash espera a fila, até 4 s
- [x] 3.2 Leitura antecipada do disco (apps, ícones, fontes) em baixa prioridade

## 4. Verificação e publicação
- [x] 4.1 Bateria nova contra a linha de base; capturas do splash nos temas clássico, Moderno claro e Moderno escuro
- [x] 4.2 Publicar glove-ui e Glove, e arquivar
