# Proposta: Criar a camada Glove Boot

## Por quê

O processo de boot é parte da identidade e da confiabilidade do Glove OS. É necessário organizar a integração UEFI, kernel, initramfs, seleção de entradas, assinatura e recuperação sem assumir prematuramente a escrita de um bootloader completo.

## O Que Muda

- Definir a arquitetura de boot e separar boot manager, bootloader, firmware, kernel e initramfs.
- Criar ferramentas Glove para configurar e validar entradas de boot e recuperação.
- Avaliar UKI e Secure Boot com componentes maduros antes de considerar um bootloader próprio.

## Capacidades

### Novas Capacidades

- `glove-boot`

### Capacidades Modificadas

- Nenhuma nesta proposta. A integração com capacidades existentes deverá ser identificada após inspeção das specs e do código.

## Fora de escopo

- Implementar automaticamente as demais fases do roadmap.
- Remover componentes Linux existentes sem plano de migração aprovado.
- Alterar a estrutura atual de `glove` e `glove-ui` sem necessidade comprovada.
