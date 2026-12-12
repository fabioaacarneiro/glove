# Delta for glove-init

## ADDED Requirements

### Requirement: PID 1 lifecycle

O Glove Init MUST oferecer um ciclo de vida de PID 1 robusto, incluindo inicialização, reaping de processos órfãos, tratamento de sinais e desligamento ordenado.

#### Scenario: Expected behavior

Quando um processo filho terminar, o init MUST coletar seu estado e evitar zumbis.

### Requirement: Service supervision

O Glove Init MUST supervisionar serviços com estados explícitos, política de reinício, timeouts e dependências declaradas.

#### Scenario: Expected behavior

Quando um serviço essencial falhar, o init MUST aplicar a política configurada e registrar a causa.

### Requirement: Safe adoption

O Glove Init MUST ser testável sem substituir o init padrão da máquina de desenvolvimento.

#### Scenario: Expected behavior

A adoção como PID 1 padrão MUST permanecer bloqueada até que testes de boot, falha, recuperação e compatibilidade sejam aprovados.

