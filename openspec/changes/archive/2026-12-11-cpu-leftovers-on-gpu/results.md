Measured in the hidden session with emulated GPU (llvmpipe), 1280×800. The figure is the compositor's prepare time on the CPU per frame (ms, avg / p95), CPU path versus GPU path:

| Saver | CPU (`GLOVE_NO_GPU_CHROME=1`) | GPU |
|---|---|---|
| aurora | 22.63 / 28.45 | 0.67 / 4.00 |
| bubbles | 7.63 / 11.25 | 1.21 / 4.85 |
| stars | 3.27 / 7.26 | 1.28 / 5.26 |
| clock | 2.07 / 6.07 | 0.79 / 4.48 |
| waves | 8.67 / 13.88 | 6.61 / 9.81 |

With llvmpipe the GPU drawing also runs on the CPU, so the "draw" column grows there. On a real GPU it does not.

General audit v0.15.99 (no regression):

| Scenario | Prepare (ms, avg / p95) |
|---|---|
| dock_hover | 0.27 / 0.44 |
| menus | 3.07 / 7.08 |
| expose | 0.21 / 0.36 |
