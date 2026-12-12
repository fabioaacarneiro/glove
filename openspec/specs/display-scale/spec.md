# display-scale Specification

## Purpose

TBD - created by archiving change display-auto-scale. Update Purpose after archive.

## Requirements

### Requirement: Escala automática por resolução e tamanho
Sem escala escolhida pelo usuário, cada monitor SHALL usar a escala da tabela, conforme o lado menor da resolução nativa e a diagonal física:

| Lado menor da resolução nativa | Diagonal < 16" | Diagonal ≥ 16" |
|---|---|---|
| até 1049 px | 1 | 1 |
| 1050–1300 px (1080p) | 1,25 | 1 |
| 1301–1800 px (2K) | 1,5 | 1,25 |
| 1801–3000 px (4K) | 1,75 | 1,5 |
| acima de 3000 px (8K) | 2 | 1,75 |

Sem tamanho físico confiável (menos de 50 mm, ou só a proporção, como 160 × 90 mm), o monitor SHALL contar como tela de 16" ou mais.

#### Scenario: Notebook Full HD de 15,6"
- **WHEN** a tela embutida é 1920 × 1080 com 344 × 194 mm
- **THEN** a escala é 1,25

#### Scenario: Monitor 4K de 27"
- **WHEN** o monitor é 3840 × 2160 com 597 × 336 mm
- **THEN** a escala é 1,5

### Requirement: Resolução nativa
Sem resolução escolhida pelo usuário, cada monitor SHALL ligar na resolução marcada como preferida pelo monitor (a nativa).

#### Scenario: Monitor com várias resoluções
- **WHEN** o monitor oferece 1920 × 1080 (preferida) e 1280 × 720
- **THEN** ele liga em 1920 × 1080

### Requirement: Conferência ao começar a desenhar
Depois que a GPU começa a desenhar (na tela de entrada e na sessão), o compositor SHALL reler os monitores e reaplicar resolução e escala. Na sessão, o painel "Iniciando sessão" SHALL continuar na tela até essa conferência terminar.

#### Scenario: Tamanho lido tarde
- **WHEN** no primeiro instante o EDID não informa o tamanho, e 400 ms depois informa 15,6"
- **THEN** a escala passa a 1,25 antes de o painel de início sumir

### Requirement: Tela de login pela regra da tela
A tela de login (`glove --greeter`) SHALL ligar cada monitor na resolução nativa e com a escala automática (resolução × tamanho), ignorando resolução e escala copiadas para `/etc/glove/login`. O monitor principal, o arranjo e o lado continuam valendo.

#### Scenario: Monitor 4K sozinho na tela de login
- **WHEN** só um monitor 3840 × 2160 de 700 × 400 mm está ligado e a configuração da tela de login tem `mode = "1920x1080@60"` da tela do notebook
- **THEN** a tela de login liga o monitor em 3840 × 2160 com escala 1,5

### Requirement: Ajuste fica com o seu monitor
A resolução e a escala do principal (`mode`/`scale`) SHALL valer só para o monitor nomeado em `output` (ou para qualquer um, com `output` vazio). Quando outro monitor ocupa o lugar do principal, ele SHALL usar os próprios ajustes (`others`) ou a resolução nativa e a escala automática; as Preferências SHALL gravar o ajuste desse monitor em `others`.

#### Scenario: Notebook fechado, só o monitor externo
- **WHEN** `output = "eDP-1"`, `mode = "1920x1080@60"` e só o HDMI-A-1 (4K) está conectado
- **THEN** o HDMI-A-1 liga em 3840 × 2160, não em 1920 × 1080

### Requirement: Tampa fechada com monitor externo
O Glove SHALL assumir a tampa do logind desde a partida (trava `handle-lid-switch`) e ler se ela está fechada antes de acender as telas. Com um monitor externo ligado, fechar a tampa SHALL só desligar a tela embutida, sem repouso nem bloqueio. Sem monitor externo, fechar a tampa SHALL bloquear e então fazer o que o logind está configurado para fazer (`HandleLidSwitch`, ou `HandleLidSwitchExternalPower` na tomada).

#### Scenario: Entrar com a tampa fechada e o monitor externo
- **WHEN** o usuário entra na sessão com a tampa fechada e só o monitor externo em uso
- **THEN** a tela embutida não acende, o sistema não suspende e a sessão não é bloqueada

#### Scenario: Fechar a tampa sem monitor externo
- **WHEN** a tampa fecha sem monitor externo e o logind está configurado para `suspend-then-hibernate`
- **THEN** a tela de bloqueio aparece e o Glove pede `systemctl suspend-then-hibernate`
