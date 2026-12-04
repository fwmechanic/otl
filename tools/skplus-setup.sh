#!/bin/bash
# Prepare target/skplus/ for tools/skdis.py and tools/skplus-run.sh. Nothing is
# installed outside the repo, and running it again does no harm.
#   target/skplus/venv/   Python with capstone (disassembler) and python-xlib (sends keys)
#   target/skplus/xvfb/   the Xvfb X server, unpacked from its .deb (skipped if Xvfb is installed)
set -euo pipefail
cd "$(dirname "$0")/.."
W=target/skplus
mkdir -p "$W"

[ -x "$W/venv/bin/python" ] || python3 -m venv "$W/venv"
"$W/venv/bin/pip" install -q capstone python-xlib

if ! command -v Xvfb >/dev/null && [ ! -x "$W/xvfb/usr/bin/Xvfb" ]; then
  tmp=$(mktemp -d)
  (cd "$tmp" && apt-get download xvfb >/dev/null)
  dpkg -x "$tmp"/xvfb_*.deb "$W/xvfb"
  rm -rf "$tmp"
fi

for t in dosbox import convert; do
  command -v "$t" >/dev/null || echo "missing: $t (tools/skplus-run.sh needs it)"
done
echo "ready: $W"
