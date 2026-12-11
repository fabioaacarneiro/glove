#!/bin/bash
# bat-launchpad.sh FX FY HX0 HY: performance battery of the Launchpad in the hidden session.
# FX,FY: the folder tile; HX0,HY: first icon of a row to hover along. One profmark/profdump
# per scenario (the numbers go to the session log).
C=/tmp/claude-1000/gv/glove-ctl
FX=$1; FY=$2; HX0=$3; HY=$4
w() { timeout $1 tail -f /dev/null; }
c() { printf "$1\n" > $C; w ${2:-0.15}; }
open() { c "move 128 762"; c "click" 0.9; }
close() { c "key esc" 0.6; }
# 1. Open and close (the first opening after the start is the cold one).
for r in 1 2 3 4 5; do c "profmark open$r" 0.2; open; c "profdump" 0.2; close; done
# 2. Wheel: 4 pages forward and back.
open; c "move 640 400"; c "profmark wheel" 0.2
for i in 1 2 3 4; do c "scroll 15" 0.5; done
for i in 1 2 3 4; do c "scroll -15" 0.5; done
c "profdump" 0.2
# 3. Drag the page (from the right edge to the left, then back).
if [ -z "$SKIP_DRAG" ]; then
c "profmark dragpage" 0.2
c "move 1240 420"; c "down"
for x in $(seq 1220 -40 600); do c "move $x 420" 0.03; done
c "up" 0.6
c "move 300 420"; c "down"
for x in $(seq 320 40 940); do c "move $x 420" 0.03; done
c "up" 0.6
c "profdump" 0.2
fi
# 4. Mouse over 20 icons.
c "profmark hover" 0.2
for i in $(seq 0 19); do c "move $((HX0 + (i % 10) * 64)) $((HY + (i / 10) * 106))" 0.08; done
c "profdump" 0.2
# 5. Folder: open, stay, close.
c "profmark folder" 0.2
c "move $FX $FY"; c "click" 1.0; c "click" 1.0
c "profdump" 0.2
# 6. Edit mode: hold an icon, 2 s of jiggle.
c "move $HX0 $HY"; c "down" 0.8; c "up" 0.2
c "profmark edit" 0.2; w 2; c "profdump" 0.2
c "key esc" 0.4
close
