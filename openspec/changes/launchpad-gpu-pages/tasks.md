## 1. Medição primeiro

- [ ] 1.1 Roteiro `bat-launchpad.sh` para a sessão oculta (120 apps falsos em `.local/share/applications`): abrir/fechar 5×, rodinha 6 páginas, arrasto de página, mouse sobre 20 ícones, abrir pasta, paginar a pasta, modo de edição; um `profmark`/`profdump` por cenário
- [ ] 1.2 Rodar a bateria no binário 0.15.90 instalado (linha de base)

## 2. Layout e paginação

- [ ] 2.1 `Layout` fixo 7 × 5 com ícones de 48 a 128 pt; testes de contagem de páginas
- [ ] 2.2 Pasta 7 × 3 com páginas (`fpage`), bolinhas na faixa, índices absolutos em clique, arrasto, seleção e teclado; testes
- [ ] 2.3 `view_off`/`fview_off`: troca de página animada pela rodinha, teclado (incluindo as setas) e bolinhas, sem a imagem da página antiga
- [ ] 2.4 Arrastar a página (fundo ou ícone fora da edição), soltar decide pela distância e pela velocidade, pontas que cedem; fundo fecha só ao soltar sem mover

## 3. Cena na GPU

- [ ] 3.1 Caminho de peças (`tiles_on`) para a exibição normal, a busca, o modo de edição e as páginas deslizando; destaque como peça à parte
- [ ] 3.2 Pasta parada nas camadas `fold_gpu`, com a faixa sem apps e os apps da página da pasta como peças cortadas na faixa
- [ ] 3.3 Ícones guardados enquanto fechada; preparo em segundo plano depois do login (4 ms a cada 8 ms); na abertura, no máximo 6 ms de ícones por quadro

## 4. Verificação e publicação

- [ ] 4.1 Capturas da sessão oculta: grade 7 × 5, pasta 7 × 3 com bolinhas, meio do arrasto, tema claro e escuro
- [ ] 4.2 Bateria nova contra a linha de base; metas da spec (preparo < 2 ms de média e < 4 ms de p95 por cenário)
- [ ] 4.3 Publicar a versão e arquivar
