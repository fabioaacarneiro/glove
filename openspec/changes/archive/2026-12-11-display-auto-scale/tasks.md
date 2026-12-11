## 1. Medição
- [x] 1.1 Teste `escala_automatica` com a tabela inteira (1080p/2K/4K/8K × menor/maior que 16", sem tamanho, girada)

## 2. Implementação
- [x] 2.1 `auto_scale` e `screen_inches` pela tabela
- [x] 2.2 Conferência dos monitores 400 ms depois de ligar o DRM (`display_check`), com registro do antes e do depois
- [x] 2.3 O painel "Iniciando sessão" espera a conferência

## 3. Verificação e publicação
- [x] 3.1 Testes do glove-config e do compositor passando; sessão oculta sem regressão (winit não muda)
- [x] 3.2 Publicar e arquivar
