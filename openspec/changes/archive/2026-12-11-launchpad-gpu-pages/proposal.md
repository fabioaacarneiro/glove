## Why

O Launchpad ("Todos os Apps") ainda é lento quando abre com muitos ícones, e isso passa a sensação de um sistema pesado e mal feito. Hoje:

- a grade inteira é uma imagem do tamanho da tela, desenhada na CPU;
- passar o mouse de um ícone para outro redesenha essa imagem e a manda inteira de novo para a GPU;
- abrir depois de 60 s fechado redesenha todos os ícones da página num único quadro (até ~165 ms);
- a grade muda de 3×2 a 8×6 conforme a tela, com ícones pequenos (60 ou 72 pt).

O usuário quer o comportamento do Launchpad do Mac:

- grade fixa de 7 colunas × 5 linhas por página, com ícones maiores;
- paginação animada pela rodinha do mouse ou clicando e arrastando a tela;
- dentro de uma pasta, grade de 7 × 3 com a mesma paginação;
- tudo desenhado pela GPU.

## What Changes

- **Grade fixa 7 × 5.** Cada página tem no máximo 7 colunas e 5 linhas (35 itens). Passando disso, nasce outra página. Os ícones crescem para ocupar a tela (até 128 pt).
- **Pastas abertas em 7 × 3.** A faixa da pasta mostra no máximo 7 colunas × 3 linhas por página. Com mais apps, a pasta ganha páginas próprias, com bolinhas e a mesma paginação.
- **Paginação que acompanha a mão.** Clicar e arrastar para o lado (no fundo ou sobre um ícone, fora do modo de edição) leva a página junto com o mouse. Ao soltar, ela vai para a página seguinte ou anterior, ou volta.
  - A rodinha, as setas do teclado e as bolinhas também trocam de página.
  - Nos dois casos os ícones de uma página saem para um lado enquanto os da outra entram pelo outro, com freio no fim.
- **Tudo na GPU.**
  - Cada ícone com o nome é uma textura pequena, desenhada uma vez. A cada quadro a GPU só move, esmaece e gira (no modo de edição) essas texturas.
  - O destaque do item sob o mouse é uma peça à parte.
  - A faixa da pasta é uma textura feita uma vez por pasta.
  - Na exibição normal deixa de existir a imagem da grade do tamanho da tela.
- **Sem travar na abertura.**
  - Os ícones são preparados em segundo plano depois do login, aos poucos e sem travar nenhum quadro.
  - Ficam guardados enquanto a lista de apps não muda.
  - Se ainda faltar algum ícone ao abrir, cada quadro desenha só o que cabe no tempo e o resto aparece nos quadros seguintes.
- **Bateria de desempenho** no fim: abrir, trocar de página (rodinha e arrasto), passar o mouse, abrir pasta, paginar dentro da pasta e modo de edição, medidos no compositor (`profmark`/`profdump`) e comparados com a versão 0.15.90.

## Capabilities

### New Capabilities
- `launchpad`: grade de apps em páginas 7×5, pastas 7×3, paginação animada por rodinha, arrasto, teclado e bolinhas, desenho na GPU, metas de desempenho.

### Modified Capabilities
(nenhuma)

## Impact

- `crates/compositor/src/grade.rs`: layout, pastas paginadas, cena em peças, arrasto de página, preparo em segundo plano.
- `crates/compositor/src/render.rs`: elementos de GPU de cada peça.
- `crates/compositor/src/input.rs`: soltar e arrastar no fundo.

## Fora do escopo

- Gestos de três ou quatro dedos no touchpad para virar página (a rolagem com dois dedos continua virando).
- Reordenar páginas inteiras.
- Mudar o visual dos ícones, da faixa da pasta ou do fundo desfocado.
