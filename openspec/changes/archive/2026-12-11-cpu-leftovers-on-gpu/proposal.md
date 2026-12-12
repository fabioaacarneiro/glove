## Why

Some pieces were left on the CPU on purpose in 0.15.96–0.15.98: cursors, the Launchpad tiles, the screenshot thumbnail, the Modern lock and startup panels and the screen saver. The user asked to move them to the GPU too, for the shortest response time.

## What Changes

- Cursors are drawn with `gpu_canvas`. The X cursor theme export flattens a recorded canvas before reading its pixels.
- Launchpad tiles are recorded straight as GPU lists: the frozen icon and the letters, with no pixel copy. CPU tiles are made only for the CPU fallback.
- The screenshot thumbnail draws its picture with `draw_frozen`, so the GPU keeps it under its own id.
- The Modern lock panel, the lock clock and the Modern startup panel use `gpu_canvas`.
- The screen saver is drawn with `gpu_canvas`. A gradient filling a rectangle that is not straight rows (radial, diagonal) now goes to the GPU shape program.
- `prof::ahead` counts work done on another timer (the saver frame) in the next frame's prepare time.

## Impact

- glove-ui 0.2.135 (`chrome::chrome_gpu`, `Canvas::flattened` public, gradient rectangles as shapes).
- Compositor: `grade.rs`, `shot_thumb.rs`, `saver.rs`, `prof.rs`; apptheme `cursors.rs`.
- These still read their own pixels and stay on the CPU, off the frame path:
  - the wallpaper scaling, which already runs in a separate thread;
  - the lock and login blur;
  - the linen and blur of the Launchpad folder;
  - the free curves of the "waves" saver.
