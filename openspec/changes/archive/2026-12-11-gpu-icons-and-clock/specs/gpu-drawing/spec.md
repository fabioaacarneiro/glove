## ADDED Requirements

### Requirement: Ícones guardados pela GPU
Os ícones desenhados uma vez e guardados (do Glove e dos temas) SHALL entrar na lista de comandos como referência a uma imagem guardada pela GPU, sem cópia dos pixels a cada desenho, e SHALL dar os mesmos pixels quando tocados pela CPU.

#### Scenario: Ícone do Dock
- **WHEN** o Dock desenha o ícone do Arquivos em modo GPU
- **THEN** a lista tem um comando de imagem guardada com o id do ícone, e tocada pela CPU dá os mesmos pixels

### Requirement: Ponteiros do relógio girados pela GPU
Com o Painel de Widgets aberto, o relógio SHALL ter o mostrador desenhado só quando a cidade, o tema ou a escala mudam, e os ponteiros SHALL ser girados pela GPU a cada segundo. Sem o programa de girar, o relógio SHALL voltar a ser desenhado inteiro pela CPU.

#### Scenario: Um segundo com o Painel aberto
- **WHEN** o Painel está aberto e passa um segundo
- **THEN** nenhum pixel do relógio é pintado pela CPU, e o ponteiro dos segundos avança
