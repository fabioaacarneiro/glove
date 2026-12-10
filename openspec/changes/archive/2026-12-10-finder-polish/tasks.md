# Tasks

## 1. Medição e base

- [x] 1.1 Testes das funções puras: `untitled_name`, frações das colunas (mínimos, soma), ângulo do leque e clique girado, `is_text`, folha de texto (linhas escuras e extensão), andamento da transição (1 com animações desligadas)
- [x] 1.2 `appearance.window_animations` no glove-config (padrão ligado), atômico gravado no `Config::load()` e `window_animations()` (falso com "Reduzir efeitos"); caixa "Animar transições nas janelas" nas Preferências → Aparência; tradução

## 2. Colunas e barra lateral

- [x] 2.1 Tabela do glove-ui: divisórias do cabeçalho arrastáveis (cursor, mínimos, sem ordenar ao arrastar) devolvendo as frações novas
- [x] 2.2 Arquivos: larguras da Lista guardadas nas preferências e usadas na tabela
- [x] 2.3 Visão em Colunas: borda de cada coluna arrastável (140–600), última largura vale para as novas, guardada
- [x] 2.4 Barra lateral arrastável (120–400), guardada
- [x] 2.5 Verificação na sessão oculta: arrastes, capturas e reabrir

## 3. Nova Pasta

- [x] 3.1 Janela "Nova Pasta" com o campo preenchido e escolhido, Enter/Criar e Esc/Cancelar, erros (vazio, "/", já existe), pasta criada escolhida; numeração a partir de 1; traduções
- [x] 3.2 Verificação na sessão oculta

## 4. Transições

- [x] 4.1 `Transition` no glove-ui (curva, andamento, acordar a cada 16 ms, respeita a opção)
- [x] 4.2 Troca de visão com esmaecimento; navegação com esmaecimento e deslize de 24 pontos (sentido pelo Voltar/Avançar)
- [x] 4.3 Triângulo da Lista em cascata (abrir e fechar)
- [x] 4.4 Visão em Colunas rolando suave até a coluna nova
- [x] 4.5 Verificação na sessão oculta: quadros intermediários com a opção ligada, nenhum com ela desligada; duração ≤ 250 ms

## 5. Leque

- [x] 5.1 Itens girados no `stack_fan` e clique girado no `fan_hit`; margem em cima
- [x] 5.2 Verificação na sessão oculta: item de baixo reto, topo entre 8° e 18°

## 6. Prévia de texto

- [x] 6.1 `textpage` no glove-paint: `is_text`, leitura de 8 KB, folha com linhas e extensão
- [x] 6.2 Arquivos: cache de prévias com thread; visão de Ícones e coluna de detalhes; refeita quando o arquivo muda
- [x] 6.3 Mesa e pilha do Dock com a prévia
- [x] 6.4 Verificação na sessão oculta: folhas com "TXT"/"RS" nos ícones, na mesa e na pilha

## 7. Publicação

- [ ] 7.1 Testes de todos os crates mexidos e do glove-i18n; publicar glove-ui e Glove OS; acompanhar a CI; arquivar a mudança
