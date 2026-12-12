# gpu-drawing Specification

## Purpose

TBD - created by archiving change compositor-pieces-on-gpu. Update Purpose after archive.

## Requirements

### Requirement: Peças do compositor pela GPU
Toda peça do compositor que vira textura SHALL ser gravada como lista de comandos e desenhada pelo GLES do compositor quando a GPU está disponível. As peças cobertas são estas: Dock, ícones da mesa, seleção, Exposé, alternadores, Forçar Encerrar, Central de Controle, avisos de volume e brilho, bloqueio, telas de saída, avisos, mesas e Launchpad. Sem GPU, com placa emulada ou com "Desenhar sem a placa de vídeo", elas SHALL voltar sozinhas à CPU com os mesmos pixels.

#### Scenario: Rótulo do Dock
- **WHEN** o mouse passa sobre um ícone do Dock numa máquina com GLES
- **THEN** o rótulo é gravado como lista de comandos e a CPU não pinta os pixels dele

#### Scenario: Reserva pela CPU
- **WHEN** `GLOVE_NO_GPU_CHROME=1` está definido
- **THEN** as mesmas peças são pintadas pela CPU e aparecem iguais

### Requirement: O que fica na CPU
Os cursores, os blocos do Launchpad, a miniatura da captura, os painéis do bloqueio e da abertura do visual Moderno e o protetor de tela SHALL ser gravados como lista de comandos e pintados pela GPU. SHALL ficar na CPU, fora do quadro, só o que lê os próprios pixels: o ajuste do papel de parede (numa linha de execução separada), os desfoques do bloqueio, da tela de login e da pasta do Launchpad, e as curvas livres do protetor "ondas".

#### Scenario: Cursor
- **WHEN** o cursor muda de forma
- **THEN** ele é gravado pela GPU e achatado em pixels só para o plano de cursor e o tema X

#### Scenario: Protetor aurora
- **WHEN** o protetor aurora desenha um quadro em modo GPU
- **THEN** a lista não tem imagem pintada pela CPU, e o preparo do quadro fica abaixo de 1 ms em média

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

### Requirement: Formas pela GPU
No modo GPU, o preenchimento e o contorno de retângulos arredondados, círculos e elipses com cor lisa ou degradê (linear ou radial, até 8 paradas) SHALL ser desenhados pela GPU, sem pintura pela CPU. A diferença para a CPU SHALL ficar na borda suavizada.

#### Scenario: Calculadora do Painel
- **WHEN** o widget da calculadora é desenhado em modo GPU
- **THEN** os 74 botões e fundos arredondados entram na lista como formas, e a diferença para a CPU fica só nos pixels da borda
