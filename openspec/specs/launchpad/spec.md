# launchpad Specification

## Purpose

TBD - created by archiving change launchpad-gpu-pages. Update Purpose after archive.

## Requirements

### Requirement: Grade de 7 colunas por 5 linhas
A grade de apps SHALL mostrar no máximo 7 colunas e 5 linhas de itens por página (35 itens) em qualquer tamanho de tela. Com mais itens, os seguintes SHALL ir para páginas novas. Os ícones SHALL crescer para ocupar o espaço livre, entre 48 e 128 pontos.

#### Scenario: Muitos apps
- **WHEN** há 80 itens na grade
- **THEN** há 3 páginas (35, 35 e 10 itens), nenhuma com mais de 7 colunas ou 5 linhas

#### Scenario: Tela grande
- **WHEN** a grade abre numa tela de 1536 × 864 pontos
- **THEN** os ícones têm mais de 72 pontos e a grade continua 7 × 5

### Requirement: Pasta aberta em 7 por 3
A faixa de uma pasta aberta SHALL mostrar no máximo 7 colunas e 3 linhas de apps (21 por página). Uma pasta com mais apps SHALL ter páginas próprias, com bolinhas na faixa, e a rodinha e o arrasto sobre a faixa SHALL trocar as páginas da pasta.

#### Scenario: Pasta com 30 apps
- **WHEN** o usuário abre uma pasta com 30 apps
- **THEN** a faixa mostra 21 apps em 3 linhas e duas bolinhas, e rolar sobre ela mostra os outros 9

### Requirement: Páginas que seguem a mão
Fora do modo de edição, apertar o botão (no fundo ou sobre um item) e arrastar para o lado SHALL levar a página junto com o mouse, com a vizinha aparecendo do outro lado. Ao soltar, a grade SHALL ir para a vizinha quando o arrasto passou de 15% da largura ou foi rápido, e SHALL voltar quando não passou. Na primeira e na última página, o arrasto para fora SHALL ceder pouco e voltar. Soltar sem arrastar SHALL fazer o mesmo que o clique de antes: abre o item, ou fecha a grade no fundo.

#### Scenario: Arrastar para a próxima página
- **WHEN** o usuário aperta no fundo da página 1 e arrasta 300 pontos para a esquerda numa tela de 1280 de largura
- **THEN** os ícones da página 1 andam para a esquerda junto com o mouse, os da página 2 entram pela direita e, ao soltar, a página 2 assenta no lugar

#### Scenario: Arrasto curto
- **WHEN** o usuário arrasta 60 pontos e solta devagar
- **THEN** a página volta ao lugar e nada abre

### Requirement: Troca de página animada
Toda troca de página (rodinha, setas, PageUp/PageDown, bolinhas, arrasto) SHALL animar os ícones das duas páginas de lado juntos: os da página atual saem por um lado e os da nova entram pelo outro, rápido no começo e freando no fim, em cerca de 0,3 s ("Reduzir efeitos": quase instantâneo).

#### Scenario: Rodinha
- **WHEN** o usuário gira a rodinha uma vez para baixo na página 1 de 3
- **THEN** os ícones da página 1 saem pela esquerda e os da página 2 entram pela direita

### Requirement: Desenho na GPU e metas de fluidez
Abrir, fechar, trocar de página, arrastar a página, passar o mouse sobre os itens, abrir pasta e paginar a pasta SHALL ser feitos movendo, esmaecendo e girando peças já prontas na GPU, sem redesenhar a grade na CPU a cada quadro. Passar o mouse de um item para outro SHALL não mandar para a GPU nada além do destaque. Na sessão de teste (GPU emulada), com 120 apps, o preparo do quadro (CPU do compositor) SHALL ficar com média abaixo de 2 ms e p95 abaixo de 4 ms em cada cenário, e nenhum quadro da abertura SHALL passar de 16,7 ms de preparo depois que os ícones estão prontos.

#### Scenario: Passar o mouse
- **WHEN** o mouse passa por 20 ícones seguidos
- **THEN** cada quadro só troca a posição do destaque, e o preparo fica abaixo de 2 ms em média

### Requirement: Ícones prontos antes de abrir
Depois do login, os ícones da grade SHALL ser preparados em segundo plano, sem passar de 4 ms por quadro do compositor, e SHALL ser guardados enquanto a lista de apps, o tema, a escala e o tamanho dos ícones não mudarem. Ao abrir com ícones ainda por fazer, cada quadro SHALL fazer só os que couberem em 6 ms, e os outros SHALL aparecer nos quadros seguintes.

#### Scenario: Abrir depois de horas
- **WHEN** a grade abre pela primeira vez muito tempo depois do login
- **THEN** todos os ícones da primeira página já estão prontos e nenhum quadro da abertura passa de 16,7 ms de preparo

### Requirement: Pasta aberta no modo de edição
No modo de edição, clicar numa pasta SHALL abri-la sem sair do modo de edição: os apps dela SHALL balançar e poder ser arrastados, para dentro da pasta ou para fora (soltos na grade). A pasta aberta nesse modo SHALL ser desenhada pela GPU (as camadas prontas da faixa e os apps como texturas giradas), com o preparo do quadro na CPU abaixo de 1 ms.

#### Scenario: Tirar um app da pasta
- **WHEN** o modo de edição está ligado, o usuário clica na pasta e arrasta um app dela para cima da faixa
- **THEN** a pasta fecha, o app vai para a grade e o modo de edição continua

#### Scenario: Sem lentidão
- **WHEN** a pasta está aberta no modo de edição
- **THEN** nenhum quadro pinta a grade na CPU, e o preparo médio fica abaixo de 1 ms

### Requirement: Launchpad desenhado pela GPU
Every piece of the Launchpad SHALL be recorded for the GPU (shapes, meshes, letters and pictures kept by the GPU), with nothing painted on the CPU, when the compositor records its pieces. This covers:
- the tiles;
- the search field;
- the page dots;
- the open folder's band (cloth, beak, edges, glow, name or rename field);
- the highlight;
- the message of a search with nothing found.

No state of the Launchpad SHALL draw the grid as one picture painted on the CPU.

#### Scenario: Renomear pasta
- **WHEN** the user renames an open folder
- **THEN** the band with the field is recorded for the GPU, and the folder's apps stay as tiles of their own

#### Scenario: Busca sem resultado
- **WHEN** the search finds no app
- **THEN** only the message is drawn, recorded for the GPU, and no grid is painted on the CPU
