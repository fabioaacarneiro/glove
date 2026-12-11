# dock-stack-fan Specification

## Purpose

O aspecto de leque da pilha do Dock: os itens inclinam acompanhando a curva, como os Stacks do Mac.

## Requirements

### Requirement: Itens inclinados no leque
No leque da pilha do Dock, cada item (ícone e etiqueta com o nome) SHALL girar como uma peça só em torno do centro do ícone, como o raio de uma roleta.
- O item de baixo SHALL ficar quase deitado (perto de 0°), e cada item mais alto SHALL ficar mais em pé, até uns 69° no último, acelerando no fim.
- A etiqueta SHALL sair alinhada com o ícone.
- O círculo de "Abrir no Arquivos" SHALL manter a seta apontando para o canto.
- O clique e o destaque sob o mouse SHALL valer na forma girada.
- Ao rolar, cada item SHALL girar conforme a posição em que está.

#### Scenario: Leque cheio
- **WHEN** a pilha de Downloads abre em leque com 12 itens
- **THEN** o item de baixo está quase deitado, o do meio entre 15° e 24° e o de cima perto de 69°, cada ícone no mesmo ângulo do nome dele

#### Scenario: Clique na etiqueta girada
- **WHEN** o usuário clica na ponta esquerda da etiqueta de um item alto do leque
- **THEN** esse item é aberto

### Requirement: Dock à vista com o leque aberto
Enquanto a pilha de Downloads estiver aberta, o Dock SHALL ficar à vista, mesmo com a ocultação automática ligada. Depois que a pilha fecha, o Dock SHALL voltar a se esconder normalmente.

#### Scenario: Ocultação automática
- **WHEN** com a ocultação automática ligada o usuário abre o leque e leva o mouse até o item mais alto
- **THEN** o Dock continua na tela, e some só depois que o leque fecha e o mouse está longe dele
