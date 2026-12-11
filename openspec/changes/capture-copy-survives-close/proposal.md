# Proposal

## Why

O usuário marca uma captura de tela no editor de captura (o Visualizador aberto pela
miniatura da captura), aperta Ctrl+C, fecha o editor e tenta colar em outro app. Nada é
colado. A imagem copiada some quando a janela do editor fecha, mesmo que o app dele continue
aberto. O usuário já tinha pedido isto antes, e o pedido foi repetido em 11/12/2026: o que
estava na tela no momento do Ctrl+C precisa continuar na área de transferência. Isso vale
com ou sem salvar, e com ou sem fechar a janela de edição.

## What Changes

- **Ctrl+C copia a imagem como está:** no editor de captura, Ctrl+C (e Editar ▸ Copiar
  Imagem) põe na área de transferência a imagem com os desenhos daquele momento. Ela vai em
  `image/png` e também como arquivo (`text/uri-list`), salva ou não.
- **A cópia sobrevive ao fechar:** fechar a janela do editor, ou o app inteiro, não apaga o
  que foi copiado. O Glove (o compositor) já guarda o PNG no histórico da área de
  transferência e assume a cópia quando o dono vai embora. Essa troca de dono passa a
  acontecer também quando o dono só fecha a janela ou retira a oferta.
- **O arquivo da cópia não some:** a figura temporária de uma cópia não salva fica numa pasta
  que não é limpa ao fechar o editor. Ela só sai quando outra cópia a substitui ou quando a
  sessão termina.
- **Desenhar de novo depois do Ctrl+C** não muda o que já foi copiado. Só um novo Ctrl+C
  muda.

## Capabilities

### New Capabilities
- `capture-clipboard`: copiar uma captura marcada para a área de transferência, e a cópia
  continuar válida depois de fechar o editor ou o app.

### Modified Capabilities

## Impact

- `crates/viewer/src/main.rs`: as ações "copy" e "save", e o arquivo temporário das cópias
  (`cache_dir()`).
- `ui/crates/ui/src/platform.rs` e `ui/crates/ui/src/clipfiles.rs`: a fonte de dados da área
  de transferência quando a janela que copiou fecha.
- `crates/compositor/src/clipboard.rs`: assumir a cópia quando a oferta é retirada sem nova
  seleção (hoje só quando o app sai: `clip_client_gone`).
- Referências: ver `resources.md`.

### Fora do escopo

- Copiar só um pedaço da captura (seleção retangular no editor).
- Guardar o histórico da área de transferência em disco. Continua só na memória, como hoje.
- Colar em apps X11 que não leem `image/png`.

### Pronto quando

- Os testes automáticos da seção 1 de `tasks.md` passam.
- Na sessão oculta, nos três casos (salva e fecha, não salva e fecha, não salva e fecha o app
  inteiro), o `wl-paste --type image/png` devolve um PNG com o tamanho da captura, e os pixels
  do traço desenhado estão presentes.
