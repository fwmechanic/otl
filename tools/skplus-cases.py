#!/usr/bin/env python3
"""Write the test outlines behind the "Run" table of about_skplus/otl_file_format.md
to target/skplus/in/, and print how to run each through tools/skplus-run.sh.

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

here = Path(__file__).resolve().parent.parent / "target" / "skplus" / "in"
here.mkdir(parents=True, exist_ok=True)
for name, (content, runs) in CASES.items():
    (here / f"{name}.OTL").write_bytes(content)
    for run, keys, expect in runs:
        print(f"tools/skplus-run.sh {run} target/skplus/in/{name}.OTL {keys}    # {expect}")
fixture = "testdata/skplus_features.OTL"
print(f"tools/skplus-run.sh fixture-plain {fixture} f2 sleep:1    # marks not shown: the two marks are dropped")
print(f"tools/skplus-run.sh fixture-shown {fixture} c-k h f2 sleep:1    # comes back identical")
