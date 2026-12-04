#!/bin/bash
# Record what the real SKPlus does with an outline and some keys, as a test case
# the editor must replay.
#
#   tools/skplus-record.sh CASE INPUT.OTL KEY...
#
# Writes testdata/cases/CASE/:
#   in.OTL      the outline SKPlus was given
#   keys.txt    the KEYs, one to a line: handbook key names, and text:... for typing
#   out.OTL     the file SKPlus saved on f2, pressed after the last KEY
#   screen.txt  its screen after the last KEY as text, with the cursor's place and
#               the rows that have a colored background (tools/skplus-screen.py);
#               the clock is blanked
# To pin down the cursor's column in the saved file too, end the KEYs by typing a
# character that is not in the outline, such as text:~
#
# Needs what tools/skplus-run.sh needs (tools/skplus-setup.sh once).
set -euo pipefail
[ $# -ge 2 ] || { sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
CASE=$1; IN=$2; shift 2

REPO=$(cd "$(dirname "$0")/.." && pwd -P)
OUT=$REPO/target/skplus/out
DEST=$REPO/testdata/cases/$CASE

# Four pictures a moment apart: the cursor blinks, and is the cell that differs.
"$REPO/tools/skplus-run.sh" "$CASE" "$IN" "$@" sleep:0.4 \
  "shot:${CASE}_a" sleep:0.13 "shot:${CASE}_b" sleep:0.13 "shot:${CASE}_c" sleep:0.13 "shot:${CASE}_d" \
  f2 sleep:1 >/dev/null

mkdir -p "$DEST"
[ "$IN" -ef "$DEST/in.OTL" ] || cp "$IN" "$DEST/in.OTL"
if [ $# -gt 0 ]; then printf '%s\n' "$@" > "$DEST/keys.txt"; else : > "$DEST/keys.txt"; fi
cp "$OUT/$CASE.OTL" "$DEST/out.OTL"
"$REPO/tools/skplus-screen.py" read "$OUT/${CASE}"_[abcd].png \
  | sed -E 's/[ 1][0-9]:[0-9][0-9][ap]m/--:--xm/' > "$DEST/screen.txt"
echo "recorded $DEST"
grep -E '^cursor:' "$DEST/screen.txt"
