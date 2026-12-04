#!/usr/bin/env python3
"""Look inside the code of SideKick Plus's outliner.

  tools/skdis.py dis START [LENGTH]   disassemble LENGTH bytes (default 80) from START
  tools/skdis.py refs FIELD           instructions that touch byte FIELD of a headline's
                                      16-byte block in memory (7 = attribute, 8 = open word)
  tools/skdis.py xref TARGET          calls, jumps and stored addresses that lead to TARGET

Numbers are hexadecimal. Offsets are relative to the outliner's code segment,
as in about_skplus/otl_file_format.md, which lists the routines read so far.
The segment is found by its bytes, so SKPOTL.EXE, SKPLUS.EXE and SKMAIN.BIN
all work: set SKPLUS_EXE (default ~/SKPLUS/SKPOTL.EXE).

Run tools/skplus-setup.sh once first (for the capstone disassembler).

A listing that starts in the middle of an instruction, or runs across one of
the tables that sit between routines, is nonsense until it falls back into
step: start at a routine's first byte. For the same reason "refs" tries every
offset and can report an instruction that is not really there.
"""
import os
import re
import struct
import sys
from pathlib import Path

VENV = Path(__file__).resolve().parent.parent / "target" / "skplus" / "venv"
if sys.prefix != str(VENV):
    if not (VENV / "bin" / "python").exists():
        sys.exit("skdis: run tools/skplus-setup.sh first")
    os.execv(VENV / "bin" / "python", [str(VENV / "bin" / "python")] + sys.argv)

from capstone import CS_ARCH_X86, CS_MODE_16, Cs  # noqa: E402

SIGNATURE = bytes.fromhex("411a931a1a93")  # the accepted first words of a file...
SIGNATURE_AT = 0x54F3  # ...which sit here in the segment
SEGMENT_LEN = 0x66F0

exe = Path(os.environ.get("SKPLUS_EXE", Path.home() / "SKPLUS" / "SKPOTL.EXE"))
data = exe.read_bytes()
found = data.find(SIGNATURE)
if found < SIGNATURE_AT:
    sys.exit(f"skdis: the outliner's code is not in {exe}")
base = found - SIGNATURE_AT  # file offset of the segment
seg = data[base:base + SEGMENT_LEN]
md = Cs(CS_ARCH_X86, CS_MODE_16)


def line(ins):
    return f"{ins.address:04x}  {ins.bytes.hex():<20} {ins.mnemonic} {ins.op_str}"


def dis(start, length=0x80):
    print(f"; {exe.name}: segment at file offset {base:#x}")
    for ins in md.disasm(seg[start:start + length], start):
        print(line(ins))


def refs(field):
    where = f"[{field:#x}]" if field > 9 else f"[{field}]"
    for at in range(len(seg)):
        if at and seg[at - 1] in (0x26, 0x2E, 0x36, 0x3E):
            continue  # the instruction starts at the segment prefix before this byte
        ins = next(md.disasm(seg[at:at + 12], at), None)
        if ins and ("ptr " + where in ins.op_str or "ptr es:" + where in ins.op_str):
            print(line(ins))


def xref(target):
    for at in range(len(seg) - 2):
        op = seg[at]
        if op in (0xE8, 0xE9):  # call, jmp with a 16-bit distance
            if (at + 3 + struct.unpack_from("<h", seg, at + 1)[0]) & 0xFFFF == target:
                print(f"{at:04x}  {'call' if op == 0xE8 else 'jmp'}")
        if op == 0xEB or 0x70 <= op <= 0x7F or 0xE0 <= op <= 0xE3:  # short jumps and loops
            if at + 2 + struct.unpack_from("<b", seg, at + 1)[0] == target:
                print(f"{at:04x}  short jump")
    # An address kept as data: in the segment, or in the tables elsewhere in the file.
    for m in re.finditer(re.escape(struct.pack("<H", target)), data):
        at = m.start()
        if base <= at < base + len(seg):
            print(f"{at - base:04x}  stored address")
        else:
            print(f"file offset {at:#x}  stored address (outside the segment)")


commands = {"dis": dis, "refs": refs, "xref": xref}
if len(sys.argv) < 3 or sys.argv[1] not in commands:
    sys.exit(__doc__)
try:
    numbers = [int(a, 16) for a in sys.argv[2:]]
    commands[sys.argv[1]](*numbers)
except (ValueError, TypeError):
    sys.exit(__doc__)
