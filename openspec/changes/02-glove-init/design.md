# Design: Criar o Glove Init


## Escopo

Este change especifica o componente `glove-init`, potencialmente publicado em repositório próprio. A implementação deve ocorrer somente após aprovação da arquitetura do Glove System.

## Modelo funcional

- PID 1 mínimo, com responsabilidades estritamente definidas.
- Supervisor de serviços com estados: inactive, starting, running, stopping, failed.
- Grafo de dependências com detecção de ciclos e ordenação.
- Sinais, timeouts, reinício com limite e backoff configurável.
- Captura de stdout/stderr ou integração com o sistema de logs definido pela arquitetura.
- Alvos de inicialização (targets) e shutdown ordenado.
- Modo de emergência e diagnóstico.

## Interoperabilidade

Não presumir que todos os serviços Linux podem ser iniciados diretamente sem systemd. Inventariar dependências de D-Bus, logind, udev, PAM, sockets, tmpfiles, mounts e unidades existentes. Definir uma estratégia de coexistência ou compatibilidade; não prometer compatibilidade systemd completa sem implementação e testes.

## Segurança e robustez

Executar com privilégios mínimos quando possível; validar arquivos de unidade; proteger sockets de controle; evitar shell interpolation; tratar falhas de filesystem e falta de memória; não bloquear indefinidamente o boot.

## Estratégia de implementação

1. Protótipo em VM como supervisor de processos comum.
2. Testes de estados, dependências e sinais.
3. Prova de conceito como PID 1 em QEMU.
4. Integração com serviços mínimos do Glove.
5. Testes de falha, reinício, desligamento e recuperação.
6. Só então propor adoção opcional em imagem de teste.

## Não objetivos

- Não substituir systemd no host de desenvolvimento.
- Não reimplementar udev, logind, D-Bus ou PAM nesta change.
- Não executar scripts arbitrários como root sem modelo de segurança.
