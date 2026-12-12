# Proposta: Definir a arquitetura do Glove System

## Why

O roteiro (`openspec/ROADMAP-GLOVE-OS.md`) quer que o Glove assuma, aos poucos, partes do sistema (init, boot, dispositivos, pacotes, ferramentas). Antes disso, é preciso saber com exatidão o que o Glove já faz e o que delega ao Debian, para que nenhuma etapa crie um segundo dono de uma função sem querer.

O inventário do código do Glove OS 0.15.103 mostrou que:
- o Glove não substitui hoje nenhum serviço de sistema;
- ele já é o dono de várias funções de sessão (notificações, bandeja, portal, autostart, tampa, bateria, logs) e da instalação;
- sobram duplicações e pontos frágeis (privilégio por `sudo -S`, GRUB configurado em três lugares, nenhum rollback nem Secure Boot, repositório sem histórico).

## What Changes

- **`docs/ARCHITECTURE.md`** (novo) é o documento de referência do Glove System. Ele traz:
  - as camadas e os repositórios, com a direção das dependências;
  - a cadeia boot → login → sessão como é hoje;
  - quem é a autoridade de cada função, com evidência no código;
  - os contratos e IPCs do Glove e os programas externos usados;
  - as decisões (ADR D1–D8), as políticas (compatibilidade, segurança, versões, rollback, testes, logs);
  - os critérios para criar um repositório novo;
  - os riscos encontrados (R1–R12) e os ajustes propostos ao roteiro.
- **Spec nova `glove-system-architecture`.** Torna obrigatório manter esse documento e fixa as fronteiras (`glove` × `glove-ui`, apps no `glove`). Exige também coexistência e rollback antes de qualquer troca de dono.
- **Roteiro atualizado** com o estado real e os ajustes de ordem propostos (seção 11 do documento). As changes 02–06 não são alteradas nem iniciadas.
- **`docs/PLANO.md`** ganha a Fase 30 apontando para o roteiro.

Fontes consultadas: `resources.md`.

## Capabilities

### New Capabilities

- `glove-system-architecture`

### Modified Capabilities

- Nenhuma. O inventário confirmou que as specs atuais tratam só do desktop: Launchpad, Dock, desenho pela GPU, sessão, escala das telas, Arquivos e animações. Nenhuma delas muda.

## Pronto quando

- Cada linha da tabela de autoridade (seção 4 do documento) e cada contrato (seção 5) aponta para um arquivo real do repositório, conferido.
- `openspec validate 01-define-glove-system-architecture` passa sem avisos.
- `openspec validate --specs` continua passando.
- Nenhum arquivo de código, `Cargo.toml`, `data/`, `ci/` ou do submódulo `ui/` é alterado (`git diff --stat` só em `docs/` e `openspec/`).
- As changes 02–06 continuam sem tarefas marcadas.

## Fora do escopo

- Implementar `glove-init`, `glove-boot`, `glove-device`, `glove-packages` ou `glove-coreutils`.
- Criar repositórios, inclusive `glove-system`.
- Tratar os riscos R1–R12; eles só ficam registrados, com a change onde cabem.
- Mover os apps ou fundir `glove` e `glove-ui`.
- Publicar uma versão do Glove OS: a mudança só mexe em documentação.
