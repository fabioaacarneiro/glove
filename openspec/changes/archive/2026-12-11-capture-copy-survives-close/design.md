# Design

## Context

O Visualizador copia de dois jeitos (`crates/viewer/src/main.rs`, ação "copy"). Com desenhos
não salvos, grava a imagem desenhada num PNG temporário em `cache_dir()` e chama
`ui.copy_files`. Sem desenhos, copia o próprio arquivo. A glove-ui oferece a lista de
arquivos e, para uma imagem só, `image/png` (`clipfiles.rs`). O compositor lê os tipos leves
(`image/png` incluído) para o histórico. Ele assume a cópia só quando o cliente dono sai
(`clip_client_gone`).

A causa provável: o Visualizador roda dentro do `glove-apps`, que continua aberto depois que a
janela fecha. A fonte de dados da janela é destruída junto com ela, a seleção fica vazia, e o
compositor não assume porque o cliente não saiu. Um segundo ponto possível: o PNG temporário
apagado, ou a leitura do histórico ainda não terminada quando a fonte some. A primeira tarefa
confirma a causa antes de mudar o código.

## Goals / Non-Goals

**Goals:**
- A cópia continua válida depois de fechar a janela, fechar o app, salvar ou descartar.
- Vale para qualquer app Glove que copie e feche a janela, não só para o editor de captura.

**Non-Goals:**
- Os itens de "Fora do escopo" da proposta.

## Decisions

- **O compositor assume quando a fonte some:** quando a seleção de um cliente é retirada sem
  uma nova seleção (fonte destruída), o compositor oferece o que guardou no histórico,
  como já faz quando o app sai. A alternativa, manter a fonte viva na glove-ui depois de
  fechar a janela, resolveria só os apps Glove. A decisão no compositor vale para todos.
- **Leitura completa antes de assumir:** se a fonte some antes da leitura do PNG terminar, o
  compositor espera a leitura (`clip.pending`) e assume em seguida. Esse caminho já existe para
  a saída do app.
- **PNG temporário em pasta fixa:** `~/.cache/glove/viewer-copies/`, com só a última cópia
  guardada. Quem cola um `text/uri-list` depois de fechar o editor encontra o arquivo.
- **Cópia congelada:** o PNG é gerado no Ctrl+C. Traços depois disso não mudam a cópia.

## Risks / Trade-offs

- Um app que retira a seleção de propósito (limpar a área de transferência) teria a cópia
  restaurada pelo compositor. Isso é aceitável porque o Glove já mantém o histórico. Uma cópia
  marcada como secreta segue a regra atual (só a atual, fora do histórico).
- Quem julga o resultado: `wl-paste` na sessão oculta, independente do código do Glove (ver
  `resources.md`).
