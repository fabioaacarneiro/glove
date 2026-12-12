## ADDED Requirements

### Requirement: Formas pela GPU
No modo GPU, o preenchimento e o contorno de retângulos arredondados, círculos e elipses com cor lisa ou degradê (linear ou radial, até 8 paradas) SHALL ser desenhados pela GPU, sem pintura pela CPU. A diferença para a CPU SHALL ficar na borda suavizada.

#### Scenario: Calculadora do Painel
- **WHEN** o widget da calculadora é desenhado em modo GPU
- **THEN** os 74 botões e fundos arredondados entram na lista como formas, e a diferença para a CPU fica só nos pixels da borda
