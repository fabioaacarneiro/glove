# session-startup Specification

## Purpose

TBD - created by archiving change startup-preload. Update Purpose after archive.

## Requirements

### Requirement: Splash na GPU
O painel de "Iniciando sessão" SHALL ser desenhado na CPU no máximo uma vez por passo. A barra de progresso SHALL andar na GPU, como recorte de uma textura da barra cheia, sem redesenhar o painel a cada quadro. O visual SHALL ser o mesmo nos temas clássico, Moderno claro e Moderno escuro.

#### Scenario: Barra andando
- **WHEN** o splash está na tela e a barra avança
- **THEN** o preparo de cada quadro fica abaixo de 1 ms, fora a troca de passo

### Requirement: Papel de parede aberto uma vez, em segundo plano
A imagem do papel de parede SHALL ser decodificada uma única vez por arquivo, numa linha de execução separada iniciada com a sessão, e SHALL ser compartilhada pela mesa, pelos monitores, pelo bloqueio e pelo fundo do Launchpad. Enquanto a imagem não fica pronta, o splash SHALL continuar animado, sem quadro travado.

#### Scenario: Entrar na sessão com foto de papel de parede
- **WHEN** a sessão começa com uma foto como papel de parede
- **THEN** nenhum quadro do splash passa de 16,7 ms de preparo por causa do papel de parede

### Requirement: Pré-carregamento antes de mostrar a mesa
Enquanto o splash cobre a tela, o Glove SHALL preparar:
- o Dock e a barra de menu;
- as letras e os ícones dos menus;
- os widgets do Dashboard;
- os ícones e o fundo do Launchpad;
- a Busca Rápida.

Cada quadro SHALL gastar no máximo 6 ms nisso. O splash SHALL sumir só quando tudo estiver pronto, ou depois de 4 s do início, o que vier primeiro. Em paralelo, com baixa prioridade, o Glove SHALL ler do disco o programa dos apps, o tema de ícones e as fontes.

#### Scenario: Primeiro uso igual ao segundo
- **WHEN** logo depois do splash o usuário abre um menu, o Dashboard, o Launchpad, a Busca ou o leque de Downloads
- **THEN** o pior quadro do primeiro uso fica no máximo 2 ms acima do pior quadro do segundo uso
