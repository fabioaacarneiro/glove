#!/bin/bash
# first-use.sh: each feature used twice right after the session starts; a first use much
# slower than the second means something not ready ahead (to preload in the splash).
C=/tmp/claude-1000/gv/glove-ctl
w() { timeout $1 tail -f /dev/null; }
c() { printf "$1\n" > $C; w ${2:-0.2}; }
m() { c "profmark $1" 0.2; }
d() { c "profdump" 0.25; }
for r in 1 2; do
  m menubar$r; c "move 20 10"; c click 0.7; c "move 75 10" 0.5; c "key esc" 0.4; d
  m dockmenu$r; c "move 75 765"; c rclick 0.7; c "key esc" 0.4; d
  m dockhover$r; for x in $(seq 60 40 1200); do c "move $x 765" 0.03; done; c "move 640 400" 0.3; d
  m fan$r; c "move 1150 765"; c click 1.0; c "key esc" 0.6; d
  m launchpad$r; c "move 110 765"; c click 1.0; c "key esc" 0.7; d
  m expose$r; c "key f9" 1.0; c "key f9" 0.8; d
  m desktop$r; c "key f11" 1.0; c "key f11" 0.8; d
  m dashboard$r; c "key f12" 1.0; c "key f12" 0.8; d
  m search$r; c "key super+space" 0.8; c "key esc" 0.5; d
  m volume$r; c "key volup" 0.8; c "key voldown" 1.5; d
  m clipboard$r; c "key shift+super+v" 0.8; c "key esc" 0.5; d
  m forcequit$r; c "key ctrl+alt+escape" 0.8; c "key esc" 0.5; d
done
