#!/usr/bin/env python3
"""Write the test outlines behind the "Run" table of about_skplus/otl_file_format.md
to target/skplus/in/, and print how to run each through tools/skplus-run.sh. Then
the same for the recorded cases under testdata/cases/ (tools/skplus-record.sh);
`tools/skplus-cases.py | grep skplus-record | sh` records them all again.

They are packed here by hand rather than by otl's writer because several are
deliberately not what a writer should produce: deltas of +3 and +2, records in
the first section, a text ended by 05h.
"""
from pathlib import Path

OPEN, CLOSED = 0xFFFF, 0xFFFE
NOTE, NOINDENT, CURSOR, MARKED = 0x80, 0x40, 0x20, 0x04  # the sibling bit is left to SKPlus


def pack_text(chars):
    out = bytearray()
    foldable = False  # the last byte is a plain character that can carry a space
    for c in chars:
        if c == 0x20 and foldable:
            out[-1] |= 0x80  # the space rides in its high bit
            foldable = False
        elif c < 0x10 or c >= 0x7F:
            out += bytes([0x80, c])  # escaped: the next byte as it stands
            foldable = False
        else:
            out.append(c)
            foldable = True
    return bytes(out)


def rec(text, delta, attr=0, word=OPEN, term=0xFF, note=None):
    if note is not None:
        attr |= NOTE
    out = pack_text(text) + bytes([term, attr]) + word.to_bytes(2, "little") + delta.to_bytes(2, "little", signed=True)
    if note is not None:
        out += len(note).to_bytes(2, "little") + note
    return out


def outline(*records, first_section=b""):
    return b"\x1a\x93" + first_section + b"\x1a" + rec(b"", -1) + b"".join(records) + b"\x1a"


# name: (the file, [(name of the run, keys, what to expect)])
CASES = {
    # Every part of the format. What SKPlus saves from it, with the sibling bits it
    # adds, is testdata/skplus_features.OTL.
    "features": (outline(
        rec(b"alpha one", 1, CURSOR, word=0xFFFD),
        rec(b"kid a flag40", 1, NOINDENT),
        rec(b"kid b term05", 0, term=0x05),
        rec(b"beta closed", -1, word=CLOSED),
        rec(b"hidden 1", 1),
        rec(b"hidden 2 marked", 0, MARKED),
        rec(b"box \xc4\xc4\xb3\xda\xbf end", -1),
        rec(b"  lead and  double   triple", 0),
        rec(b"noted", 0, note=b"line1\r\nline2"),
        rec(b"gamma marked", 0, MARKED),
    ), [("features", "c-k h f2 sleep:1", "marks shown first, so kept: the result is the fixture")]),
    "plain": (outline(
        rec(b"alpha one", 1, CURSOR),
        rec(b"kid a", 1),
        rec(b"kid b", 0),
        rec(b"beta", -1),
    ), [("mark-line", "c-k l f2 sleep:1", "marks the headline and the two under it"),
        ("mark-range", "f7 down down f8 f2 sleep:1", "marks the three headlines spanned"),
        ("insert-tab", "down c-i f2 sleep:1", "leading spaces; bit 40h not set")]),
    "deltas": (outline(
        rec(b"A", 1, CURSOR),
        rec(b"B plus3", 3),
        rec(b"C", 0),
        rec(b"D plus2", 2),
        rec(b"E after", -2),
    ), [("deltas", "f2 sleep:1", "B is a child, saved as +1; D and E are gone")]),
    "first-section": (outline(
        rec(b"real one", 1, CURSOR),
        rec(b"real two", 0),
        first_section=rec(b"", -1) + rec(b"ghost in the first section", 1),
    ), [("first-section", "f2 sleep:1", "the ghost never shows and is not saved")]),
    "open-close": (outline(
        rec(b"A top", 1, CURSOR),
        rec(b"B mid", 1),
        rec(b"C deep", 1),
        rec(b"D deepest", 1),
        rec(b"B2 mid leaf", -2),
        rec(b"E closed leaf", -1, word=CLOSED),
        rec(b"F open leaf", 0),
    ), [("open-one", "c-kp- kp+ f2 sleep:1", "close all, open one level: B and B2 closed"),
        ("open-two", "c-kp- kp+ kp+ f2 sleep:1", "and another: C closed"),
        ("close-one", "kp- f2 sleep:1", "close one level: only C closed")]),
    # The characters 10h to FFh, for tools/skplus-screen.py learn: after a first headline
    # that takes the cursor's bar, 15 headlines of 16 characters with a space between
    # them. (SKPlus does not show 00h-0Fh in a headline as the characters they are.)
    "font": (outline(
        rec(b"top", 1, CURSOR),
        *[rec(b" ".join(bytes([r * 16 + i]) for i in range(16)), 0) for r in range(1, 16)],
    ), []),
}

# Outlines for the recorded cases.
# Six words of nine letters: 59 characters, six short of the Notepad's margin.
PARA = b" ".join(bytes([c]) * 9 for c in b"abcdef")

