#!/usr/bin/env python3
"""Read SKPlus's 80x50 text screen back from screenshots taken by tools/skplus-run.sh.

  tools/skplus-screen.py read SHOT.png [SHOT.png ...]
      Prints the 50 rows of text, then where the cursor is and which rows have a
      colored background (the title, the bar on the current headline, the key legend).
      The cursor blinks, so it is found only when given several shots taken a moment
      apart: it is the cell that changes.
  tools/skplus-screen.py learn SHOT.png
      Rebuilds tools/skplus-font.txt, the shapes of the characters, from the screen
      of the "font" case that tools/skplus-cases.py writes.

Rows and columns count from 0. A cell that matches no known shape prints as "?".
Needs ImageMagick's convert.
"""
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROWS, COLS, CELL = 50, 80, 8
FONT = Path(__file__).with_name("skplus-font.txt")
# What the PC shows for the bytes Python's cp437 codec leaves as control characters.
LOW = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼"


def char_of(code):
    if code < 0x20:
        return LOW[code]
    return "⌂" if code == 0x7F else bytes([code]).decode("cp437")


def cells(png):
    """The screen as rows of cells; a cell is its 64 pixels, each a color number."""
    raw = subprocess.run(["convert", png, "-scale", "50%", "-depth", "8", "rgb:-"],
                         check=True, capture_output=True).stdout
    width, height = COLS * CELL, ROWS * CELL
    if len(raw) != width * height * 3:
        sys.exit(f"skplus-screen: {png} is not a screenshot of the 80x50 screen")
    px = [int.from_bytes(raw[i:i + 3], "big") for i in range(0, len(raw), 3)]
    return [[tuple(px[(r * CELL + y) * width + c * CELL + x] for y in range(CELL) for x in range(CELL))
             for c in range(COLS)] for r in range(ROWS)]


def shape(cell, background):
    """The cell's pixels as 64 bits: 1 where it is not the background."""
    bits = 0
    for p in cell:
        bits = bits << 1 | (p != background)
    return bits


def row_background(row):
    """The color most of the row's pixels have. (Not the color of its empty cells:
    a headline can fill the bar to the window's edge, and the bar's letters have the
    color the window has behind it.)"""
    pixels = Counter()
    for cell in row:
        pixels.update(cell)
    return pixels.most_common(1)[0][0]


def learn(png):
    screen = cells(png)
    # Row 2 holds 10h-1Fh, row 3 20h-2Fh and so on, from the first cell after the
    # window's frame that is not empty, with a space after each character.
    first = next(c for c in range(2, COLS) if len(set(screen[2][c])) == 2)
    lines = []
    for code in range(0x10, 0x100):
        r, c = 1 + code // 16, first + 2 * (code % 16)
        background = screen[r][c + 1][0]  # the space after it
        lines.append(f"{code:02x} {shape(screen[r][c], background):016x}")
    FONT.write_text("\n".join(lines) + "\n")
    print(f"{len(lines)} characters written to {FONT}")


# Characters below 10h cannot be learned from a headline. These are on SKPlus's
# bottom frame: 09h before the outline's number, 07h after it once the outline's
# text has changed.
SEEN_ELSEWHERE = {0x003C664242663C00: 0x09, 0x0000183C3C180000: 0x07}
# The rows of the screen that the outline's window takes; the cursor is in one of them.
WINDOW_ROWS = range(1, 46)


def load_font():
    font = dict(SEEN_ELSEWHERE)
    for line in FONT.read_text().split("\n"):
        if line:
            code, bits = int(line[:2], 16), int(line[3:], 16)
            # Of two characters that look the same, keep the plain one (space, not FFh).
            if bits not in font or (0x20 <= code < 0x7F and not 0x20 <= font[bits] < 0x7F):
                font[bits] = code
    return font


def read_cell(cell, background, font):
    colors = set(cell)
    if len(colors) == 1:
        return " " if cell[0] == background else "█"
    if len(colors) == 2:
        # The row's background first; a box over the window has a background of its own.
        tries = sorted(colors, key=lambda c: (c != background, c))
        for bg in tries:
            code = font.get(shape(cell, bg))
            if code is not None:
                return char_of(code)
    return "?"


def read(pngs):
    font = load_font()
    shots = [cells(p) for p in pngs]
    screen = shots[0]
    cursor = []
    for r in range(ROWS):
        background = row_background(screen[r])
        for c in range(COLS):
            seen = {shot[r][c] for shot in shots}
            # The blinking cursor: the cell without it has the fewest lit pixels.
            # (A cell that changed on the frame is the clock.)
            if len(seen) > 1 and r in WINDOW_ROWS:
                cursor.append((r, c))
                screen[r][c] = min(seen, key=lambda cell: sum(p != background for p in cell))
    for r in range(ROWS):
        background = row_background(screen[r])
        # The bar on the cursor's headline starts at its mark; the cells before it
        # are empty, in the window's color.
        start = next((c for c in range(1, COLS) if len(set(screen[r][c])) > 1), COLS)
        print("".join(" " if 0 < c < start else read_cell(screen[r][c], background, font)
                      for c in range(COLS)).rstrip())
    if len(cursor) == 1:
        print(f"cursor: row {cursor[0][0]} col {cursor[0][1]}")
    else:
        print("cursor: not seen" if not cursor else f"cursor: unclear, {len(cursor)} cells changed")
    main = Counter(row_background(row) for row in screen).most_common(1)[0][0]
    for r in range(ROWS):
        background = row_background(screen[r])
        if background != main:
            print(f"background: row {r} {background:06x}")


if len(sys.argv) == 3 and sys.argv[1] == "learn":
    learn(sys.argv[2])
elif len(sys.argv) >= 3 and sys.argv[1] == "read":
    read(sys.argv[2:])
else:
    sys.exit(__doc__)
