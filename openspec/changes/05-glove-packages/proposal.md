# Proposta: Criar o Glove Packages

## Por quê

Uma plataforma Glove com mais componentes próprios pode futuramente precisar de uma camada própria de gerenciamento e integração de pacotes, mas deve preservar o ecossistema e os formatos de distribuição existentes durante a transição.

## O Que Muda

- Especificar metadados, repositórios, assinaturas, dependências e transações.
- Avaliar um frontend/serviço próprio sobre APT/dpkg antes de propor um formato novo.
- Definir rollback, atualização segura e integração com ISO.

## Capacidades

### Novas Capacidades

- `glove-packages`

### Capacidades Modificadas

- Nenhuma nesta proposta. A integração com capacidades existentes deverá ser identificada após inspeção das specs e do código.

## Fora de escopo

- Implementar automaticamente as demais fases do roadmap.
- Remover componentes Linux existentes sem plano de migração aprovado.
- Alterar a estrutura atual de `glove` e `glove-ui` sem necessidade comprovada.
