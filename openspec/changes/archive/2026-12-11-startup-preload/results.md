# Resultados (Glove OS 0.15.94)

Sessão oculta (Xvfb, GPU emulada por llvmpipe). Preparo = CPU do compositor por quadro, em ms.

## Splash de abertura (`splash.sh`)

| | Antes | Depois |
|---|---|---|
| Papel de parede | 173–180 ms num quadro (a imagem aberta duas vezes, e `ffmpeg -version` rodando no quadro) | 2–4 ms (aberta e ajustada numa linha de execução separada) |
| Dock, primeiro desenho | 33–44 ms num quadro | ícones em fatias de 4 ms, por vários quadros |
| Painel, por quadro | ~3 ms (redesenhado a cada 0,5%) | ~0,3 ms (a barra é recorte de textura na GPU) |
| Pior quadro | ≥180 ms | 10,7–11,8 ms |

## Primeiro e segundo uso (`first-use.sh`, pior quadro)

| Recurso | 1º uso antes | 1º uso depois | 2º uso depois |
|---|---|---|---|
| Menu da barra | 10,4 | 4,2 | 4,2 |
| Painel de Widgets | 16,9 | 5,8 | 8,6 (o relógio redesenhado a cada segundo) |
| Todos os Apps | ~11 (a pasta redesenhada a cada abertura) | 3,1 | 1,4 |
| Busca Rápida | 3,0 | 3,0 | 3,2 |
| Leque de Downloads | 2,5 | 2,2 | 1,3 |

Meta da spec cumprida: o pior quadro do primeiro uso fica no máximo 2 ms acima do segundo. A linha de base de "Todos os Apps" na tabela bruta (`first-use-result.txt`) é inválida: o F4 da bateria não abria a grade. O valor de ~11 ms vem de uma medição feita com o clique no Dock.

## Achados no caminho

- **Pastas do Launchpad:** a cada abertura a grade era remontada, as pastas ganhavam números novos e os ícones delas eram redesenhados. Agora a grade só é remontada quando a lista de apps muda.
- **Dashboard:** os widgets só eram carregados na primeira abertura. O pré-carregamento passou a carregá-los antes.
- **Leitura do disco:** a leitura antecipada (`posix_fadvise`, prioridade de disco idle) não é mensurável na sessão de teste, com o disco já em cache. O efeito aparece num boot a frio.

## Fica para depois

- Relógio do Painel de Widgets: os ponteiros girados pela GPU, em vez do widget redesenhado a cada segundo (~2–3 ms).
- Destaques da barra de menu, do Dock e da Busca, redesenhados na CPU a cada mudança (1,5–3 ms).
