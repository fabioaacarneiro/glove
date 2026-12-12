## Why

The user asked for the Launchpad to be drawn entirely by the GPU. 0.15.102 still had CPU paths:
- Renaming a folder and a search with nothing found drew the whole grid on the CPU (`draw_grade_grid`), with the tiles copied pixel by pixel.
- The bottom edge and the blue glow of the open folder were CPU pictures.
- The folder's beak and its light top line were paths painted on the CPU.
- The search field was a CPU picture.

## What Changes

- **No grid on the CPU.** The frame always uses one of the GPU paths:
  - the folder layers (now also while renaming: the band, with the field, is recorded again when the text or the caret changes);
  - the tiles as textures of their own (also for a search with nothing found, with the message recorded for the GPU over the grid).
  - `draw_grade_grid`, `blit` and the CPU tile pictures for the grid are gone.
- **Folder layers recorded.** The bottom edge is a gradient and a line. The glow is a radial shape. The beak is a triangle in the cloth's mean color, filled as a mesh. The top line is two lines plus two thin strips up the beak.
- **Search field recorded:** shapes and letters.
- A test (`launchpad_pieces_are_gpu`) checks that every Launchpad piece records nothing painted on the CPU, at scales 1, 1.25 and 2.

## Out of scope

- With `GLOVE_NO_GPU_CHROME=1`, the same pieces are painted on the CPU. This is the fallback.
- When the GPU cannot blur, the blurred wallpaper falls back to the CPU.
