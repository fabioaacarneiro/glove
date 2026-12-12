# Proposta: Criar o Glove Init

## Por quê

O Glove precisa avaliar um init system próprio para controlar o ciclo de vida dos serviços essenciais, mantendo integração com o userspace Linux e evitando uma substituição abrupta do init atual.

## O Que Muda

- Especificar um PID 1 em Rust e seu modelo de supervisão de serviços.
- Definir estados, dependências, sinais, timeouts, logs, falhas e desligamento.
- Desenvolver primeiro em VM/laboratório e manter o init atual como fallback durante a transição.

## Capacidades

### Novas Capacidades

- `glove-init`

### Capacidades Modificadas

- Nenhuma nesta proposta. A integração com capacidades existentes deverá ser identificada após inspeção das specs e do código.

## Fora de escopo

- Implementar automaticamente as demais fases do roadmap.
- Remover componentes Linux existentes sem plano de migração aprovado.
- Alterar a estrutura atual de `glove` e `glove-ui` sem necessidade comprovada.
