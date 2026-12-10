# dock-stack-fan Specification

## Purpose

O aspecto de leque da pilha do Dock: os itens inclinam acompanhando a curva, como os Stacks do Mac.

## Requirements

### Requirement: Itens inclinados no leque
No leque da pilha do Dock, cada item (ícone e etiqueta com o nome) SHALL girar em torno do
centro do ícone, acompanhando a direção da curva naquele ponto: o item de baixo reto (0°) e os
de cima cada vez mais inclinados, com a ponta esquerda da etiqueta mais alta. Com a curva
cheia, o item do topo SHALL inclinar entre 8° e 18°. O clique e o destaque sob o mouse SHALL
valer na forma inclinada (um ponto sobre a etiqueta girada acerta aquele item). Ao rolar, cada
item SHALL inclinar conforme a posição em que está.

#### Scenario: Leque cheio
- **WHEN** a pilha de Downloads abre em leque com 12 itens
- **THEN** o item de baixo está reto e o de cima inclinado entre 8° e 18°, com os do meio em ângulos intermediários

#### Scenario: Clique na etiqueta girada
- **WHEN** o usuário clica na ponta esquerda da etiqueta de um item alto do leque
- **THEN** esse item é aberto
