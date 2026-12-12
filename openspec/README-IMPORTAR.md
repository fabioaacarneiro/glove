# Plano futuro do Glove OS — pacote OpenSpec

Este pacote foi preparado para ser mesclado à pasta `openspec/` já existente no repositório `fabioaacarneiro/glove`.

## Como instalar

1. Faça backup ou commit do estado atual do repositório.
2. Extraia o ZIP na raiz do repositório, permitindo mesclar a pasta `openspec/`.
3. Não substitua `openspec/config.yaml`, `openspec/specs/`, `openspec/changes/` ou qualquer configuração existente.
4. Revise o diff. O pacote adiciona `openspec/ROADMAP-GLOVE-OS.md` e novas pastas em `openspec/changes/`.
5. Execute `openspec validate` (ou o comando equivalente da versão instalada) para verificar a estrutura.

O ZIP contém somente documentos. Não altera código, dependências, workflows, submódulos ou configuração local do OpenSpec.

## Como usar com Claude Code

O plano é intencionalmente futuro e não autoriza implementação automática. Quando quiser iniciar uma etapa, peça ao Claude para:

- ler `openspec/ROADMAP-GLOVE-OS.md`;
- ler a change escolhida por completo;
- inspecionar o estado real do repositório e as specs existentes;
- atualizar a proposta/design/tasks se o código atual exigir ajustes;
- implementar somente a etapa explicitamente solicitada;
- preservar compatibilidade e validar com testes;
- não iniciar as etapas seguintes sem autorização.

Exemplo de solicitação:

> Leia `openspec/ROADMAP-GLOVE-OS.md` e a change `openspec/changes/01-define-glove-system-architecture/`. Compare a proposta com o código e as specs atuais. Implemente somente a etapa de definição da arquitetura, atualizando os documentos OpenSpec necessários. Não comece glove-init, boot, device, packages ou coreutils.

As changes estão separadas para que cada componente possa ser discutido, planejado, implementado e arquivado independentemente.

## Observação sobre OpenSpec

A estrutura segue o fluxo padrão `proposal.md` → `specs/` + `design.md` → `tasks.md`. Não foi incluído um schema customizado: o pacote deve funcionar com o schema padrão `spec-driven` do OpenSpec. Se o projeto usa um schema customizado, adapte os artefatos à configuração já existente em vez de substituí-la.
