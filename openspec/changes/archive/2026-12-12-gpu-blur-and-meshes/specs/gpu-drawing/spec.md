## MODIFIED Requirements

### Requirement: O que fica na CPU
Tudo o que o Glove desenha SHALL ser gravado como lista de comandos e pintado pela GPU, inclusive os desfoques (bloqueio, tela de login, fundo do Launchpad), o tecido da pasta do Launchpad, as faixas curvas do protetor e do papel "ondas" e os papéis desenhados por código. SHALL ficar na CPU só o que a placa não faz ou que pesaria mais nela: abrir a imagem de um papel de parede e ajustá-la ao tamanho da tela, numa linha de execução própria, fora do quadro. Sem a GPU, as mesmas peças SHALL sair iguais pela CPU.

#### Scenario: Bloqueio
- **WHEN** a tela é bloqueada com as peças pela GPU
- **THEN** o fundo é o papel daquela tela desfocado pela GPU a partir da textura dele, sem pixels pintados nem lidos pela CPU

#### Scenario: Papel "ondas"
- **WHEN** o papel "ondas" é desenhado com as peças pela GPU
- **THEN** as faixas vão como malhas com a borda suavizada, e a diferença para a CPU fica abaixo de 24 em todo pixel

#### Scenario: Protetores
- **WHEN** qualquer protetor de tela desenha um quadro em modo GPU
- **THEN** a lista não tem imagem pintada pela CPU
