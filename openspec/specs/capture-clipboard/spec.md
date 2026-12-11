# capture-clipboard Specification

## Purpose

Garante que a imagem copiada no editor de captura, com os desenhos daquele momento, continue
na área de transferência depois de salvar, fechar a janela ou fechar o app.

## Requirements

### Requirement: Ctrl+C copia a captura como está na tela

O editor de captura SHALL pôr na área de transferência, ao Ctrl+C ou em Copiar Imagem, a
imagem com os desenhos presentes naquele momento, em `image/png` e como arquivo, salva ou não.

#### Scenario: Cópia com desenhos não salvos
- **WHEN** o usuário desenha uma seta numa captura e aperta Ctrl+C sem salvar
- **THEN** colar em outro app cola a captura com a seta

#### Scenario: Desenho depois da cópia
- **WHEN** o usuário copia, depois desenha outro traço e não copia de novo
- **THEN** colar cola a imagem do momento do Ctrl+C, sem o traço novo

### Requirement: A cópia sobrevive ao fechar o editor

A imagem copiada SHALL continuar disponível para colar depois que a janela do editor fecha,
depois que o app do editor sai e depois que a captura é salva ou descartada, até que outra
coisa seja copiada.

#### Scenario: Fecha sem salvar
- **WHEN** o usuário copia uma captura marcada, fecha o editor e escolhe não salvar
- **THEN** colar em outro app cola a captura marcada

#### Scenario: Fecha o app inteiro
- **WHEN** o usuário copia uma captura marcada e sai do app do editor
- **THEN** colar em outro app cola a captura marcada

#### Scenario: Salva e fecha
- **WHEN** o usuário copia, salva e fecha o editor
- **THEN** colar em outro app cola a captura marcada

### Requirement: Metas de pronto

A mudança SHALL ser considerada pronta só quando, na sessão de teste, `wl-paste --type
image/png` devolver um PNG com a largura e a altura da captura nos três cenários de
fechamento, e o pixel de um traço conhecido tiver a cor do traço.

#### Scenario: Verificação automática
- **WHEN** o roteiro de teste copia uma captura com um traço vermelho e fecha o editor
- **THEN** o PNG lido pelo `wl-paste` tem o tamanho da captura e vermelho no ponto do traço
