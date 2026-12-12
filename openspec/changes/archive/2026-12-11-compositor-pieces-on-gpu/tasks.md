## 1. Kit
- [x] 1.1 `chrome::gpu_canvas` público; as peças de `chrome.rs` e `widgets.rs` que viram textura passam a usá-lo (não os cursores)

## 2. Compositor
- [x] 2.1 Launchpad, mesas, avisos e minimizar com `gpu_canvas` onde o resultado vai a `to_tex`
- [x] 2.2 Conferir que nenhuma peça convertida lê os próprios pixels

## 3. Conferência
- [x] 3.1 Testes (glove, glove-paint) e capturas na sessão oculta com a GPU emulada forçada, em tema claro e escuro
- [x] 3.2 Auditoria antes/depois (`tools/gpu-audit`) e resultados em results.md
