## Why

O usuário apontou dois problemas.

- **Bico do menu do Dock no tema Moderno Escuro:** o menu é escuro, mas o bico que aponta para o ícone sai branco.
- **Leque de Downloads com o Dock oculto:** com a ocultação automática, abrir o leque fazia o Dock sumir assim que o mouse subia, e o leque ficava sozinho na tela. Além disso, o nome de cada item girava como raio de roleta, mas o ícone girava pouco, e os dois não ficavam alinhados.

## What Changes

- **Menu do Dock:** o bico usa a cor do menu em todos os temas (escuro nos temas escuros), com a borda do mesmo tom da borda do menu.
- **Dock com o leque:** o Dock fica à vista enquanto a pilha de Downloads está aberta e só pode se esconder depois que ela fecha.
- **Leque:** ícone e nome giram juntos, como uma peça só, no ângulo do raio. A seta de "Abrir no Arquivos" continua apontando para o canto.
  - Já publicado na 0.15.90; aqui só fica escrito na spec.

## Capabilities

### New Capabilities
- `dock-menu`: aparência do menu dos ícones do Dock.

### Modified Capabilities
- `dock-stack-fan`: inclinação dos itens do leque (roleta, ícone e nome juntos) e o Dock à vista com o leque aberto.

## Impact
- `ui/crates/paint/src/chrome.rs` (`menu_with_pointer`).
- `crates/compositor/src/input.rs` (o Dock fica com a pilha aberta).
- `crates/compositor/src/pilha.rs` (ao fechar, o Dock reavalia).

## Fora do escopo
- Mudar o menu fora do Dock (os menus de contexto dos apps não têm bico).
