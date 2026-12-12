# Design: Definir a arquitetura do Glove System

## Context

O desktop (compositor Smithay, 41 apps no multi-call `glove-apps`) e a distro (pacotes `glove` e `glove-os`, ISO por live-build, instalador próprio, repositório APT no GitHub Pages) ficam no repo `glove`. O kit gráfico fica no `glove-ui` (submódulo `ui/`). O sistema por baixo é o Debian 13, inteiro:
- systemd como PID 1, com logind;
- udev, D-Bus, PAM e greetd;
- polkit, UDisks2, NetworkManager, PipeWire, BlueZ e CUPS;
- APT e Flatpak;
- GRUB, initramfs-tools e Plymouth.

O inventário completo, com evidências, está em `docs/ARCHITECTURE.md`. As fontes estão em `resources.md`.

## Goals / Non-Goals

**Goals**
- Um documento de referência único (`docs/ARCHITECTURE.md`) que separe:
  - componentes Glove;
  - componentes Linux reutilizados;
  - componentes planejados.
- Para cada função do sistema, dizer quem é o dono.
- Contratos internos listados, regras para trocar um dono, critérios para criar um repositório.
- O roteiro revisto a partir do que o código mostrou.

**Non-Goals**
- Implementar qualquer componente de sistema ou criar repositórios.
- Mudar código, pacotes, CI ou o submódulo.
- Resolver os riscos encontrados.

## Decisions

As decisões ficam no documento, seção 7 (D1–D8). As principais:
- Debian e Linux continuam a fundação.
- Os apps ficam no `glove`, e o kit no `glove-ui`.
- `glove-system` é um documento antes de ser repositório.
- Componente novo entra como convidado, com o anterior como recurso.
- A integração é feita por interfaces padrão.
- Cada função tem um único dono.

Por que um documento em `docs/`, e não só a spec:
- A spec diz o que tem que valer; ela não comporta tabelas de inventário que mudam a cada versão.
- O documento é o inventário e muda junto com o código.
- A spec obriga a mantê-lo e a seguir as regras dele.

Alternativa descartada: um repositório `glove-system` agora. Ele não teria código nem consumidor, e falharia nos critérios da seção 9 do próprio documento.

## Risks / Trade-offs

- **O documento pode envelhecer.**
  - Mitigação: a spec exige atualizar a seção 4 em toda mudança que troque o dono de uma função.
  - Cada linha cita o arquivo de evidência, então dá para conferir.
- **Ajustes de ordem no roteiro.** São propostas. O mantenedor decide antes de iniciar a próxima change.

## Quem julga e como se mede

- **Verificação independente do texto.** Cada evidência citada é um caminho que existe no repositório, conferido por `grep`/`ls` (tarefa 2.1).
- **Formato.** `openspec validate` da change sem avisos, e `openspec validate --specs` passando.
- **Escopo.** `git diff --stat` mostra só `docs/` e `openspec/` (nenhum código, nenhum `data/`, `ci/` ou `ui/`).
