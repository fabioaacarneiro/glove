#!/bin/sh
# Verifies a marked capture stays on the clipboard after the editor closes, in a test
# session (Xvfb + GLOVE_DEBUG_CTL=1). Usage: verify.sh CTL_FILE RUNTIME_DIR IMAGE MODE
#   MODE: nosave (close, "Don't Save"), save (Ctrl+S, then close), quit (Viewer > Quit,
#   "Don't Save").
# The window is expected where the Viewer opens a 400x300 image on a 1280x800 screen.
# Never use the "shot" command in between: a screenshot is copied too.
set -e
C=$1; export XDG_RUNTIME_DIR=$2 WAYLAND_DISPLAY=wayland-1; IMG=$3; MODE=$4
w() { echo "$1" > "$C"; sleep 0.7; }
w "run glove-view --draw $IMG"; sleep 3
w "move 500 350"; w down; for x in 540 580 620 660 700; do w "move $x 400"; done; w up
w "key ctrl+c"; sleep 1
case $MODE in
  nosave) w "move 283 164"; w click; sleep 1; w "move 570 417"; w click ;;
  save) w "key ctrl+s"; sleep 1; w "move 283 164"; w click ;;
  quit) w "move 98 11"; w click; w "move 136 133"; w click; sleep 1; w "move 570 417"; w click ;;
esac
sleep 2
if pgrep -f "^[^ ]*glove-view --draw $IMG" >/dev/null; then echo "FAIL the Viewer is still open"; exit 1; fi
OUT=$(mktemp --suffix=.png)
timeout 5 wl-paste -t image/png > "$OUT"
SIZE=$(identify -format '%wx%h' "$OUT")
PIX=$(convert "$OUT" -format '%[pixel:p{160,127}]' info:)
URI=$(timeout 5 wl-paste -t text/uri-list | head -1)
FILE=$(printf '%s' "${URI#file://}" | python3 -c 'import sys,urllib.parse;print(urllib.parse.unquote(sys.stdin.read().strip()))')
echo "$MODE: $SIZE stroke=$PIX file=$FILE"
[ "$SIZE" = "$(identify -format '%wx%h' "$IMG")" ] || { echo "FAIL size"; exit 1; }
case $PIX in srgb*\(23[0-9],4*) ;; *) echo "FAIL stroke"; exit 1 ;; esac
[ -f "$FILE" ] || { echo "FAIL file gone"; exit 1; }
echo OK
