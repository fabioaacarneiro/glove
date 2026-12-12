# glove-system-architecture Specification

## Purpose

TBD - created by archiving change 01-define-glove-system-architecture. Update Purpose after archive.

## Requirements

### Requirement: Documento de arquitetura do sistema
O projeto MUST manter `docs/ARCHITECTURE.md` como referência do Glove System. Ele MUST separar três grupos:
- os componentes do Glove;
- os componentes Linux reutilizados;
- os componentes planejados.

Para cada função do sistema, o documento MUST dizer quem é o dono (a autoridade) e citar o arquivo do repositório que comprova isso. Toda mudança que troque o dono de uma função MUST atualizar o documento na mesma versão.

#### Scenario: Proposta de componente novo
- **WHEN** uma change propõe um componente de sistema (init, boot, dispositivos, pacotes, ferramentas)
- **THEN** a proposta cita a linha da tabela de autoridade que ela altera, diz quem é o dono antes e depois, e lista as dependências, as interfaces e o recurso de volta

#### Scenario: Evidência conferível
- **WHEN** alguém confere uma linha da tabela de autoridade ou de contratos
- **THEN** o arquivo citado existe no repositório e mostra o comportamento descrito

### Requirement: Fronteiras dos repositórios
`glove` MUST continuar sendo o produto integrado: compositor, aplicativos, integração da distro, pacotes e ISO. `glove-ui` MUST continuar sendo um repositório separado, e MUST NOT depender de nada do `glove`. Os aplicativos MUST permanecer no `glove`.

Um repositório novo MUST cumprir todos os critérios da seção 9 do documento:
- ter consumidor e API documentada;
- ter testes independentes;
- ter versão própria;
- ter a fronteira escrita;
- não mudar o comportamento do Glove OS para o usuário.

#### Scenario: Apps e kit preservados
- **WHEN** uma change do roteiro do Glove System é implementada
- **THEN** os apps continuam em `crates/` do `glove`, o kit continua no submódulo `ui/`, e nenhum `Cargo.toml` do kit passa a apontar para o `glove`

#### Scenario: Repositório sem consumidor
- **WHEN** alguém propõe criar um repositório para um componente que ainda não tem código usado por outro componente
- **THEN** a proposta é recusada até cumprir os critérios, e o conteúdo fica no documento de arquitetura

### Requirement: Integração por interfaces padrão
Componentes do Glove MUST se integrar ao Linux por interfaces padrão quando elas servirem: D-Bus, PAM, logind, udev, portais XDG e protocolos Wayland padrão.

Um protocolo ou IPC próprio MUST ser listado na seção de contratos do documento, com quem produz, quem consome e o formato. Uma mudança incompatível nele MUST ganhar número de versão no próprio protocolo.

#### Scenario: IPC novo
- **WHEN** uma mudança cria um socket, arquivo de estado ou barramento próprio do Glove
- **THEN** o documento passa a listá-lo na seção de contratos na mesma versão, ou a proposta explica por que nenhum padrão serve

### Requirement: Coexistência, migração e volta
Toda troca de dono de uma função crítica MUST passar por três fases, nesta ordem:
- o componente novo roda primeiro como convidado, ao lado do dono atual, que continua como recurso;
- a proposta MUST escrever quem decide, quem executa, como se migra e como se volta ao anterior em uma ação;
- o componente novo MUST NOT assumir o controle exclusivo antes de passar nos testes de aceitação e de recuperação, em VM ou QEMU.

#### Scenario: Componente novo de sistema
- **WHEN** um componente do Glove passa a fazer algo que hoje é do systemd, udev, GRUB, APT, PAM ou D-Bus
- **THEN** o componente anterior continua instalado e funcional, e um caminho documentado o devolve como dono

#### Scenario: Máquina de desenvolvimento protegida
- **WHEN** um componente de init, boot ou dispositivos está em teste
- **THEN** ele roda em QEMU ou VM, e o PID 1, o bootloader e as regras de dispositivos da máquina de desenvolvimento não mudam

### Requirement: Metas de pronto da arquitetura
A definição da arquitetura SHALL ser considerada pronta só quando as quatro condições valerem:
- toda evidência citada nas seções de autoridade e de contratos aponta para um arquivo existente;
- a validação do OpenSpec da change e das specs passa sem avisos;
- nenhum código, pacote, CI ou arquivo do submódulo foi alterado;
- as changes 02–06 continuam sem tarefas marcadas.

#### Scenario: Verificação da fase 0
- **WHEN** a change de arquitetura é verificada
- **THEN** os caminhos citados existem, `openspec validate` passa sem avisos, `git diff --stat` mostra só `docs/` e `openspec/`, e os `tasks.md` de 02–06 não têm `[x]`
