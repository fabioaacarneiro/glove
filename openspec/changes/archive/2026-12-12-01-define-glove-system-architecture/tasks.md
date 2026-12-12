# Tarefas

## 1. Inventário

- [x] 1.1 Estrutura real: workspace (47 crates), multi-call `glove-apps`, submódulo `ui/` (glove-ui 0.2.136, sem dependência do `glove`), dependências externas e bibliotecas C → `docs/ARCHITECTURE.md` §2
- [x] 1.2 Build, pacotes (`glove`, `glove-os`, `glove-mide-icons`, `jangada`), repositório APT assinado, ISO por live-build, instalador próprio, CI por tag → §3, §4, §10
- [x] 1.3 Integração em tempo de execução: logind/libseat, D-Bus consumido e exportado, PAM, polkit, energia, rede, áudio, impressão, discos, portais, XWayland, programas externos → §4, §5, §6
- [x] 1.4 Specs atuais comparadas: só cobrem o desktop; nenhuma muda

## 2. Documento de arquitetura

- [x] 2.1 Tabela de autoridade por função com evidência (cada caminho conferido no repositório) → §4
- [x] 2.2 Contratos e IPCs do Glove (externos e internos) → §5
- [x] 2.3 Decisões D1–D8 com motivo e alternativa descartada → §7
- [x] 2.4 Políticas de compatibilidade, segurança, versões, rollback, testes e logs → §8
- [x] 2.5 Critérios para criar repositório → §9
- [x] 2.6 Riscos R1–R12 com a change onde cabem → §10

## 3. Roteiro

- [x] 3.1 Ajustes propostos à ordem e ao conteúdo das changes 02–06 → §11 e `openspec/ROADMAP-GLOVE-OS.md`; changes 02–06 sem alteração
- [x] 3.2 `docs/PLANO.md`: Fase 30 apontando para o roteiro

## 4. Verificação

- [x] 4.1 `openspec validate 01-define-glove-system-architecture` sem avisos; `openspec validate --specs` passando
- [x] 4.2 `git diff --stat`: só `docs/` e `openspec/`
