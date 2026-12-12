## Why

The user set a strong rule on 2026-12-11: Glove is drawn and rendered by the GPU, entirely or almost. What was left on the CPU must move to the GPU too. In 0.15.99 these still painted pixels on the CPU:
- the lock, login and Launchpad blurs;
- the cloth of the open Launchpad folder;
- the curves of the "waves" saver and wallpaper;
- the wallpapers drawn by code.

## What Changes

- **GPU blur.** A blur program in the painter (`gl::BlurStep`) halves the picture in steps, then runs the gaussian across and down. In the compositor, `gpuchrome::blur` chains these passes in GPU textures, and `Tex::blurred` asks for a blur when the texture is uploaded.
  - The lock blurs the screen's wallpaper texture, which is already on the GPU.
  - The Launchpad blurs the main screen's wallpaper texture.
  - The login screen sends its small picture once and blurs it at half size.
  - When the GPU cannot blur, the same look is made on the CPU (three boxes).
- **Meshes with smoothed edges.** `Canvas::fill_strip` turns the band between two lines into quads that the shape program fills. The edge is smoothed by the distance to the top and bottom edges. The "waves" saver and wallpaper use it.
- **Drawn wallpapers recorded for the GPU.** `wallpaper::render_part_gpu` records waves, aurora, plain and color.
- **Launchpad cloth.** The cloth is a tile kept by the GPU and repeated (`draw_frozen`); its rows are no longer copied.
- `Tex` keeps its GPU texture (`gl_texture`) so another texture can read it.
- The lid is handled by Glove (0.15.100, published earlier).

## Out of scope

- Decoding the image of a wallpaper (JPEG and PNG). It is CPU work and runs in a thread of its own.
- Fitting that image to the screen, also in that thread. Sending the whole image to the GPU would weigh more on the main thread (up to ~96 MB) than sending it already at the screen size.
