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
Os cursores e as peças cujos pixels são lidos depois de pintados SHALL continuar pintados pela CPU. São elas: os recortes do painel de início, as miniaturas, o papel de parede e o protetor de tela.

#### Scenario: Cursor
- **WHEN** o cursor muda de forma
- **THEN** ele é pintado em pixels e vai ao plano de cursor da placa
