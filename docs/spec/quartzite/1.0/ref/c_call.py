#!/usr/bin/env python3
"""Reference for chapter 19: where the arguments and the result of a C function lie on the Arm parts (call standard AAPCS32).
Python 3, standard library only.

usage: python3 -I c_call.py <file>           prints for each header of the file where everything lies
       python3 -I c_call.py --check <file>   compares every header with the places that stand behind it (`= ..`)

A header is a line `<core> fn <name>(<type>, ..) [-> <type>]`, without the names of the parameters; `#` starts a comment.
  core   m4f: Cortex-M4F, floats in the registers of the unit;  m0: Cortex-M0+, no `f32`
  type   u8 i8 u16 i16 u32 i32 u64 i64 bool f32;  behind `&` or `&mut` a slice []T, an array [8]T or one T, and T is no bool
The answer has one place for each argument that C sees, in order, then `->` and the place of the result:
  r0 .. r3   a register;  r0:r1  a pair, the low word first;  s0 .. s15  a register of the unit;  sp+8  so many bytes above the
  stack pointer at the call.  A slice is two arguments: the address, then the number of elements; an array and a single T are
  their address.  Behind a place stands how the caller fills the word: `u` with zeros, `s` with the sign, nothing where the
  value fills it.
"""
import re
import sys

BITS = {"u8": 8, "i8": 8, "u16": 16, "i16": 16, "u32": 32, "i32": 32, "u64": 64, "i64": 64, "bool": 8, "f32": 32}


def parse(line):
    """(core, [types], result or None)"""
    m = re.fullmatch(r"(m4f|m0) fn \w+\((.*)\)(?: -> (\w+))?", line.strip())
    if not m:
        sys.exit("no header: " + line)
    return m.group(1), [t.strip() for t in m.group(2).split(",") if t.strip()], m.group(3)


def seen_by_c(types):
    """what C sees: a slice is an address and a length, an array or a single place an address"""
    out = []
    for t in types:
        m = re.fullmatch(r"&(?:mut )?(\[\d*\])?(\w+)", t)
        if t in BITS:
            out.append(t)
        elif m and m.group(2) in BITS and m.group(2) != "bool":
            out += ["address", "u32"] if m.group(1) == "[]" else ["address"]
        else:
            sys.exit("no type of a C function in 1.0: " + t)
    return out


def filled(t):
    """how the caller fills the word around a small value"""
    return "" if BITS.get(t, 32) >= 32 else "s" if t[0] == "i" else "u"


def places(core, types):
    """the place of each argument"""
    out, r, s, stack = [], 0, 0, 0
    for t in types:
        if t == "f32" and core == "m4f":
            if s < 16:
                out.append("s%d" % s)
                s += 1
                continue
            words = 1                                  # the unit has no register left: on the stack, and r0 to r3 are not touched
        else:
            words = 2 if BITS.get(t) == 64 else 1
            r += r % 2 * (words - 1)                   # a pair begins with an even register, and the odd one before it stays empty
            if r + words <= 4:
                out.append("r%d:r%d" % (r, r + 1) if words == 2 else "r%d%s" % (r, filled(t)))
                r += words
                continue
            r = 4                                      # once one argument lies on the stack, all later ones do
        stack += stack % 8 if words == 2 else 0
        out.append("sp+%d%s" % (stack, filled(t) if words == 1 else ""))
        stack += 4 * words
    return out


def answer(line):
    core, types, result = parse(line)
    if core == "m0" and "f32" in " ".join(types + [result or ""]):
        sys.exit("no f32 on a Cortex-M0+: " + line)
    back = "" if result is None else " -> " + ("s0" if result == "f32" else "r0:r1" if BITS[result] == 64 else "r0" + filled(result))
    return (" ".join(places(core, seen_by_c(types))) or "nothing") + back


def read(text):
    """[(header, expected or None)]"""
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
    differ, headers = 0, read(open(files[0]).read())
    for line, want in headers:
        got = answer(line)
        if "--check" not in sys.argv:
            print("%s\n    %s" % (line, got))
        elif got != want:
            differ += 1
            print("%s: %s\n   expected: %s" % (line, got, want))
    if "--check" in sys.argv:
        print("%d headers, %d differ" % (len(headers), differ))
        sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
