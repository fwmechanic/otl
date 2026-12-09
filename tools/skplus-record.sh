#!/bin/bash
# Record what the real SKPlus does with an outline and some keys, as a test case
# the editor must replay.
#
#   tools/skplus-record.sh CASE INPUT.OTL KEY...
#   tools/skplus-record.sh CASE new KEY...        SKPlus starts with no file
#   tools/skplus-record.sh -n CASE INPUT.OTL KEY...   the KEYs end in a note's window
#
# Writes testdata/cases/CASE/:
#   in.OTL      the outline SKPlus was given (none: it started a new outline)
#   keys.txt    the KEYs, one to a line: handbook key names, and text:... for typing
#   out.OTL     the file SKPlus saved on f2, pressed after the last KEY
#   screen.txt  its screen after the last KEY as text, with the cursor's place and
#               the rows that have a colored background (tools/skplus-screen.py);
#               the clock is blanked
# With -n the screen is the note's window, and the file is what SKPlus saved after
# esc had closed it: F2 does nothing in that window.
# To pin down the cursor's column in the saved file too, end the KEYs by typing a
# character that is not in the outline, such as text:~
#
# Needs what tools/skplus-run.sh needs (tools/skplus-setup.sh once).
set -euo pipefail
CLOSE=()
if [ "${1:-}" = -n ]; then CLOSE=(esc sleep:0.4); shift; fi
[ $# -ge 2 ] || { sed -n '2,21p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
CASE=$1; IN=$2; shift 2
case $CASE in ''|.|..|*/*) echo "skplus-record: give the case a name without a path" >&2; exit 2 ;; esac

REPO=$(cd "$(dirname "$0")/.." && pwd -P)
OUT=$REPO/target/skplus/out
DEST=$REPO/testdata/cases/$CASE
mkdir -p "$OUT"
exec 8>"$OUT/$CASE.record.lock"
flock -n 8 || { echo "already recording $CASE" >&2; exit 1; }

# Two pictures, with the cursor on and off: it blinks, and is the cell that differs.
# Then f2 twice: when SKPlus has a "Cannot ..." box up, the first f2 only takes
# the box away and the second saves.
# Only the window is watched (rows 1 to 45 of the screen, 16 pixels each in the
# picture), not the clock on the frame below it.
rm -f "$OUT/${CASE}"_[ab].png
"$REPO/tools/skplus-run.sh" "$CASE" "$IN" "$@" sleep:0.4 "blink:${CASE}:1280x720+0+16" "${CLOSE[@]}" f2 sleep:0.6 f2 sleep:1 >/dev/null

STAGE=$(mktemp -d "$OUT/$CASE.record.XXXXXX")
trap 'rm -rf -- "$STAGE"' EXIT
if [ "$IN" != new ]; then cp -- "$IN" "$STAGE/in.OTL"; fi
if [ $# -gt 0 ]; then printf '%s\n' "$@" > "$STAGE/keys.txt"; else : > "$STAGE/keys.txt"; fi
cp "$OUT/$CASE.OTL" "$STAGE/out.OTL"
"$REPO/tools/skplus-screen.py" read "$OUT/${CASE}"_[ab].png \
  | sed -E 's/[ 1][0-9]:[0-9][0-9][ap]m/--:--xm/' > "$STAGE/screen.txt"
grep -E '^cursor: row' "$STAGE/screen.txt" || { echo "skplus-record: the cursor was not found; record $CASE again" >&2; exit 1; }
# An interrupted install is still missing its screen and will be retried.
mkdir -p "$DEST"
rm -f "$DEST/screen.txt"
if [ "$IN" = new ]; then rm -f "$DEST/in.OTL"; else mv "$STAGE/in.OTL" "$DEST/in.OTL"; fi
mv "$STAGE/keys.txt" "$STAGE/out.OTL" "$DEST/"
mv "$STAGE/screen.txt" "$DEST/screen.txt"
echo "recorded $DEST"
