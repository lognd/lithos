#!/usr/bin/env python3
"""Reference for chapter 19: which instructions in the machine code of a C function are refused, on a Cortex-M4F and a Cortex-M0+.
Python 3, standard library only.

usage: python3 -I c_code.py <file>           prints for each piece of code of the file what is found in it
       python3 -I c_code.py --check <file>   compares every piece with the result that stands behind it (`= ..`)

A piece of code is a line of halfwords, four hex digits each, in the order of their addresses.  `t` in front says that code
follows, `d` that data follows, as the marks `$t` and `$d` of an object file do; `#` starts a comment.
    t 4603 b672 d 0000 b672 t 4770
The result has each instruction that is refused, with the offset of its first byte: `cps+2`, or `nothing`.  Why each is refused:
  cps msr    can switch interrupts off or change the level or the stack: then the times of chapter 12 are wrong
  wfi wfe    wait
  svc bkpt   start a handler of the program, or stop the processor for a probe
  vmsr       changes how the unit rounds (3.9)
Every other instruction computes, loads, stores, jumps, or is a fault of the processor and so a panic.  An `msr` or
`vmsr` that names no register of these processors is refused too: the manual does not say what it does.
"""
import sys


def is_wide(first):
    """the first halfword says whether a second one belongs to it"""
    return first >> 11 in (0b11101, 0b11110, 0b11111)


def refused(first, second=0):
    """the name of the instruction if a C function may not have it, else None"""
    if not is_wide(first):
        if first & 0xFFE8 == 0xB660:
            return "cps"
        if first in (0xBF20, 0xBF30):
            return "wfe" if first == 0xBF20 else "wfi"
        if first >> 8 in (0xDF, 0xBE):
            return "svc" if first >> 8 == 0xDF else "bkpt"
        return None
    if first & 0xFFE0 == 0xF380 and second & 0xD000 == 0x8000:
        return "msr"
    if first == 0xF3AF and second in (0x8002, 0x8003):
        return "wfe" if second == 0x8002 else "wfi"
    if first & 0xFFF0 == 0xEEE0 and second & 0x0F10 == 0x0A10:
        return "vmsr"
    return None


def answer(line):
    """walks through the code from mark to mark"""
    found, mark, words, at = [], None, line.split(), 0
    i = 0
    while i < len(words):
        if words[i] in ("t", "d"):
            mark, i = words[i], i + 1
            continue
        first = int(words[i], 16)
        wide = mark == "t" and is_wide(first) and i + 1 < len(words) and words[i + 1] not in ("t", "d")
        if mark == "t":
            name = refused(first, int(words[i + 1], 16)) if wide else None if is_wide(first) else refused(first)
            if name:
                found.append("%s+%d" % (name, at))
        i, at = i + 1 + wide, at + 2 + 2 * wide
    return " ".join(found) or "nothing"


def read(text):
    """[(piece of code, expected or None)]"""
    out = []
    for line in text.splitlines():
        line = line.split("#")[0].strip()
        if line.startswith("="):
            out[-1] = (out[-1][0], " ".join(line[1:].split()))
        elif line:
            out.append((line, None))
    return out


def main():
    files = [x for x in sys.argv[1:] if x != "--check"]
    if len(files) != 1:
        sys.exit(__doc__)
    differ, pieces = 0, read(open(files[0]).read())
    for line, want in pieces:
        got = answer(line)
        if "--check" not in sys.argv:
            print("%s\n    %s" % (line, got))
        elif got != want:
            differ += 1
            print("%s: %s\n   expected: %s" % (line, got, want))
    if "--check" in sys.argv:
        print("%d pieces, %d differ" % (len(pieces), differ))
        sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
