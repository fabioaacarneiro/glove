## Why

O usuário pediu para que tudo rode com o máximo de fluidez e a menor latência. Pediu também que o splash de "Iniciando sessão" pré-carregue o que a mesa vai usar, para que nada pareça demorar no primeiro uso.

Uma bateria de primeiro e segundo uso, feita logo depois do login na sessão oculta, encontrou:

| Onde | Custo medido |
|---|---|
| Papel de parede | ~180 ms num quadro do splash, porque a imagem é aberta duas vezes (a mesa e cada monitor); o Launchpad abre uma terceira vez para o fundo desfocado |
| Painel do splash | redesenhado na CPU a cada 0,5% de progresso (~3 ms por quadro) |
| Dock | 35 ms no primeiro desenho |
| Dashboard | 15,7 ms na primeira abertura, contra 7,8 ms na segunda |
| Primeiro menu aberto | 4,5 ms, contra ~2 ms depois (as letras ainda não estavam prontas) |
| Primeira abertura do Launchpad | 7 ms |

Num boot a frio, o primeiro app aberto ainda lê do disco o programa, os ícones e as fontes.

## What Changes

- **Splash na GPU:** o painel é feito uma vez por passo, com a barra vazia; a barra cheia é uma textura à parte, recortada na largura do progresso a cada quadro.
- **Papel de parede aberto uma vez:** a imagem é decodificada numa linha de execução separada desde o início da sessão e guardada para a mesa, os monitores, o bloqueio e o Launchpad. O splash continua animado enquanto isso.
- **Pré-carregamento no splash:**
  - Dock, barra de menu e menus (a primeira passada de letras e ícones);
  - widgets do Dashboard;
  - ícones e fundo do Launchpad;
  - Busca Rápida.
  
  Cada quadro do splash gasta no máximo 6 ms nisso. O splash só some quando tudo está pronto, ou depois de 4 s, o que vier primeiro.
- **Disco aquecido:** uma linha de execução de baixa prioridade lê com antecedência o programa dos apps do Glove, o tema de ícones e as fontes. Assim, o primeiro app aberto não espera o disco.

## Capabilities

### New Capabilities
- `session-startup`: o splash de abertura na GPU, o que ele pré-carrega e quando some.

## Impact
- `crates/compositor/src/startup.rs` (passos, espera, pré-carregamento).
- `crates/compositor/src/render.rs` (splash em peças).
- `crates/compositor/src/papel.rs`, `shell.rs`, `grade.rs` (papel de parede).
- `crates/compositor/src/dashboard.rs`.
- `ui/crates/paint/src/wallpaper.rs` (imagem guardada e aberta em segundo plano).
- `ui/crates/paint/src/chrome.rs` e `screens.rs` (posição da barra do splash).

## Fora do escopo
- Destaques da barra de menu, do Dock e da Busca redesenhados na CPU a cada mudança (1,5–3 ms). Ficam para uma mudança própria.
