# window-animations Specification

## Purpose

A escolha do usuário de ter ou não animações de transição dentro das janelas dos apps do Glove.

## Requirements

### Requirement: Opção de animações das janelas
As Preferências (Aparência) SHALL ter a opção "Animar transições nas janelas", ligada por
padrão. Desligada, ou com "Reduzir efeitos" ligado, os apps do Glove MUST NOT animar
transições dentro das janelas. A mudança SHALL valer nas janelas já abertas, sem reabrir.

#### Scenario: Desligar
- **WHEN** o usuário desmarca "Animar transições nas janelas" com o Arquivos aberto
- **THEN** a próxima troca de visão no Arquivos acontece sem animação

#### Scenario: Reduzir efeitos
- **WHEN** "Reduzir efeitos" está ligado e a opção de animações também
- **THEN** os apps não animam as transições
