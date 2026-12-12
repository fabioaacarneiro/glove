## ADDED Requirements

### Requirement: Launchpad desenhado pela GPU
Every piece of the Launchpad SHALL be recorded for the GPU (shapes, meshes, letters and pictures kept by the GPU), with nothing painted on the CPU, when the compositor records its pieces. This covers:
- the tiles;
- the search field;
- the page dots;
- the open folder's band (cloth, beak, edges, glow, name or rename field);
- the highlight;
- the message of a search with nothing found.

No state of the Launchpad SHALL draw the grid as one picture painted on the CPU.

#### Scenario: Renomear pasta
- **WHEN** the user renames an open folder
- **THEN** the band with the field is recorded for the GPU, and the folder's apps stay as tiles of their own

#### Scenario: Busca sem resultado
- **WHEN** the search finds no app
- **THEN** only the message is drawn, recorded for the GPU, and no grid is painted on the CPU
