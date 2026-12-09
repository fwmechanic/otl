#!/bin/bash
# Record the cases that tools/skplus-cases.py lists and testdata/cases/ does not
# have yet, three at a time.
#
#   tools/skplus-record-cases.sh [-a] [PATTERN]
#
# PATTERN is an extended regular expression that a case's name must match (every
# case if none is given). A case counts as recorded when its folder has a
# screen.txt and an out.OTL. With -a those are recorded again too: git status
# then shows whether SKPlus still does what the recording has.
# Each of the three streams has an X display of its own, from $SKPLUS_DISPLAYS
# (default ":95 :96 :97"). A case takes about 18 s, so 100 take ten minutes.
# What each recording printed is in target/skplus/log/CASE.log; a case that
# failed is named, and so are those that are still not recorded at the end
# (a cursor that was not found is the usual reason: run it again).
#
# The usual round for a new command: add its cases to tools/skplus-cases.py, run
# this with a pattern for them, read testdata/cases/CASE/screen.txt of each, then
# write the command and let the replay (recorded_cases_replay) compare.
#
# Needs what tools/skplus-run.sh needs (tools/skplus-setup.sh once).
set -uo pipefail
AGAIN=
if [ "${1:-}" = -a ]; then AGAIN=1; shift; fi
case "${1:-}" in -*) sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;; esac
PATTERN=${1:-.}

cd "$(dirname "$0")/.." || exit 1
LOG=target/skplus/log
mkdir -p "$LOG"
read -r -a DISPLAYS <<<"${SKPLUS_DISPLAYS:-:95 :96 :97}"

name_of() { echo "$1" | sed -E 's/^tools\/skplus-record\.sh (-n )?([^ ]+) .*/\2/'; }
recorded() { [ -s "testdata/cases/$1/screen.txt" ] && [ -s "testdata/cases/$1/out.OTL" ]; }
# The lines of tools/skplus-cases.py that record a case of the pattern: all of
# them, or those of the cases that are not recorded.
lines() {
  tools/skplus-cases.py | grep '^tools/skplus-record\.sh ' | while IFS= read -r line; do
    name=$(name_of "$line")
    echo "$name" | grep -q -E -- "$PATTERN" || continue
    if [ -n "$1" ] || ! recorded "$name"; then echo "$line"; fi
  done
}

TODO=$(mktemp "$LOG/todo.XXXXXX") || exit 1
lines "$AGAIN" >"$TODO"
echo "to record: $(wc -l <"$TODO")"
n=${#DISPLAYS[@]}
for i in "${!DISPLAYS[@]}"; do
  ( awk -v i="$i" -v n="$n" 'NR % n == i' "$TODO" | while IFS= read -r line; do
      name=$(name_of "$line")
      SKPLUS_DISPLAY=${DISPLAYS[$i]} sh -c "$line" >"$LOG/$name.log" 2>&1 || echo "FAILED $name (see $LOG/$name.log)"
    done ) &
done
wait
left=$(lines "" | while IFS= read -r line; do name_of "$line"; done | tr '\n' ' ')
echo "not recorded: ${left:-none}"
