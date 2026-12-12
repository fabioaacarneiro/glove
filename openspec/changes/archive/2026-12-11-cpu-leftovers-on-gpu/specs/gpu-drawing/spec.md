## MODIFIED Requirements

### Requirement: O que fica na CPU
Os cursores, os blocos do Launchpad, a miniatura da captura, os painéis do bloqueio e da abertura do visual Moderno e o protetor de tela SHALL ser gravados como lista de comandos e pintados pela GPU. SHALL ficar na CPU, fora do quadro, só o que lê os próprios pixels: o ajuste do papel de parede (numa linha de execução separada), os desfoques do bloqueio, da tela de login e da pasta do Launchpad, e as curvas livres do protetor "ondas".

#### Scenario: Cursor
- **WHEN** o cursor muda de forma
- **THEN** ele é gravado pela GPU e achatado em pixels só para o plano de cursor e o tema X

#### Scenario: Protetor aurora
- **WHEN** o protetor aurora desenha um quadro em modo GPU
- **THEN** a lista não tem imagem pintada pela CPU, e o preparo do quadro fica abaixo de 1 ms em média
