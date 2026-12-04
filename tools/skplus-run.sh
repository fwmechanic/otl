#!/bin/bash
# Run the real SideKick Plus outliner on an .OTL file, off screen, and keep what
# it saves and shows.
#
#   tools/skplus-run.sh NAME INPUT.OTL [KEY...]
#
# Copies SKPOTL.EXE and INPUT.OTL (as OUTLINE.OTL) to a scratch C: drive, starts
# DOSBox on a private X server, opens the outline, sends the KEYs, and leaves in
# target/skplus/out/:
#   NAME.OTL     the outline file as SKPlus left it
#   NAME_0.png   the screen once the outline is open
#   NAME_1.png   the screen after the last KEY
# SKPlus writes the file on f2 (even when nothing changed) and on esc, so to see
# what it saves, end the KEYs with:  f2 sleep:1
# KEYs are named as the handbook names them (see tools/skplus-keys.py), one key to a
# token, e.g.  down kp+ c-k l text:hello
#
# Run tools/skplus-setup.sh once first. SKPOTL.EXE comes from $SKPLUS_DIR
# (default ~/SKPLUS), which is only read. The X display is $SKPLUS_DISPLAY
# (default :97). Nothing appears on the desktop.
set -uo pipefail
[ $# -ge 2 ] || { sed -n '2,19p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
NAME=$1; IN=$2; shift 2

REPO=$(cd "$(dirname "$0")/.." && pwd -P)
W=$REPO/target/skplus
SRC=${SKPLUS_DIR:-$HOME/SKPLUS}
export DISPLAY=${SKPLUS_DISPLAY:-:97}
unset WAYLAND_DISPLAY

die() { echo "skplus-run: $*" >&2; exit 1; }
[ -x "$W/venv/bin/python" ] || die "run tools/skplus-setup.sh first"
[ -f "$IN" ] || die "no such file: $IN"
[ -f "$SRC/SKPOTL.EXE" ] || die "no SKPOTL.EXE in $SRC (set SKPLUS_DIR)"
XVFB=$(command -v Xvfb || echo "$W/xvfb/usr/bin/Xvfb")
[ -x "$XVFB" ] || die "no Xvfb; run tools/skplus-setup.sh"
[ ! -e "/tmp/.X${DISPLAY#:}-lock" ] || die "X display $DISPLAY is in use (set SKPLUS_DISPLAY)"

# A fresh C: drive each time: SKPlus writes its swap files and the outline there.
rm -rf "$W/c"
mkdir -p "$W/c" "$W/out"
cp "$SRC/SKPOTL.EXE" "$W/c/"
cp "$IN" "$W/c/OUTLINE.OTL"

cat > "$W/dosbox.conf" <<CONF
[sdl]
fullscreen=false
output=surface
usescancodes=false
[dosbox]
machine=svga_s3
memsize=16
[render]
aspect=false
scaler=none
[cpu]
core=auto
cycles=20000
[mixer]
nosound=true
[midi]
mpu401=none
mididevice=none
[sblaster]
sbtype=none
[gus]
gus=false
[speaker]
pcspeaker=false
tandy=off
disney=false
[dos]
xms=true
ems=true
umb=true
fcbs=16,8
[autoexec]
mount c $W/c
c:
SKPOTL.EXE /G
exit
CONF

XPID=; DPID=
cleanup() {
  [ -z "$DPID" ] || kill "$DPID" 2>/dev/null
  [ -z "$XPID" ] || kill "$XPID" 2>/dev/null
  wait 2>/dev/null
}
trap cleanup EXIT

"$XVFB" "$DISPLAY" -screen 0 800x600x24 -nolisten tcp >"$W/xvfb.log" 2>&1 &
XPID=$!
sleep 1
kill -0 "$XPID" 2>/dev/null || die "Xvfb did not start (see $W/xvfb.log)"
SDL_VIDEODRIVER=x11 SDL_AUDIODRIVER=dummy dosbox -conf "$W/dosbox.conf" -noconsole >"$W/dosbox.log" 2>&1 &
DPID=$!
sleep 4
kill -0 "$DPID" 2>/dev/null || die "DOSBox did not start (see $W/dosbox.log)"

# The first enter picks Outlook from the opening menu, the second opens outline 1.
SKPLUS_OUT="$W/out" "$W/venv/bin/python" "$REPO/tools/skplus-keys.py" \
  enter sleep:1.5 enter sleep:1.5 "shot:${NAME}_0" "$@" sleep:0.6 "shot:${NAME}_1" || die "sending keys failed"
sleep 0.5
cleanup
trap - EXIT

cp "$W/c/OUTLINE.OTL" "$W/out/$NAME.OTL"
if cmp -s "$IN" "$W/out/$NAME.OTL"; then
  echo "$NAME: file identical to the input ($(stat -c %s "$IN") bytes)"
else
  echo "$NAME: file differs from the input -> $W/out/$NAME.OTL"
fi
echo "screens: $W/out/${NAME}_0.png  $W/out/${NAME}_1.png"
