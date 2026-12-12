## GL compared with the CPU

`shape_check` with `LIBGL_ALWAYS_SOFTWARE=1` compared GL with the CPU for the "waves" wallpaper, the "aurora" wallpaper and the "waves" saver. It ran 4 themes × 3 scales. The worst difference in a channel was 5 to 8, and no pixel differed by more than 24.

## Compositor's prepare time on the CPU

Measured in the hidden session, 1280×800, with an emulated GPU (llvmpipe):

| Case | CPU path | GPU path |
|---|---|---|
| "waves" saver, per frame, average | 9.16 ms | 0.83 ms |
| Opening the lock, worst frame | 18.5 ms | 7.0 ms |

## Audit v0.15.101 (prepare time, ms)

No regression.

| Scenario | Average | p95 |
|---|---|---|
| dock_hover | 0.28 | 0.30 |
| menus | 3.12 | 7.71 |
| expose | 0.25 | 0.41 |

## Visual check

All in the hidden session, in light and dark:
- the Launchpad background and the open folder with its cloth;
- the lock over "waves" and over the picture wallpaper;
- the login screen;
- the "waves" desktop.

The leftover faint grid on the login screen comes from the copy of the wallpaper kept for the login screen; the CPU path shows it too.
