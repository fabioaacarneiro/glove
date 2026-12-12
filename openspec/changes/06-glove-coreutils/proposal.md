# Proposta: Evoluir as ferramentas de linha de comando do Glove

## Por quê

O Glove pode reduzir dependências e desenvolver ferramentas de sistema próprias em Rust, mas precisa manter compatibilidade com scripts, convenções Unix e ferramentas Linux existentes.

## O Que Muda

- Inventariar utilitários usados pelo Glove e pela geração da ISO.
- Avaliar uutils/coreutils e outras implementações Rust maduras.
- Substituir ferramentas seletivamente, com testes de compatibilidade e fallback.

## Capacidades

### Novas Capacidades

- `glove-coreutils`

### Capacidades Modificadas

- Nenhuma nesta proposta. A integração com capacidades existentes deverá ser identificada após inspeção das specs e do código.

## Fora de escopo

- Implementar automaticamente as demais fases do roadmap.
- Remover componentes Linux existentes sem plano de migração aprovado.
- Alterar a estrutura atual de `glove` e `glove-ui` sem necessidade comprovada.