OUTLINES = {
    # 100 headlines on one level: more than the 45 rows of SKPlus's window.
    "tall": outline(*[rec(b"line %03d" % n, 1 if n == 1 else 0, CURSOR if n == 1 else 0) for n in range(1, 101)]),
    # The cursor's bit on a headline that is not the first, and on one that is hidden.
    "cursor-late": outline(
        rec(b"A top", 1),
        rec(b"B mid", 1),
        rec(b"C deep", 1),
        rec(b"B2 mid leaf", -1, CURSOR),
        rec(b"E last", -1),
    ),
    "cursor-hidden": outline(
        rec(b"A top", 1),
        rec(b"B mid", 1, word=CLOSED),
        rec(b"C deep", 1, CURSOR),
        rec(b"E last", -2),
    ),
    # Everything closed, four levels deep, with a second top-level tree after it.
    "all-closed": outline(
        rec(b"A top", 1, CURSOR, word=CLOSED),
        rec(b"B mid", 1, word=CLOSED),
        rec(b"C deep", 1, word=CLOSED),
        rec(b"D deepest", 1, word=CLOSED),
        rec(b"B2 mid leaf", -2, word=CLOSED),
        rec(b"E top", -1, word=CLOSED),
        rec(b"F under E", 1, word=CLOSED),
    ),
    # Two levels of 30 headlines each under one top headline, so that opening
    # and closing changes what fits in the window.
    "wide": outline(
        rec(b"top", 1, CURSOR),
        *[r for n in range(1, 31) for r in (rec(b"mid %02d" % n, 1 if n == 1 else -1), rec(b"leaf %02d a" % n, 1), rec(b"leaf %02d b" % n, 0))],
        rec(b"last top", -2),
    ),
    # Branches that show to different depths: P to its second level, Q closed.
    "mixed": outline(
        rec(b"A top", 1, CURSOR),
        rec(b"P open", 1),
        rec(b"P1 leaf", 1),
        rec(b"P2 closed", 0, word=CLOSED),
        rec(b"P2a under P2", 1),
        rec(b"Q closed", -2, word=CLOSED),
        rec(b"Q1 open", 1),
        rec(b"Q1a under Q1", 1),
        rec(b"Z top", -3),
    ),
    # As "mixed", with the closed branch first.
    "mixed-rev": outline(
        rec(b"A top", 1, CURSOR),
        rec(b"Q closed", 1, word=CLOSED),
        rec(b"Q1 open", 1),
        rec(b"P open", -1),
        rec(b"P1 leaf", 1),
        rec(b"P2 closed", 0, word=CLOSED),
        rec(b"P2a under P2", 1),
        rec(b"Z top", -3),
    ),
    # P shows to its third level; Q is closed over open headlines four levels deep.
    "mixed-deep": outline(
        rec(b"A top", 1, CURSOR),
        rec(b"P open", 1),
        rec(b"P1 open", 1),
        rec(b"P1a leaf", 1),
        rec(b"Q closed", -2, word=CLOSED),
        rec(b"Q1 open", 1),
        rec(b"Q1a open", 1),
        rec(b"Q1a1 leaf", 1),
        rec(b"Z top", -4),
    ),
    # Exactly as many headlines as SKPlus's window has rows, and one more.
    "fit45": outline(*[rec(b"line %03d" % n, 1 if n == 1 else 0, CURSOR if n == 1 else 0) for n in range(1, 46)]),
    "fit46": outline(*[rec(b"line %03d" % n, 1 if n == 1 else 0, CURSOR if n == 1 else 0) for n in range(1, 47)]),
    # Notes on a leaf, on a closed headline and on open ones.
    "notes": outline(
        rec(b"plain", 1, CURSOR),
        rec(b"noted leaf", 0, note=b"a note"),
        rec(b"noted and closed", 0, word=CLOSED, note=b"a note"),
        rec(b"kid", 1),
        rec(b"noted and open", -1, note=b"a note"),
        rec(b"noted kid", 1, note=b"a note"),
    ),
    # A headline wider than the window, on the third level.
    "long": outline(
        rec(b"top one", 1, CURSOR),
        rec(b"second level", 1),
        rec(b"long headline " + b" ".join(b"word%02d" % n for n in range(1, 31)), 1),
        rec(b"after the long one", 0),
        rec(b"top two", -2),
    ),
    # Headlines with bit 40h, which start at the left edge whatever their level.
    "no-indent": outline(
        rec(b"alpha one", 1, CURSOR),
        rec(b"kid at the edge", 1, NOINDENT),
        rec(b"kid indented", 0),
        rec(b"deep at the edge", 1, NOINDENT),
        rec(b"deep indented", 0),
        rec(b"beta", -2),
    ),
    # No headline at all.
    "empty": outline(),
    # One headline.
    "one": outline(rec(b"only", 1, CURSOR)),
    # For the commands that change the outline's shape. Headlines of three levels:
    # leaves next to each other (C and C2, D and D2, I and J), ones with something
    # under them (A, B, E, J), and a closed one that hides a headline (F).
    "shape": outline(
        rec(b"A top", 1, CURSOR),
        rec(b"B kid", 1),
        rec(b"C deep", 1),
        rec(b"C2 deep", 0),
        rec(b"D kid", -1),
        rec(b"D2 kid", 0),
        rec(b"E top", -1),
        rec(b"E2 kid", 1),
        rec(b"F shut", 0, word=CLOSED),
        rec(b"G hid", 1),
        rec(b"H kid", -1),
        rec(b"I top", -1),
        rec(b"J top", 0),
        rec(b"K kid", 1),
    ),
    # For moving and editing inside a headline: the handbook's word separators,
    # and headlines of different lengths on different levels.
    "edit": outline(
        rec(b"alpha beta, gamma (delta) [x] a+b-c/d$e f<g>h;i_j*k", 1, CURSOR),
        rec(b"short", 1),
        rec(b"a much longer line here for columns", 1),
        rec(b"mid two", -1),
        rec(b"last", -1),
    ),
    # Every printable character that might part two words, each between two letters;
    # then a digit inside a word and at the start of one.
    "seps": outline(
        rec(b"a.b:c!d?e'f\"g#h%i&j=k@l\\m^n`o{p|q}r~s t1u 2v", 1, CURSOR),
        rec(b"second", 0),
    ),
    # Runs of spaces between words.
    "spaces": outline(
        rec(b"one  two   three four", 1, CURSOR),
        rec(b"second", 0),
    ),
    # A headline that ends in spaces, as SKPlus itself never writes one.
    "trail": outline(
        rec(b"padded   ", 1, CURSOR),
        rec(b"second", 0),
    ),
    # Joins at the most a headline holds: 250 characters and 4, 5 or 6 more.
    "limit-join": outline(
        rec(b"x" * 250, 1, CURSOR),
        rec(b"abcd", 0),
        rec(b"y" * 250, 0),
        rec(b"abcde", 0),
        rec(b"z" * 250, 0),
        rec(b"abcdef", 0),
    ),
    # Joined, these make 248, 250, 251, 252 and 253 characters.
    "limit-join-less": outline(
        rec(b"v" * 240, 1, CURSOR),
        rec(b"12345678", 0),
        rec(b"w" * 240, 0),
        rec(b"1234567890", 0),
        rec(b"x" * 240, 0),
        rec(b"12345678901", 0),
        rec(b"y" * 240, 0),
        rec(b"123456789012", 0),
        rec(b"z" * 240, 0),
        rec(b"1234567890123", 0),
    ),
    "notes-flat": outline(
        rec(b"one", 1, CURSOR, note=b"note 1"),
        rec(b"two", 0, note=b"note 2"),
        rec(b"three", 0),
    ),
    # Characters above 7Fh between letters: accented letters, a Greek one, a
    # fraction, a block and a degree sign. (Not FEh: SKPlus's screen then shows
    # other characters after it than the headline has.)
    "high": outline(
        rec(b"a\x82b\x90c\xe1d\xabe\xdbf\xf8g x", 1, CURSOR),
        rec(b"second", 0),
    ),
    # Headlines at and near the 254 characters a headline can hold.
    "limit": outline(
        rec(b"x" * 252, 1, CURSOR),
        rec(b"y" * 254, 0),
        rec(b"after", 0),
    ),
    # Notes of a few lines: one indented, one empty, lines of different lengths.
    # Headlines with and without a note, one of them hidden.
    "note-lines": outline(
        rec(b"first", 1, note=b"alpha beta gamma\r\n  indented line here\r\n\r\nfourth line, with more words in it\r\nend"),
        rec(b"second", 0),
        rec(b"third", 0, note=b"a note"),
        rec(b"fourth", 0),
        rec(b"kid", 1, note=b"kid note"),
        rec(b"fifth closed", -1, word=CLOSED),
        rec(b"hidden", 1, note=b"hidden note"),
        rec(b"last", -1, note=b"last note"),
    ),
    # Paragraphs for the margin: a line of 59 characters followed by a line of the
    # same paragraph, by an empty line, by an indented line, and by a line that is
    # nearly full itself.
    "note-para": outline(
        rec(b"flow", 1, note=PARA + b"\r\nsecond line of the paragraph\r\nthird line"),
        rec(b"blank", 0, note=PARA + b"\r\n\r\nafter the blank line"),
        rec(b"indent", 0, note=PARA + b"\r\n  an indented line\r\nafter it"),
        rec(b"full", 0, note=PARA + b"\r\n" + PARA + b"\r\nthird line"),
        rec(b"only", 0, note=PARA),
    ),
    # More paragraphs for the margin: several spaces between words, spaces at a
    # line's end, a line of spaces only, an indented first line, three full lines,
    # and a line longer than any the Notepad makes.
    "note-flow": outline(
        rec(b"spaces", 1, note=PARA + b"\r\nsecond  line   of it\r\nthird"),
        rec(b"trail", 0, note=PARA + b"\r\nsecond line   \r\nthird"),
        rec(b"blanks", 0, note=PARA + b"\r\n   \r\nthird"),
        rec(b"ind", 0, note=b"  " + PARA + b"\r\nsecond line of the paragraph is long enough to wrap again, yes\r\nthird line"),
        rec(b"three", 0, note=PARA + b"\r\n" + PARA + b"\r\n" + PARA + b"\r\nthird line"),
        rec(b"long", 0, note=b"y" * 300 + b"\r\nend"),
    ),
    # Headlines with and without a note, the first and the last without.
    "note-ends": outline(
        rec(b"a", 1),
        rec(b"b", 0, note=b"note of b"),
        rec(b"c", 0),
        rec(b"d", 0, note=b"note of d"),
        rec(b"e", 0),
    ),
    # A first word longer than the margin, a long indented line, and lines that
    # end in spaces.
    "note-odd": outline(
        rec(b"longword", 1, note=b"x" * 70 + b" tail words here\r\nsecond line"),
        rec(b"deep", 0, note=b"    " + b" ".join(b"word%02d" % n for n in range(1, 15)) + b"\r\nafter"),
        rec(b"trailing", 0, note=b"first line   \r\nsecond line   \r\nthird"),
    ),
    # Lines around the longest the Notepad takes.
    "note-limit": outline(
        *[rec(b"L%d" % n, 1 if i == 0 else 0, note=b"y" * n + b"\r\nend") for i, n in enumerate((200, 248, 250, 254, 255, 256))]
    ),
    # A line of 249 characters, and a note of 300 lines of 30 characters (32 bytes each).
    "note-limit2": outline(
        rec(b"L249", 1, note=b"y" * 249 + b"\r\nend"),
        rec(b"N300", 0, note=b"\r\n".join(b"line %04d " % k + b"z" * 20 for k in range(1, 301))),
    ),
    # Large notes.
    "note-big": outline(
        *[rec(b"B%d" % n, 1 if i == 0 else 0,
              note=b"\r\n".join(b"line %04d " % k + b"z" * 52 for k in range(1, n // 64 + 1)))
          for i, n in enumerate((5000, 20000, 60000))]
    ),
    # A note of more lines than its window has rows (8), and one with a line wider
    # than the window (48 columns) and than the margin (65).
    "note-long": outline(
        rec(b"tall", 1, note=b"\r\n".join(b"line %02d" % n for n in range(1, 21))),
        rec(b"wide", 0, note=b"short\r\n" + b" ".join(b"word%02d" % n for n in range(1, 15)) + b"\r\nafter"),
    ),
}

# case: (outline, keys). The outline is one of OUTLINES or of CASES.
def down(n):
    """Keys to the n-th headline below the first. In "shape" the rows are
    A B C C2 D D2 E E2 F H I J K (G is hidden under F)."""
    return " ".join(["down"] * n)


def rep(key, n):
    return " ".join([key] * n)


# Typing the six words of PARA and one more, `last`: 59 characters, a space, `last`.
def para(last=""):
    typed = " space ".join("text:" + chr(c) * 9 for c in b"abcdef")
    return typed + (f" space text:{last}" if last else "")


RECORDED = {
    # after a load
    "load-cursor-bit": ("cursor-late", ""),
    "load-cursor-bit-hidden": ("cursor-hidden", ""),
    # up and down
    "move-down-up": ("open-close", "down down down up"),
    "move-up-at-top": ("open-close", "up"),
    "move-down-at-end": ("open-close", "down down down down down down down down"),
    "move-wordstar-keys": ("open-close", "c-x c-x c-x c-e"),
    "move-skips-hidden": ("open-close", "c-kp- kp+ down down down"),
    # the window follows the cursor
    "scroll-down-44": ("tall", " ".join(["down"] * 44)),
    "scroll-down-45": ("tall", " ".join(["down"] * 45)),
    "scroll-down-46": ("tall", " ".join(["down"] * 46)),
    "scroll-down-60-up-17": ("tall", " ".join(["down"] * 60 + ["up"] * 17)),
    "scroll-down-60-up-59": ("tall", " ".join(["down"] * 60 + ["up"] * 59)),
    "scroll-down-98": ("tall", " ".join(["down"] * 98)),
    "scroll-down-99": ("tall", " ".join(["down"] * 99)),
    "scroll-end-up-44": ("tall", " ".join(["c-pgdn"] + ["up"] * 44)),
    "scroll-end-up-45": ("tall", " ".join(["c-pgdn"] + ["up"] * 45)),
    "fit-page-down": ("fit45", "pgdn"),
    "fit-page-down-up": ("fit45", "pgdn up"),
    "fit-page-down-up-down": ("fit45", "pgdn up down"),
    "fit-file-end": ("fit45", "c-pgdn"),
    "fit-down-43": ("fit45", " ".join(["down"] * 43)),
    "fit-down-44": ("fit45", " ".join(["down"] * 44)),
    "fit46-page-down": ("fit46", "pgdn"),
    "fit46-page-down-down": ("fit46", "pgdn down"),
    "fit46-file-end": ("fit46", "c-pgdn"),
    # the cursor keeps its column where the text allows
    "col-end-up-4": ("open-close", "c-pgdn up up up up"),
    "col-end-up-6": ("open-close", "c-pgdn up up up up up up"),
    "col-end-up-6-down-6": ("open-close", " ".join(["c-pgdn"] + ["up"] * 6 + ["down"] * 6)),
    "col-long-to-short": ("edit", "down down end up"),
    "col-long-to-short-twice": ("edit", "down down end up up"),
    "col-long-to-short-and-back": ("edit", "down down end up down"),
    "col-long-to-short-down": ("edit", "down down end down down"),
    "col-past-end-type": ("edit", "down down end up text:Z"),
    "col-past-end-delete": ("edit", "down down end up del"),
    "col-past-end-delete-before": ("edit", "down down end up bksp"),
    "col-past-end-left": ("edit", "down down end up left"),
    "col-past-end-right": ("edit", "down down end up right"),
    "col-past-end-word-prev": ("edit", "down down end up c-a"),
    "col-past-end-delete-word": ("edit", "down down end up c-t"),
    "col-past-end-overwrite": ("edit", "down down end up ins text:Z"),
    # a character at a time
    "char-right": ("edit", "right right right"),
    "char-right-left": ("edit", "right right right left"),
    "char-left-at-start": ("edit", "down left"),
    "char-left-at-file-start": ("edit", "left"),
    "char-right-past-end": ("edit", "down right right right right right right right"),
    "char-wordstar-keys": ("edit", "c-d c-d c-d c-s"),
    # the ends of a headline
    "line-end": ("edit", "end"),
    "line-end-home": ("edit", "end home"),
    "line-wordstar-keys": ("edit", "c-q d"),
    "line-wordstar-keys-back": ("edit", "c-q d c-q s"),
    # a word at a time
    "word-next-1": ("edit", "c-f"),
    "word-next-2": ("edit", "c-f c-f"),
    "word-next-3": ("edit", "c-f c-f c-f"),
    "word-next-4": ("edit", "c-f c-f c-f c-f"),
    "word-next-6": ("edit", " ".join(["c-f"] * 6)),
    "word-next-8": ("edit", " ".join(["c-f"] * 8)),
    "word-next-11": ("edit", " ".join(["c-f"] * 11)),
    "word-next-14": ("edit", " ".join(["c-f"] * 14)),
    "word-next-17": ("edit", " ".join(["c-f"] * 17)),
    "word-next-20": ("edit", " ".join(["c-f"] * 20)),
    "word-next-at-end": ("edit", "down end c-f"),
    "word-prev-1": ("edit", "end c-a"),
    "word-prev-2": ("edit", "end c-a c-a"),
    "word-prev-3": ("edit", "end c-a c-a c-a"),
    "word-prev-5": ("edit", " ".join(["end"] + ["c-a"] * 5)),
    "word-prev-8": ("edit", " ".join(["end"] + ["c-a"] * 8)),
    "word-prev-11": ("edit", " ".join(["end"] + ["c-a"] * 11)),
    "word-prev-14": ("edit", " ".join(["end"] + ["c-a"] * 14)),
    "word-prev-18": ("edit", " ".join(["end"] + ["c-a"] * 18)),
    "word-prev-at-start": ("edit", "down c-a"),
    "word-prev-mid-word": ("edit", "right right right c-a"),
    # which characters part words: in overwrite mode an X goes on each stop
    "seps-word-next": ("seps", "ins " + " ".join(["c-f", "text:X"] * 24)),
    "seps-word-prev": ("seps", "ins end " + " ".join(["c-a", "text:X", "left"] * 24)),
    "spaces-word-next": ("spaces", "ins " + " ".join(["c-f", "text:X"] * 4)),
    "spaces-word-prev": ("spaces", "ins end " + " ".join(["c-a", "text:X", "left"] * 4)),
    "high-word-next": ("high", "ins " + " ".join(["c-f", "text:X"] * 8)),
    "high-delete-word": ("high", "c-t c-t"),
    # spaces at the end of a headline
    "trail-type": ("edit", "down end space space"),
    "trail-type-home-end": ("edit", "down end space space home end"),
    "trail-type-leave-and-back": ("edit", "down end space space down up end"),
    "trail-delete-rest": ("edit", "right right right right right right c-q y"),
    "trail-delete-rest-home-end": ("edit", "right right right right right right c-q y home end"),
    "trail-load": ("trail", ""),
    "trail-load-end": ("trail", "end"),
    "trail-load-down-up-end": ("trail", "down up end"),
    # as far right as the cursor goes
    "char-right-300-left-type": ("edit", " ".join(["down"] + ["right"] * 300 + ["left", "text:Z"])),
    "char-right-300": ("edit", " ".join(["down"] + ["right"] * 300)),
    "char-right-260-type": ("edit", " ".join(["down"] + ["right"] * 260 + ["text:Z"])),
    # a headline wider than the window
    "wide-type-at-end": ("long", "down down end text:abc"),
    "wide-end-file-start": ("long", "down down end c-pgup"),
    "wide-end-up-home": ("long", "down down end up home"),
    "wide-end-up-left": ("long", "down down end up left"),
    "wide-end": ("long", "down down end"),
    "wide-end-home": ("long", "down down end home"),
    "wide-right-70": ("long", " ".join(["down", "down"] + ["right"] * 70)),
    "wide-right-71": ("long", " ".join(["down", "down"] + ["right"] * 71)),
    "wide-right-72": ("long", " ".join(["down", "down"] + ["right"] * 72)),
    "wide-right-90": ("long", " ".join(["down", "down"] + ["right"] * 90)),
    "wide-end-left-60": ("long", " ".join(["down", "down", "end"] + ["left"] * 60)),
    "wide-end-left-100": ("long", " ".join(["down", "down", "end"] + ["left"] * 100)),
    "wide-end-up": ("long", "down down end up"),
    "wide-end-down": ("long", "down down end down"),
    "wide-word-next-12": ("long", " ".join(["down", "down"] + ["c-f"] * 12)),
    # typing
    "type-insert": ("edit", "right right text:XY"),
    "type-at-end": ("edit", "down end text:XY"),
    "type-spaces": ("edit", "down space space text:a space space text:b"),
    "type-overwrite": ("edit", "ins right right text:XY"),
    "type-overwrite-at-end": ("edit", "down ins end left text:XYZ"),
    "type-insert-again": ("edit", "ins ins right text:X"),
    "type-wordstar-toggle": ("edit", "c-v right text:XY"),
    "type-then-move": ("edit", "down text:XY down up"),
    "type-limit-append": ("limit", "end text:abcdef"),
    "type-limit-insert": ("limit", "text:abcdef"),
    "type-limit-full-insert": ("limit", "down text:abc"),
    "type-limit-full-overwrite": ("limit", "down ins text:abc"),
    "tab-at-start": ("edit", "down c-i"),
    "tab-mid": ("edit", "down right right right c-i"),
    "tab-twice": ("edit", "down right c-i c-i"),
    "tab-overwrite": ("edit", "ins right c-i"),
    # deleting inside a headline
    "delete-char": ("edit", "right del"),
    "delete-char-wordstar": ("edit", "right c-g"),
    "delete-before": ("edit", "right right bksp"),
    "delete-before-wordstar": ("edit", "right right c-h"),
    "delete-word": ("edit", "c-t"),
    "delete-word-twice": ("edit", "c-t c-t"),
    "delete-word-thrice": ("edit", "c-t c-t c-t"),
    "delete-word-mid": ("edit", "right right c-t"),
    "delete-word-6": ("edit", " ".join(["c-t"] * 6)),
    "delete-word-10": ("edit", " ".join(["c-t"] * 10)),
    "delete-word-14": ("edit", " ".join(["c-t"] * 14)),
    "delete-word-at-end": ("edit", "down end c-t"),
    "col-past-end-word-next": ("edit", "down down end up c-f"),
    "col-past-end-delete-rest": ("edit", "down down end up c-q y"),
    "delete-before-at-start": ("edit", "down bksp"),
    "delete-before-at-file-start": ("edit", "bksp"),
    "delete-char-at-end": ("edit", "end del"),
    "tab-at-end": ("edit", "down end c-i"),
    "tab-overwrite-past-end": ("edit", "down ins c-i c-i"),
    "delete-word-on-space": ("edit", "right right right right right c-t"),
    "spaces-delete-word": ("spaces", "c-t"),
    "spaces-delete-word-on-space": ("spaces", "right right right c-t"),
    "spaces-delete-word-on-space-2": ("spaces", "right right right right c-t"),
    "spaces-delete-word-mid-run": ("spaces", "c-f c-f left left c-t"),
    "seps-delete-word-3": ("seps", "c-t c-t c-t"),
    "seps-delete-word-6": ("seps", " ".join(["c-t"] * 6)),
    "seps-delete-word-9": ("seps", " ".join(["c-t"] * 9)),
    "seps-delete-word-13": ("seps", " ".join(["c-t"] * 13)),
    "seps-delete-word-17": ("seps", " ".join(["c-t"] * 17)),
    "seps-delete-word-21": ("seps", " ".join(["c-t"] * 21)),
    "delete-rest": ("edit", "right right right c-q y"),
    "delete-rest-at-start": ("edit", "down c-q y"),
    "undo-headline": ("edit", "text:abc c-t c-q l"),
    "undo-headline-after-leaving": ("edit", "text:abc down up c-q l"),
    "undo-headline-twice": ("edit", "text:abc c-q l c-q l"),
    "undo-nothing": ("edit", "c-q l"),
    "undo-overwrite": ("edit", "ins text:abc c-q l"),
    "undo-after-delete-char": ("edit", "text:abc del c-q l"),
    "undo-after-delete-before": ("edit", "text:abc bksp c-q l"),
    "undo-after-delete-rest": ("edit", "text:abc c-q y c-q l"),
    "undo-after-delete-word-typing": ("edit", "c-t text:abc c-q l"),
    "undo-after-delete-word-twice": ("edit", "c-t c-t c-q l"),
    "undo-after-tab": ("edit", "text:abc c-i c-q l"),
    "undo-after-moving-in-line": ("edit", "text:abc left left c-q l"),
    "undo-after-word-move": ("edit", "text:abc c-f c-q l"),
    "undo-after-close": ("edit", "text:abc kp- c-q l"),
    "undo-typing-after-move": ("edit", "text:abc right text:de c-q l"),
    "undo-after-home": ("edit", "text:abc home c-q l"),
    "undo-after-end": ("edit", "text:abc end c-q l"),
    "undo-after-word-prev": ("edit", "text:abc c-a c-q l"),
    "undo-after-insert-toggle": ("edit", "text:abc ins c-q l"),
    "undo-after-wordstar-left": ("edit", "text:abc c-s c-q l"),
    "undo-after-wordstar-delete": ("edit", "text:abc c-g c-q l"),
    "undo-after-save": ("edit", "text:abc f2 sleep:1 c-q l"),
    "undo-after-wordstar-right": ("edit", "text:abc c-d c-q l"),
    "undo-after-wordstar-toggle": ("edit", "text:abc c-v c-q l"),
    "undo-after-wordstar-home": ("edit", "text:abc c-q s c-q l"),
    "undo-after-wordstar-end": ("edit", "text:abc c-q d c-q l"),
    "undo-after-open": ("edit", "text:abc kp+ c-q l"),
    # the mark on the frame's bottom line that says the outline changed
    "changed-mark-after-save": ("edit", "text:a f2 sleep:1"),
    "changed-mark-after-undo": ("edit", "text:a c-q l"),
    # an outline without headlines
    "empty-type": ("empty", "text:ab"),
    # a new outline: SKPlus is started with no file ("new" in place of an outline)
    "new-outline": ("new", ""),
    "new-outline-type": ("new", "text:ab enter text:cd"),
    "new-outline-delete": ("new", "text:ab c-y"),
    # Insert Headline Current Level
    "enter-at-end": ("shape", "end enter"),
    "enter-at-end-type": ("shape", "end enter text:new"),
    "enter-at-start": ("shape", "enter"),
    "enter-mid": ("shape", "right right enter"),
    "enter-mid-type": ("shape", "right right enter text:new"),
    "enter-leaf-end": ("shape", down(3) + " end enter text:new"),
    "enter-leaf-mid": ("shape", down(2) + " right right enter"),
    "enter-closed": ("shape", down(8) + " end enter text:new"),
    "enter-closed-mid": ("shape", down(8) + " right right enter"),
    "enter-last": ("shape", down(12) + " end enter text:new"),
    "enter-leaf-start": ("shape", down(2) + " enter"),
    "enter-leaf-end-plain": ("shape", down(2) + " end enter"),
    "enter-closed-start": ("shape", down(8) + " enter"),
    "enter-closed-end-plain": ("shape", down(8) + " end enter"),
    "enter-closed-leaf-mid": ("shape", down(2) + " c-kp- right right enter"),
    "enter-closed-leaf-end": ("shape", down(2) + " c-kp- end enter"),
    "enter-kids-inner-mid": ("shape", down(1) + " right right enter"),
    "enter-overwrite": ("shape", "ins end enter text:new"),
    "enter-overwrite-mid": ("shape", "ins right right enter"),
    "enter-past-end": ("shape", "end right right right enter text:new"),
    "enter-twice": ("shape", "end enter enter text:new"),
    "enter-wordstar": ("shape", "end c-m text:new"),
    "enter-keypad": ("shape", "end kpenter text:new"),
    "enter-undo": ("shape", "end enter text:new c-q l"),
    "enter-mid-undo": ("shape", "right right enter c-q l"),
    "enter-mid-up-undo": ("shape", "right right enter up c-q l"),
    "enter-empty": ("empty", "enter"),
    "enter-empty-type": ("empty", "enter text:first"),
    "enter-empty-twice-type": ("empty", "enter text:a enter text:b"),
    "enter-noted": ("notes", "down right right enter"),
    "enter-before-space": ("shape", "right enter"),
    "enter-no-indent": ("no-indent", "down end enter text:new"),
    "enter-at-bottom-row": ("tall", down(43) + " end enter"),
    # Insert Headline Deeper Level
    "deeper-at-end": ("shape", "end a-enter text:new"),
    "deeper-mid": ("shape", "right right a-enter"),
    "deeper-leaf": ("shape", down(2) + " end a-enter text:new"),
    "deeper-closed": ("shape", down(8) + " end a-enter text:new"),
    "deeper-last": ("shape", down(12) + " end a-enter text:new"),
    "deeper-twice": ("shape", down(2) + " end a-enter a-enter text:new"),
    "deeper-empty": ("empty", "a-enter text:first"),
    "deeper-no-indent": ("no-indent", "down end a-enter text:new"),
    # bksp at the start of a headline
    "join-before": ("shape", down(3) + " bksp"),
    "join-before-type": ("shape", down(3) + " bksp text:~"),
    "join-before-deeper-prev": ("shape", down(4) + " home bksp"),
    "join-before-shallower-prev": ("shape", down(2) + " bksp"),
    "join-before-prev-closed": ("shape", down(9) + " home bksp"),
    "join-before-current-closed": ("shape", down(8) + " home bksp"),
    "join-before-current-kids": ("shape", down(11) + " home bksp"),
    "join-before-undo": ("shape", down(3) + " bksp c-q l"),
    "join-before-too-long": ("limit", "down down bksp"),
    "join-before-noted": ("notes", "down bksp"),
    "join-before-both-noted": ("notes-flat", "down bksp"),
    "join-before-prev-noted": ("notes-flat", "down down bksp"),
    "join-before-prev-closed-leaf": ("shape", down(2) + " c-kp- down bksp"),
    "join-before-no-indent": ("no-indent", down(2) + " bksp"),
    "join-before-spaces": ("trail", "down bksp"),
    "join-before-252": ("limit-join-less", down(7) + " bksp"),
    "join-before-253": ("limit-join-less", down(9) + " bksp"),
    "join-before-254": ("limit-join", "down bksp"),
    "join-before-255": ("limit-join", down(3) + " bksp"),
    "join-before-256": ("limit-join", down(5) + " bksp"),
    # del and c-t at the end of a headline
    "join-next": ("shape", down(2) + " end c-t"),
    "join-next-type": ("shape", down(2) + " end c-t text:~"),
    "join-next-shallower": ("shape", down(3) + " end c-t"),
    "join-next-closed": ("shape", down(7) + " end c-t"),
    "join-next-kids": ("shape", down(10) + " end c-t"),
    "join-next-current-closed": ("shape", down(8) + " end c-t"),
    "join-next-current-kids": ("shape", "end c-t"),
    "join-next-past-end": ("shape", down(2) + " end right right c-t"),
    "join-next-last": ("shape", down(12) + " end c-t"),
    "join-next-undo": ("shape", down(2) + " end c-t c-q l"),
    "join-next-too-long": ("limit", "end c-t"),
    "join-next-noted": ("notes", "end c-t"),
    "join-next-both-noted": ("notes-flat", "end c-t"),
    "join-next-current-noted": ("notes-flat", "down end c-t"),
    "join-next-spaces": ("trail", "end c-t"),
    "join-next-248": ("limit-join-less", "end c-t"),
    "join-next-250": ("limit-join-less", down(2) + " end c-t"),
    "join-next-251": ("limit-join-less", down(4) + " end c-t"),
    "join-next-252": ("limit-join-less", down(6) + " end c-t"),
    "join-next-253": ("limit-join-less", down(8) + " end c-t"),
    "join-next-254": ("limit-join", "end c-t"),
    "join-next-255": ("limit-join", down(2) + " end c-t"),
    "join-next-256": ("limit-join", down(4) + " end c-t"),
    # del at a headline's end joins nothing, whatever the handbook says
    "no-join-on-del": ("shape", down(2) + " end del"),
    "no-join-on-del-type": ("shape", down(2) + " end del text:~"),
    "no-join-on-del-wordstar": ("shape", down(2) + " end c-g"),
    # Delete Headline
    "delete-headline-leaf": ("shape", down(2) + " c-y"),
    "delete-headline-leaf-type": ("shape", down(2) + " c-y text:~"),
    "delete-headline-last-kid": ("shape", down(3) + " c-y"),
    "delete-headline-kids": ("shape", "c-y"),
    "delete-headline-kids-inner": ("shape", down(1) + " c-y"),
    "delete-headline-closed": ("shape", down(8) + " c-y"),
    "delete-headline-closed-first": ("shape", "c-kp- c-y"),
    "delete-headline-last": ("shape", down(12) + " c-y"),
    "delete-headline-col": ("shape", down(2) + " end c-y"),
    "delete-headline-undo": ("shape", down(2) + " c-y c-q l"),
    "delete-headline-twice": ("shape", down(2) + " c-y c-y"),
    "delete-headline-only": ("one", "c-y"),
    "delete-headline-only-type": ("one", "c-y text:a"),
    "delete-headline-closed-yes": ("shape", down(8) + " c-y y"),
    "delete-headline-closed-no": ("shape", down(8) + " c-y n"),
    "delete-headline-closed-other-key": ("shape", down(8) + " c-y esc y"),
    "delete-headline-closed-ignored-key": ("shape", down(8) + " c-y x y"),
    "delete-headline-closed-first-yes": ("shape", "c-kp- c-y y"),
    "delete-headline-closed-last-yes": ("shape", down(11) + " kp- c-y y"),
    "delete-headline-closed-leaf": ("shape", down(2) + " c-kp- c-y"),
    "delete-headline-last-top": ("tall", "c-pgdn c-y"),
    # a "Cannot ..." box takes the next key, and that key does nothing else
    "box-then-key": ("shape", "c-right down"),
    "box-then-type": ("shape", "c-right text:a"),
    # Headline Demote and Promote
    "demote-leaf": ("shape", down(5) + " c-right"),
    "demote-leaf-tab": ("shape", down(5) + " tab"),
    "demote-first-kid": ("shape", down(1) + " c-right"),
    "demote-first": ("shape", "c-right"),
    "demote-kids": ("shape", down(6) + " c-right"),
    "demote-closed": ("shape", down(8) + " c-right"),
    "demote-under-closed-leaf": ("shape", down(4) + " c-kp- down c-right"),
    "promote-closed-last": ("shape", down(5) + " c-right up kp- c-left"),
    "promote-closed-leaf": ("shape", down(2) + " c-kp- c-left"),
    "demote-under-closed": ("shape", down(9) + " c-right"),
    "demote-twice": ("shape", down(5) + " c-right c-right"),
    "demote-col": ("shape", down(5) + " end c-right text:~"),
    "promote-last-kid": ("shape", down(3) + " c-left"),
    "promote-last-kid-stab": ("shape", down(3) + " s-tab"),
    "promote-first-kid": ("shape", down(2) + " c-left"),
    "promote-top": ("shape", "c-left"),
    "promote-kids": ("shape", down(1) + " c-left"),
    "promote-closed": ("shape", down(8) + " c-left"),
    "promote-twice": ("shape", down(3) + " c-left c-left"),
    "promote-demote": ("shape", down(3) + " c-left c-right"),
    "promote-col": ("shape", down(3) + " end c-left text:~"),
    # Headline Move Up and Down
    "move-down-leaf": ("shape", down(4) + " c-down"),
    "move-down-last-kid": ("shape", down(5) + " c-down"),
    "move-up-leaf": ("shape", down(5) + " c-up"),
    "move-up-first-kid": ("shape", down(1) + " c-up"),
    "move-down-kids": ("shape", "c-down"),
    "move-up-kids": ("shape", down(6) + " c-up"),
    "move-down-kids-leaf": ("shape", down(1) + " c-down"),
    "move-up-over-kids": ("shape", down(4) + " c-up"),
    "move-down-closed": ("shape", down(8) + " c-down"),
    "move-up-closed": ("shape", down(8) + " c-up"),
    "move-down-twice": ("shape", down(6) + " c-down c-down"),
    "move-down-last-top": ("shape", down(11) + " c-down"),
    "move-down-col": ("shape", down(4) + " end c-down text:~"),
    "move-down-at-bottom-row": ("tall", down(43) + " c-down"),
    "move-up-at-top-row": ("tall", "pgdn c-up"),
    # a screen at a time
    "page-down-then-up": ("tall", "pgdn up"),
    "page-down-then-up-twice": ("tall", "pgdn up up"),
    "page-down-short": ("open-close", "pgdn"),
    "page-up-short": ("open-close", "c-pgdn pgup"),
    "page-down-past-end": ("tall", "pgdn pgdn pgdn pgdn"),
    "page-up-past-start": ("tall", "pgdn pgup pgup"),
    "page-down-from-row-20": ("tall", " ".join(["down"] * 20 + ["pgdn"])),
    "page-up-from-row-20": ("tall", " ".join(["pgdn", "pgdn"] + ["up"] * 20 + ["pgup"])),
    "page-down": ("tall", "pgdn"),
    "page-down-twice": ("tall", "pgdn pgdn"),
    "page-down-thrice": ("tall", "pgdn pgdn pgdn"),
    "page-down-from-row-3": ("tall", "down down down pgdn"),
    "page-down-up": ("tall", "pgdn pgdn pgup"),
    "page-up-near-top": ("tall", "down down down down down pgup"),
    "page-up-window-near-top": ("tall", down(47) + " pgup"),
    "page-up-window-less-than-a-page": ("tall", down(60) + " pgup"),
    "page-up-from-end": ("tall", "c-pgdn pgup"),
    "page-wordstar-keys": ("tall", "c-c c-c c-r"),
    # the ends of the file
    "file-end": ("tall", "c-pgdn"),
    "file-end-start": ("tall", "c-pgdn c-pgup"),
    "file-end-wordstar-keys": ("tall", "c-q c"),
    "file-start-wordstar-keys": ("tall", "pgdn pgdn c-q r"),
    "file-end-short": ("open-close", "c-pgdn"),
    "file-end-wordstar-ctrl": ("tall", "c-q c-c"),
    # what shows before a headline's text, and a headline wider than the window
    "show-notes": ("notes", ""),
    "show-note-current": ("notes", "down"),
    "show-note-closed-current": ("notes", "down down"),
    "show-long": ("long", ""),
    "show-long-current": ("long", "down down"),
    "show-no-indent": ("no-indent", "down"),
    "show-no-indent-deep": ("no-indent", "down down down"),
    "show-no-indent-closed": ("no-indent", "down down kp- down"),
    "show-empty": ("empty", ""),
    "show-empty-keys": ("empty", "down up pgdn c-pgdn kp+ c-kp-"),
    # open and close
    "view-open-one-level": ("open-close", "c-kp- kp+"),
    "view-open-two-levels": ("open-close", "c-kp- kp+ kp+"),
    "view-open-three-levels": ("open-close", "c-kp- kp+ kp+ kp+"),
    "view-open-four-levels": ("open-close", "c-kp- kp+ kp+ kp+ kp+"),
    "view-close-one-level": ("open-close", "kp-"),
    "view-close-two-levels": ("open-close", "kp- kp-"),
    "view-close-three-levels": ("open-close", "kp- kp- kp-"),
    "view-close-four-levels": ("open-close", "kp- kp- kp- kp-"),
    "view-close-all": ("open-close", "c-kp-"),
    "view-close-all-open-all": ("open-close", "c-kp- c-kp+"),
    "view-open-all-closed": ("all-closed", "c-kp+"),
    "view-open-one-closed": ("all-closed", "kp+"),
    "view-open-two-closed": ("all-closed", "kp+ kp+"),
    "view-open-inner": ("all-closed", "kp+ down kp+"),
    "view-open-inner-all": ("all-closed", "kp+ down c-kp+"),
    "view-close-inner": ("open-close", "down kp-"),
    "view-close-inner-all": ("open-close", "down c-kp-"),
    "view-open-leaf": ("open-close", "c-pgdn up kp+"),
    "view-close-leaf": ("open-close", "c-pgdn kp-"),
    "view-open-all-leaf": ("open-close", "c-pgdn up c-kp+"),
    "view-close-all-leaf": ("open-close", "c-pgdn c-kp-"),
    "view-open-mixed": ("mixed", "kp+"),
    "view-open-mixed-twice": ("mixed", "kp+ kp+"),
    "view-close-mixed": ("mixed", "kp-"),
    "view-open-all-mixed": ("mixed", "c-kp+"),
    "view-close-all-mixed": ("mixed", "c-kp-"),
    "view-open-mixed-rev": ("mixed-rev", "kp+"),
    "view-open-mixed-rev-twice": ("mixed-rev", "kp+ kp+"),
    "view-close-mixed-rev": ("mixed-rev", "kp-"),
    "view-open-mixed-deep": ("mixed-deep", "kp+"),
    "view-close-mixed-deep": ("mixed-deep", "kp-"),
    "view-close-mixed-deep-twice": ("mixed-deep", "kp- kp-"),
    # closing and opening when the outline is longer than the window
    "view-close-scrolled": ("wide", "c-pgdn up c-pgup kp-"),
    "view-close-all-at-end": ("wide", "c-pgdn up up up c-kp-"),
    "view-close-then-end": ("wide", "kp- c-pgdn"),
    "view-open-at-bottom": ("wide", "kp- kp- c-pgdn c-pgup c-kp+ c-pgdn"),
    # a note's window closed again: what the outline then shows and the file holds
    "note-close-unchanged": ("note-lines", "f9 down esc"),
    "note-close-new-empty": ("note-lines", "down f9 esc"),
    "note-close-new-typed": ("note-lines", "down f9 text:new esc"),
    "note-close-typed-deleted": ("note-lines", "down f9 text:a bksp esc"),
    "note-close-spaces": ("note-lines", "down f9 space space esc"),
    "note-close-enter-only": ("note-lines", "down f9 enter esc"),
    "note-close-delete-line": ("note-lines", "down down f9 c-y esc"),
    "note-close-delete-rest": ("note-lines", "down down f9 c-q y esc"),
    "note-close-empty-lines": ("note-lines", "down f9 text:a enter enter esc"),
    "note-close-overwrite": ("note-lines", "f9 ins esc"),
    # to another note and back out of it; where there is none
    "note-next-esc": ("note-lines", "c-q z esc"),
    "note-next-thrice-esc": ("note-lines", "c-q z c-q z c-q z esc"),
    "note-next-none": ("note-ends", "down down down c-q z"),
    "note-next-none-at-end": ("note-ends", "c-pgdn c-q z"),
    "note-previous-none": ("note-ends", "down c-q w"),
    "note-previous-first": ("note-ends", "c-q w"),
    "note-next-from-note-none": ("note-ends", "down down down f9 c-q z"),
    "note-previous-from-note-none": ("note-ends", "down f9 c-q w"),
}

# Cases that end with a note's window open (tools/skplus-record.sh -n).
RECORDED_IN_NOTE = {
    # opening
    "note-open": ("note-lines", "f9"),
    "note-open-keypad": ("note-lines", "kp*"),
    "note-open-new": ("note-lines", "down f9"),
    "note-reopen": ("note-lines", "f9 down right esc f9"),
    "note-reopen-changed": ("note-lines", "down f9 text:a esc f9"),
    "note-reopen-overwrite": ("note-lines", "f9 ins esc f9"),
    "note-open-own-insert-mode": ("note-lines", "ins f9"),
    "note-f9-inside": ("note-lines", "f9 right f9"),
    "note-keypad-star-inside": ("note-lines", "f9 kp*"),
    # moving
    "note-right": ("note-lines", "f9 right right right"),
    "note-right-past-end": ("note-lines", "f9 end right"),
    "note-left-at-start": ("note-lines", "f9 down left"),
    "note-up-at-top": ("note-lines", "f9 right up"),
    "note-down-keeps-col": ("note-lines", "f9 end down down"),
    "note-down-at-end": ("note-lines", "f9 " + rep("down", 6)),
    "note-end": ("note-lines", "f9 down end"),
    "note-end-home": ("note-lines", "f9 down end home"),
    "note-wordstar-moves": ("note-lines", "f9 c-x c-x c-d c-d c-e c-s"),
    "note-wordstar-line-end": ("note-lines", "f9 down c-q d"),
    "note-wordstar-line-start": ("note-lines", "f9 c-q c c-q s"),
    "note-wordstar-note-start": ("note-lines", "f9 c-q c c-q r"),
    "note-note-end": ("note-lines", "f9 c-pgdn"),
    "note-note-end-start": ("note-lines", "f9 c-pgdn c-pgup"),
    # by words
    "note-word-right-3": ("note-lines", "f9 c-f c-f c-f"),
    "note-word-right-4": ("note-lines", "f9 c-f c-f c-f c-f"),
    "note-word-right-over-empty": ("note-lines", "f9 down end c-f"),
    "note-word-right-past-end": ("note-lines", "f9 end right right c-f"),
    "note-word-right-punct": ("note-lines", "f9 down down down c-f c-f"),
    "note-word-right-last": ("note-lines", "f9 c-pgdn c-f"),
    "note-word-right-no-more": ("note-lines", "down f9 text:a enter enter up up end c-f"),
    "note-word-left-line-above": ("note-lines", "f9 down down c-a"),
    "note-word-left-twice": ("note-lines", "f9 down down c-a c-a"),
    "note-word-left-first-word": ("note-lines", "f9 down right right c-a"),
    "note-word-left-at-start": ("note-lines", "f9 right right c-a c-a"),
    "note-word-left-empty-above": ("note-lines", "f9 down down down c-a"),
    "note-word-left-punct": ("note-lines", "f9 down down down end " + rep("c-a", 6)),
    # a note longer than its window
    "note-page-down": ("note-long", "f9 pgdn"),
    "note-page-down-twice": ("note-long", "f9 pgdn pgdn"),
    "note-page-down-thrice": ("note-long", "f9 pgdn pgdn pgdn"),
    "note-page-down-row-3": ("note-long", "f9 down down pgdn pgdn pgdn"),
    "note-page-down-up": ("note-long", "f9 pgdn pgup"),
    "note-page-up-from-end": ("note-long", "f9 c-pgdn pgup"),
    "note-page-up-near-top": ("note-long", "f9 " + rep("down", 9) + " pgup"),
    "note-page-down-short": ("note-lines", "f9 pgdn"),
    "note-page-then-end": ("note-long", "f9 pgdn pgdn c-pgdn"),
    "note-wordstar-pages": ("note-long", "f9 c-c c-c c-r"),
    "note-scroll-down-6": ("note-long", "f9 " + rep("down", 6)),
    "note-scroll-down-7": ("note-long", "f9 " + rep("down", 7)),
    "note-scroll-down-9": ("note-long", "f9 " + rep("down", 9)),
    "note-scroll-down-9-up-8": ("note-long", "f9 " + rep("down", 9) + " " + rep("up", 8)),
    "note-long-end": ("note-long", "f9 c-pgdn"),
    # a line wider than the window
    "note-wide-end": ("note-long", "down f9 down end"),
    "note-wide-end-left-30": ("note-long", "down f9 down end " + rep("left", 30)),
    "note-wide-end-left-60": ("note-long", "down f9 down end " + rep("left", 60)),
    "note-wide-end-home": ("note-long", "down f9 down end home"),
    "note-wide-right-47": ("note-long", "down f9 down " + rep("right", 47)),
    "note-wide-right-50": ("note-long", "down f9 down " + rep("right", 50)),
    "note-wide-right-50-left-10": ("note-long", "down f9 down " + rep("right", 50) + " " + rep("left", 10)),
    # typing
    "note-type-insert": ("note-lines", "f9 right right text:XY"),
    "note-type-overwrite": ("note-lines", "f9 ins right right text:XY"),
    "note-type-overwrite-end": ("note-lines", "f9 ins end text:XY"),
    "note-type-past-end": ("note-lines", "f9 end right right text:X"),
    "note-type-empty-line": ("note-lines", "f9 end down down text:X"),
    "note-type-new": ("note-lines", "down f9 text:new"),
    "note-space-at-end": ("note-lines", "f9 end space space"),
    "note-space-then-text": ("note-lines", "down f9 text:a space space text:b"),
    "note-overwrite-space-last": ("note-lines", "f9 ins end left space"),
    "note-wordstar-insert-mode": ("note-lines", "f9 c-v text:X"),
    # enter
    "note-enter-mid": ("note-lines", "f9 " + rep("right", 5) + " enter"),
    "note-enter-end": ("note-lines", "f9 end enter text:Z"),
    "note-enter-start": ("note-lines", "f9 enter"),
    "note-enter-past-end": ("note-lines", "f9 end right right enter text:Z"),
    "note-enter-indent": ("note-lines", "f9 down end enter text:Z"),
    "note-enter-indent-mid": ("note-lines", "f9 down c-f c-f enter"),
    "note-enter-before-space": ("note-lines", "f9 down c-f c-f left enter"),
    "note-enter-in-indent": ("note-lines", "f9 down enter"),
    "note-enter-in-indent-1": ("note-lines", "f9 down right enter"),
    "note-enter-overwrite": ("note-lines", "f9 ins end enter text:Z"),
    "note-enter-overwrite-indent": ("note-lines", "f9 ins down enter"),
    "note-enter-overwrite-last": ("note-lines", "f9 ins c-pgdn enter text:Z"),
    "note-enter-wide": ("note-odd", "down f9 end enter"),
    "note-wordstar-enter": ("note-lines", "f9 c-m"),
    # tab: to the words of the line above
    "note-tab": ("note-lines", "f9 down tab text:Z"),
    "note-tab-thrice": ("note-lines", "f9 down tab tab tab text:Z"),
    "note-tab-past-line-above": ("note-lines", "f9 down tab tab tab tab text:Z"),
    "note-tab-first-line": ("note-lines", "f9 tab text:Z"),
    "note-tab-empty-line": ("note-lines", "f9 down down tab text:Z"),
    "note-tab-overwrite": ("note-lines", "f9 ins down tab text:Z"),
    "note-tab-ctrl-i": ("note-lines", "f9 down c-i text:Z"),
    # tab: the line above is the nearest one that is not empty
    "note-tab-under-empty-line": ("note-lines", "f9 down down down tab text:Z"),
    "note-tab-under-empty-line-twice": ("note-lines", "f9 down down down tab tab text:Z"),
    "note-tab-under-empty-line-mid": ("note-lines", "f9 down down down right right right tab text:Z"),
    "note-tab-under-spaces": ("note-flow", "down down f9 down down tab text:Z"),
    "note-tab-twice-comma": ("note-lines", "f9 down down down down tab tab text:Z"),
    "note-tab-from-line-end": ("note-lines", "f9 down down down down end tab text:Z"),
    "note-tab-punctuation": ("note-lines", "down f9 text:ab-cd,ef space text:gh.ij enter tab tab text:Z"),
    "note-tab-first-line-mid": ("note-lines", "f9 right right right tab text:Z"),
    # tab at the end of that line or beyond it: to the first character that is not
    # a space, in the cursor's line or below it
    "note-tab-past-line-above-twice": ("note-lines", "f9 down tab tab tab tab tab text:Z"),
    "note-tab-beyond-line-above": ("note-lines", "f9 down end tab text:Z"),
    "note-tab-beyond-no-indent": ("note-lines", "f9 c-pgdn " + rep("right", 40) + " tab text:Z"),
    "note-tab-beyond-on-empty-line": ("note-lines", "f9 down down " + rep("right", 25) + " tab text:Z"),
    "note-tab-beyond-on-spaces": ("note-flow", "down down f9 down " + rep("right", 60) + " tab text:Z"),
    "note-tab-beyond-empty-then-indent": ("note-lines", "f9 end enter " + rep("right", 20) + " tab text:Z"),
    "note-tab-beyond-last-line": ("note-lines", "f9 c-pgdn enter right right right right right tab text:Z"),
    "note-tab-only-empty-above": ("note-lines", "down f9 enter enter right right right tab text:Z"),
    "note-tab-line-end-then-beyond": ("note-lines", "f9 down down tab tab tab tab tab text:Z"),
    "note-tab-overwrite-past-line-above": ("note-lines", "f9 ins down tab tab tab tab text:Z"),
    # the margin
    "note-wrap-64": ("note-lines", "down f9 " + para("wxyz")),
    "note-wrap-65": ("note-lines", "down f9 " + para("vwxyz")),
    "note-wrap-66": ("note-lines", "down f9 " + para("uvwxyz")),
    "note-wrap-more": ("note-lines", "down f9 " + para("uvwxyz") + " space text:more"),
    "note-wrap-64-space-text": ("note-lines", "down f9 " + para("wxyz") + " space text:Q"),
    "note-wrap-65-space": ("note-lines", "down f9 " + para("vwxyz") + " space"),
    "note-wrap-65-space-text": ("note-lines", "down f9 " + para("vwxyz") + " space text:Q"),
    "note-wrap-two-spaces": ("note-para", "c-pgdn f9 end space space space text:uvwxyz"),
    "note-wrap-indent": ("note-lines", "down f9 space space " + para("uvwxyz")),
    "note-wrap-not-before-margin": ("note-lines", "down f9 " + para() + " home text:INSERTED space"),
    "note-wrap-overwrite": ("note-para", "c-pgdn f9 ins end space text:uvwxyz"),
    "note-wrap-long-word": ("note-lines", "down f9 text:" + "x" * 70),
    "note-wrap-long-word-space": ("note-lines", "down f9 text:" + "x" * 70 + " space"),
    "note-wrap-long-word-space-text": ("note-lines", "down f9 text:" + "x" * 70 + " space text:cd"),
    "note-wrap-word-64-space-text": ("note-lines", "down f9 text:" + "x" * 64 + " space text:cd"),
    "note-wrap-word-65-space-text": ("note-lines", "down f9 text:" + "x" * 65 + " space text:cd"),
    "note-wrap-word-66-space-text": ("note-lines", "down f9 text:" + "x" * 66 + " space text:cd"),
    "note-wrap-short-then-long-word": ("note-lines", "down f9 text:ab space text:" + "x" * 70 + " space text:cd"),
    "note-wrap-long-first-word": ("note-odd", "f9 end text:X"),
    "note-wrap-free-cursor": ("note-lines", "f9 " + rep("right", 70) + " text:X"),
    "note-wrap-free-cursor-66": ("note-lines", "f9 " + rep("right", 65) + " text:X"),
    "note-wrap-free-cursor-space": ("note-lines", "f9 " + rep("right", 70) + " space"),
    # the margin: the rest of the paragraph is filled again
    "note-wrap-paragraph": ("note-para", "f9 end space text:uvwxyz"),
    "note-wrap-paragraph-more": ("note-para", "f9 end space text:uvwxyz space text:more"),
    "note-wrap-paragraph-65-space": ("note-para", "f9 end space text:vwxyz space"),
    "note-wrap-paragraph-65-space-text": ("note-para", "f9 end space text:vwxyz space text:Q"),
    "note-wrap-empty-line-ends": ("note-para", "down f9 end space text:uvwxyz"),
    "note-wrap-indented-line-joins": ("note-para", "down down f9 end space text:uvwxyz"),
    "note-wrap-full-line-below": ("note-para", "down down down f9 end space text:uvwxyz"),
    "note-wrap-last-line": ("note-para", "c-pgdn f9 end space text:uvwxyz"),
    "note-wrap-spaces-kept": ("note-flow", "f9 end space text:uvwxyz"),
    "note-wrap-end-spaces-kept": ("note-flow", "down f9 end space text:uvwxyz"),
    "note-wrap-spaces-line-ends": ("note-flow", "down down f9 end space text:uvwxyz"),
    "note-wrap-indent-paragraph": ("note-flow", "down down down f9 end space text:uvwxyz"),
    "note-wrap-three-lines": ("note-flow", "down down down down f9 end space text:uvwxyz"),
    "note-wrap-wide-end": ("note-long", "down f9 down end text:X"),
    "note-wrap-wide-mid": ("note-long", "down f9 down end " + rep("left", 10) + " text:X"),
    "note-wrap-wide-start": ("note-long", "down f9 down text:X"),
    "note-wrap-wide-mid-space": ("note-long", "down f9 down end " + rep("left", 10) + " space"),
    "note-wrap-wide-end-space": ("note-long", "down f9 down end space"),
    "note-wrap-wide-end-space-text": ("note-long", "down f9 down end space text:X"),
    # deleting
    "note-bksp-mid": ("note-lines", "f9 right right bksp"),
    "note-bksp-line-start": ("note-lines", "f9 down bksp"),
    "note-bksp-note-start": ("note-lines", "f9 bksp"),
    "note-bksp-past-end": ("note-lines", "f9 end right right bksp"),
    "note-del-mid": ("note-lines", "f9 del"),
    "note-del-line-end": ("note-lines", "f9 end del"),
    "note-del-past-end": ("note-lines", "f9 end right right del"),
    "note-del-note-end": ("note-lines", "f9 c-pgdn del"),
    "note-wordstar-delete": ("note-lines", "f9 c-d c-h c-g"),
    "note-delete-word": ("note-lines", "f9 c-t"),
    "note-delete-word-mid": ("note-lines", "f9 right right c-t"),
    "note-delete-word-on-space": ("note-lines", "f9 " + rep("right", 5) + " c-t"),
    "note-delete-word-indent": ("note-lines", "f9 down c-t"),
    "note-delete-word-last": ("note-lines", "f9 c-f c-f c-t"),
    "note-delete-word-line-end": ("note-lines", "f9 end c-t"),
    "note-delete-word-past-end": ("note-lines", "f9 end right right c-t"),
    "note-delete-word-two-spaces": ("note-flow", "f9 down c-t"),
    "note-delete-word-mid-two-spaces": ("note-flow", "f9 down right right c-t"),
    "note-delete-word-comma": ("note-lines", "f9 down down down c-f " + rep("right", 4) + " c-t"),
    "note-delete-line-first": ("note-lines", "f9 right right c-y"),
    "note-delete-line-mid": ("note-lines", "f9 down right right right c-y"),
    "note-delete-line-last": ("note-lines", "f9 c-pgdn c-y"),
    "note-delete-rest": ("note-lines", "f9 right right c-q y"),
    "note-delete-rest-last-word": ("note-lines", "f9 c-f c-f c-q y"),
    # spaces at a line's end: which deletions take them along
    "note-trail-end": ("note-odd", "down down f9 end"),
    "note-trail-type": ("note-odd", "down down f9 text:X"),
    "note-trail-space": ("note-odd", "down down f9 end left space"),
    "note-trail-overwrite": ("note-odd", "down down f9 ins end left text:x"),
    "note-trail-del-first": ("note-odd", "down down f9 del"),
    "note-trail-bksp-end": ("note-odd", "down down f9 end bksp"),
    "note-trail-bksp-space": ("note-odd", "down down f9 end left bksp"),
    "note-trail-bksp-last-letter": ("note-odd", "down down f9 end left left left bksp"),
    "note-trail-del-last-letter": ("note-odd", "down down f9 end left left left left del"),
    "note-trail-bksp-four": ("note-odd", "down down f9 end bksp bksp bksp bksp"),
    "note-trail-delete-word": ("note-odd", "down down f9 c-f c-t"),
    "note-trail-delete-word-first": ("note-odd", "down down f9 c-t"),
    "note-trail-delete-rest": ("note-odd", "down down f9 c-f c-q y"),
    "note-trail-delete-rest-spaces": ("note-odd", "down down f9 end left left c-q y"),
    "note-trail-bksp-last-word": ("note-lines", "f9 end " + rep("bksp", 5)),
    "note-trail-del-last-word": ("note-lines", "f9 c-f c-f " + rep("del", 5)),
    "note-trail-del-last-word-enter": ("note-lines", "f9 c-f c-f " + rep("del", 5) + " enter"),
    "note-trail-split-then-bksp": ("note-lines", "f9 c-f enter up end bksp"),
    # to the note of another headline
    "note-next": ("note-lines", "c-q z"),
    "note-next-twice": ("note-lines", "c-q z c-q z"),
    "note-next-thrice": ("note-lines", "c-q z c-q z c-q z"),
    "note-next-on-last": ("note-lines", "c-pgdn c-q z"),
    "note-next-from-note": ("note-lines", "f9 c-q z"),
    "note-next-from-changed-note": ("note-lines", "down f9 text:a c-q z"),
    "note-next-first": ("note-ends", "c-q z"),
    "note-previous": ("note-lines", "c-pgdn c-q w"),
    "note-previous-end": ("note-ends", "c-pgdn c-q w"),
    # what the Notepad holds
    "note-line-248": ("note-limit", "down f9 end"),
    "note-line-249": ("note-limit2", "f9 end"),
    "note-over-8192-bytes": ("note-limit2", "down f9 c-pgdn"),
}

here = Path(__file__).resolve().parent.parent / "target" / "skplus" / "in"
here.mkdir(parents=True, exist_ok=True)
for name, (content, runs) in CASES.items():
    (here / f"{name}.OTL").write_bytes(content)
    for run, keys, expect in runs:
        print(f"tools/skplus-run.sh {run} target/skplus/in/{name}.OTL {keys}    # {expect}")
fixture = "testdata/skplus_features.OTL"
print(f"tools/skplus-run.sh fixture-plain {fixture} f2 sleep:1    # marks not shown: the two marks are dropped")
print(f"tools/skplus-run.sh fixture-shown {fixture} c-k h f2 sleep:1    # comes back identical")
for name, content in OUTLINES.items():
    (here / f"{name}.OTL").write_bytes(content)
for cases, option in ((RECORDED, ""), (RECORDED_IN_NOTE, "-n ")):
    for case, (name, keys) in cases.items():
        given = "new" if name == "new" else f"target/skplus/in/{name}.OTL"
        print(f"tools/skplus-record.sh {option}{case} {given} {keys}".rstrip())
