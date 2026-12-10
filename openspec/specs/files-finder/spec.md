# files-finder Specification

## Purpose

O acabamento de Finder do Arquivos: colunas e barra lateral ajustáveis, nome escolhido na
Nova Pasta, transições animadas e a prévia do começo dos arquivos de texto.

## Requirements

### Requirement: Colunas redimensionáveis
O Arquivos SHALL deixar o usuário mudar a largura das colunas arrastando as divisórias, na
visão Lista (as divisórias do cabeçalho) e na visão em Colunas (a borda direita de cada
coluna), com o cursor de redimensionar sobre elas. Nenhuma coluna da Lista SHALL ficar mais
estreita que 48 pontos (a do nome, 120); na visão em Colunas, cada coluna SHALL ficar entre 140
e 600 pontos. As larguras SHALL ficar guardadas e valer ao reabrir o Arquivos. Arrastar uma
divisória do cabeçalho MUST NOT mudar a ordenação.

#### Scenario: Alargar a coluna Nome
- **WHEN** o usuário arrasta a divisória entre "Nome" e "Data de modificação" 80 pontos para a direita
- **THEN** a coluna Nome fica 80 pontos mais larga, a seguinte encolhe o mesmo tanto e a ordenação não muda

#### Scenario: Largura guardada
- **WHEN** o usuário ajusta as colunas, fecha e abre o Arquivos de novo
- **THEN** as colunas aparecem com as larguras ajustadas

#### Scenario: Coluna da visão em Colunas
- **WHEN** o usuário arrasta a borda direita de uma coluna na visão em Colunas
- **THEN** só aquela coluna muda de largura, entre 140 e 600 pontos, e as colunas novas abrem com a última largura escolhida

### Requirement: Barra lateral redimensionável
O Arquivos SHALL deixar o usuário mudar a largura da barra lateral arrastando a divisória entre
ela e o conteúdo, entre 120 e 400 pontos, com o cursor de redimensionar sobre a divisória. A
largura SHALL ficar guardada.

#### Scenario: Alargar a barra lateral
- **WHEN** o usuário arrasta a divisória da barra lateral 60 pontos para a direita
- **THEN** a barra lateral fica 60 pontos mais larga, o conteúdo ocupa o resto, e ao reabrir a largura continua

### Requirement: Nome da Nova Pasta
"Nova Pasta" (menu, atalho ou menu de contexto) SHALL abrir uma janela pequena pedindo o nome,
com o campo preenchido com "Pasta sem título" e todo escolhido. Se esse nome já existir na
pasta, o nome proposto SHALL ser "Pasta sem título 1", depois "Pasta sem título 2", e assim por
diante (o primeiro livre). Enter ou "Criar" SHALL criar a pasta com o nome do campo e escolhê-la
na janela do Arquivos; Esc ou "Cancelar" SHALL fechar sem criar. Um nome vazio, com "/" ou que
já exista MUST NOT criar nada e SHALL mostrar o motivo na janela.

#### Scenario: Nome padrão
- **WHEN** o usuário pede Nova Pasta numa pasta que já tem "Pasta sem título"
- **THEN** a janela abre com "Pasta sem título 1" escolhido

#### Scenario: Nome escolhido
- **WHEN** o usuário digita "Projetos 2027" e aperta Enter
- **THEN** a pasta "Projetos 2027" é criada e fica escolhida no Arquivos

#### Scenario: Nome repetido
- **WHEN** o usuário confirma um nome que já existe na pasta
- **THEN** nada é criado e a janela diz que o nome já está em uso

### Requirement: Transições animadas
Com as animações ligadas, o Arquivos SHALL animar: a troca de visão (Ícones, Lista, Colunas),
com cada item deslizando do lugar e do tamanho que tinha na visão antiga até o lugar e o
tamanho na nova (o resto da visão nova aparece no fim do movimento); a navegação (abrir uma
pasta, Voltar, Avançar, um item da barra lateral), com os itens da pasta nova crescendo até o
lugar deles, um depois do outro; abrir ou fechar o triângulo de uma pasta na Lista, com os itens
entrando ou saindo em cascata; e a visão em Colunas rolando suave até a coluna nova. Cada
transição MUST durar no máximo 350 ms e MUST NOT bloquear cliques nem teclas. Com as animações
desligadas, tudo SHALL mudar de uma vez.

#### Scenario: Trocar de visão
- **WHEN** o usuário troca de Ícones para Lista com as animações ligadas
- **THEN** cada ícone encolhe e desliza até a linha dele na Lista, e no fim aparecem as outras colunas

#### Scenario: Abrir uma pasta
- **WHEN** o usuário abre uma pasta com as animações ligadas
- **THEN** os itens da pasta crescem até o lugar deles, os primeiros antes dos últimos

#### Scenario: Abrir um triângulo
- **WHEN** o usuário abre o triângulo de uma pasta na Lista
- **THEN** os itens da pasta entram em cascata, de cima para baixo

#### Scenario: Animações desligadas
- **WHEN** as animações estão desligadas nas Preferências e o usuário abre uma pasta
- **THEN** o conteúdo novo aparece no mesmo quadro, sem nenhum quadro intermediário

### Requirement: Prévia de arquivos de texto
Arquivos de texto (por extensão conhecida de texto ou de código, ou por conteúdo em UTF-8 sem
bytes nulos no começo) SHALL aparecer como uma folha branca com as primeiras linhas do arquivo
em letra pequena e a extensão em maiúsculas e letras grandes (até 5 letras, por exemplo "TXT",
"JS", "JAVA"), no lugar do ícone genérico, em tamanhos de ícone de 32 pontos ou mais: na visão
de Ícones e na coluna de detalhes do Arquivos, na mesa e na pilha do Dock. A prévia SHALL ler
no máximo os primeiros 8 KB do arquivo, fora da linha da interface, e SHALL ser refeita quando
o arquivo muda. Arquivos sem extensão SHALL mostrar a folha sem a extensão.

#### Scenario: Código-fonte
- **WHEN** a pasta tem `main.rs` e a visão é Ícones
- **THEN** o ícone de `main.rs` é uma folha com as primeiras linhas do código e "RS" grande

#### Scenario: Arquivo binário
- **WHEN** um arquivo sem extensão de texto tem bytes nulos no começo
- **THEN** ele continua com o ícone de sempre

#### Scenario: Arquivo alterado
- **WHEN** o conteúdo de um arquivo de texto à vista muda
- **THEN** a prévia passa a mostrar o começo novo
