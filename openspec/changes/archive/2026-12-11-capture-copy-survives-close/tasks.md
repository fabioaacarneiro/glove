# Tasks

## 1. Medição

- [x] 1.1 Roteiro de teste para a sessão oculta: abre uma captura no editor, desenha um traço vermelho num ponto conhecido, Ctrl+C, fecha (três variantes: sem salvar, salvando, saindo do app) e lê `wl-paste --type image/png`; confere o tamanho e a cor do ponto
- [x] 1.2 Rodar o roteiro na versão atual e registrar qual variante falha e por quê (fonte destruída, PNG temporário apagado ou leitura incompleta)

## 2. Compositor

- [x] 2.1 `clipboard.rs`: quando a seleção do cliente dono é retirada sem nova seleção, assumir com o que foi guardado (o mesmo caminho de `clip_owner_gone`)
- [x] 2.2 Esperar a leitura pendente terminar antes de assumir, se a fonte sumir no meio
- [x] 2.3 Teste de unidade para a troca de dono com a fonte destruída

## 3. Editor de captura

- [x] 3.1 PNG temporário da cópia em `~/.cache/glove/viewer-copies/`, mantendo só a última, sem apagar ao fechar
- [x] 3.2 Conferir que Ctrl+C e Editar ▸ Copiar Imagem copiam a imagem do momento, com e sem desenhos

## 4. Verificação e publicação

- [x] 4.1 Roteiro da seção 1 passa nas três variantes
- [x] 4.2 Teste do glove-i18n (se houver texto novo) e publicação de uma versão do Glove
