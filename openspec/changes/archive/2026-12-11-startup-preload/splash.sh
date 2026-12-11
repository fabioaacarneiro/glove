#!/bin/bash
# splash.sh BIN: the frames of the session-start splash (from the first moment the control
# file exists until 4 s later).
S=/tmp/claude-1000/s/469213241619/scratchpad
C=/tmp/claude-1000/gv/glove-ctl
for p in $(pgrep -x glove); do tr '\0' '\n' < /proc/$p/environ | grep -qx "HOME=$S/sess/home" && kill $p; done
sleep 1.5; rm -f $C
cd /home/fabio/Proyectos/Fabio/glove
(env -u WAYLAND_DISPLAY DISPLAY=:77 HOME=$S/sess/home GLOVE_BACKEND=winit GLOVE_DEBUG_CTL=1 GLOVE_PROF=1 XDG_RUNTIME_DIR=/tmp/claude-1000/gv LP_NUM_THREADS=2 PATH=/home/fabio/Proyectos/Fabio/glove/target/release:/usr/bin:/bin nice -n 19 "$1" > $S/sess-log.txt 2>&1 &)
rm -f /tmp/claude-1000/gv/wayland-1; for i in $(seq 1 800); do [ -S /tmp/claude-1000/gv/wayland-1 ] && break; sleep 0.01; done
printf "profmark splash\n" > $C; sleep ${SHOT_AT:-0.8}; DISPLAY=:77 import -window root $S/splash-shot.png; sleep 3.2; printf "profdump\n" > $C; sleep 0.5
grep -a "PROFDUMP" $S/sess-log.txt | sed 's/.*PROFDUMP //'
grep -a "TMPSEC" $S/sess-log.txt | awk '{s[$2]+=$3+0; n[$2]++; if($3+0>m[$2])m[$2]=$3+0} END{for(k in s) printf "  %s n=%d max=%.1f\n", k, n[k], m[k]}'
