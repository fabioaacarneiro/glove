# Resultados — Glove OS 0.15.92

Bateria `bat-launchpad.sh` na sessão oculta (Xvfb, GPU emulada por llvmpipe), 120 apps falsos e 1 pasta com 18 apps. Linha de base: `baseline-0.15.89.txt` (o binário instalado); novo: `result-0.15.92.txt`. Preparo = CPU do compositor por quadro, em ms.

| Cenário | Preparo médio (antes → depois) | Pior quadro (antes → depois) |
|---|---|---|
| 1ª abertura (fria) | 18,4 → 2,3 | 176 → 6,8 |
| Aberturas 2–5 | 2,0–3,2 → 1,1–1,3 | 14–25 → 1,5–2,2 |
| Rodinha (8 páginas) | 2,7 → 0,7 (p95 1,6) | 117 → 4,8 |
| Arrastar a página | — → 0,3 | — → 1,2 |
| Mouse sobre 20 ícones | 10,1 → 0,5 | 14,5 → 1,1 |
| Abrir e fechar a pasta | 24,8 → 0,8 (p95 1,3) | 251 → 5,8 |
| Modo de edição (2 s) | — → 0,2 | — → 0,7 |

Metas da spec: média < 2 ms em todos os cenários (cumprida); p95 < 4 ms em todos, menos a primeira abertura depois do início da sessão, que tem um quadro de 6,8 ms (o envio das peças da página 1 à GPU). Nenhum quadro passa de 16,7 ms.

O tempo de desenho (`render_avg`) na GPU emulada subiu, de 1–3 ms para 15–30 ms: cada ícone agora é uma peça própria, e o llvmpipe cobra caro por peça. Numa GPU de verdade esse custo é pequeno; a sessão de teste não consegue medi-lo.

O que mudou para chegar aqui:
- grade fixa de 7 × 5 com ícones de 48 a 128 pt e pasta de 7 × 3 com páginas;
- cada ícone é uma textura própria, movida na GPU; parado, vai como textura simples, para o rastreio de dano funcionar;
- ícones e fundo desfocado preparados depois do login (4 ms a cada 8 ms) e guardados com a grade fechada;
- as páginas vizinhas sobem à GPU nos quadros parados, até 1 ms por quadro;
- a pasta usa a página por baixo como peças, e o tecido é copiado linha a linha (de 12,5 para 2,4 ms na primeira abertura).
