#!/usr/bin/env python3
"""The second program for 15.6 of quartzite 1.0: check words by zlib, the start and the stores written a second time, and random programs for both.
usage: python3 -I retained_attack.py <seed> <programs>      retained.py and this program have to give the same results
       python3 -I retained_attack.py --wrong                wrong versions of retained.py: at least five vectors and the random programs find each"""
import os
import random
import sys
import types
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
NAMES = ["motor(board.fan).tries", "motor(board.pump).tries", "fly(imu).phase", "fly(imu).height", "warmer(st,board.up).hours", "main().boots", "log(board.can1).serial"]
TYPES = {"u8": 1, "u16": 2, "u32": 4, "i32": 4, "m<i16>": 2, "u64": 8, "Phase{pad=0,boost=1,coast=2,down=3}": 1, "[4]u8": 4, "Odo{km:u32,rest:u16}": 8, "Trim{at:u8,k:i32,on:bool}": 12, "bool": 1, "f32": 4, "[6]u16": 12}
TOP = {"bool": 2, "Phase{pad=0,boost=1,coast=2,down=3}": 4}
GAPS = {"Odo{km:u32,rest:u16}": [6, 7], "Trim{at:u8,k:i32,on:bool}": [1, 2, 3, 9, 10, 11]}
PARTS = {"[4]u8": [(k, 1) for k in range(4)], "[6]u16": [(2 * k, 2) for k in range(6)], "Odo{km:u32,rest:u16}": [(0, 4), (4, 2)], "Trim{at:u8,k:i32,on:bool}": [(0, 1), (4, 4), (8, 1)]}
WAYS = ["same", "between", "first", "second", "none", "junk", "name", "type", "swapped", "bare", "zeros", "ones"]


def spell(b):
    return " ".join("%02x" % x for x in b)


def word(text, value):
    return zlib.crc32(value, zlib.crc32(text.encode())).to_bytes(4, "little")


def second(lines):
    w = [x.split() for x in lines]
    if any(x == ["lend"] for x in w):
        return ["refused Q43014"]
    gaps = [int(y) for x in w if x[0] == "gaps" for y in x[1:]]
    w = [x for x in w if x[0] != "gaps"]
    text, cells = w[0][1], {x[0]: (bytes(int(y, 16) for y in x[1:-5]), bytes(int(y, 16) for y in x[-4:])) for x in w[1:3]}
    good = [n for n in "ab" if cells[n][1] == word(text, cells[n][0])]
    value = bytearray(cells[good[0]][0] if good else bytes(int(y, 16) for y in w[0][3:]))
    if not good:
        for k in gaps:
            value[k] = 0
    line = lambda n, v: "%s %s check %s" % (n, spell(v), spell(word(text, v)))
    out = ["value " + spell(value)] + [line(n, value) for n in "ab" if n != "".join(good)[:1]]
    for x in w[3:]:                                                        # one byte after the other, but for the gaps
        at, new = (int(x[1]), x[2:]) if x[0] == "store" else (0, x[1:])
        for k, y in enumerate(new, at):
            value[k] = 0 if k in gaps else int(y, 16)
        out += [line(n, value) for n in "ab"]
    return out


def make(r, way=None):
    """One start: what two copies can hold behind a reset, a loss of power or another program, and a few writes."""
    name, kind = r.choice(NAMES), r.choice(list(TYPES))
    text, size, top = "%s:%s" % (name, kind), TYPES[kind], TOP.get(kind, 256)
    value = lambda: bytes(r.choice([0, top - 1, r.randrange(top), r.randrange(top)]) for _ in range(size))
    gaps = GAPS.get(kind, [])
    clean = lambda v: bytes(0 if k in gaps else b for k, b in enumerate(v))
    x, y, noise = clean(value()), clean(value()), lambda n: bytes(r.randrange(256) for _ in range(n))
    way = way or r.choice(WAYS)
    a = b = x, word(text, x)
    if way == "between":
        b = y, word(text, y)
    if way == "first":
        a = x[:-1] + y[-1:], word(text, y)
        b = y, word(text, y)
    if way == "second":
        b = y[:1] + x[1:], word(text, x)
    if way == "none":
        a, b = (noise(size), word(text, x)), (noise(size), word(text, x))
    if way == "junk":
        a, b = (noise(size), noise(4)), (noise(size), noise(4))
    if way == "name":
        a = b = x, word(r.choice([z for z in NAMES if z != name]) + ":" + kind, x)
    if way == "type":
        a = b = x, word(name + ":" + r.choice([z for z in TYPES if z != kind]), x)
    if way == "swapped":
        a, b = (x, word(text, x)[::-1]), (y, word(text, y))
    if way == "bare":
        a, b = (x, word("", x)), (y, word(text, y))
    if way == "zeros":
        a = b = bytes(size), bytes(4)
    if way == "ones":
        a = b = b"\xff" * size, b"\xff" * 4
    lines = ["retained %s = %s" % (text, spell(bytes(size) if r.random() < .7 else value()))] + ["%s %s check %s" % (n, spell(c[0]), spell(c[1])) for n, c in (("a", a), ("b", b))]
    lines += ["gaps " + " ".join(map(str, gaps))] if gaps else []
    for _ in range(r.choice([0, 0, 1, 2])):
        at, n = r.choice(PARTS.get(kind, [(0, 0)]))
        lines.append("store %d %s" % (at, spell(value()[at:at + n])) if n and r.random() < .6 else "write " + spell(value()))
    return lines + ["lend"] * (r.random() < .04)


WRONG = [
    ("the value stands before the text in the check", 'text.encode("ascii") + value', 'value + text.encode("ascii")'),
    ("the check leaves out the text", 'text.encode("ascii") + value', "value"),
    ("the check leaves out the type", 'text.encode("ascii") + value', 'text.split(":")[0].encode("ascii") + value'),
    ("the check begins with 0", "crc = 0xFFFFFFFF", "crc = 0"),
    ("the check is not turned over at the end", "(crc ^ 0xFFFFFFFF)", "crc"),
    ("the check has the high byte first", '.to_bytes(4, "little")', '.to_bytes(4, "big")'),
    ("a start believes the first copy", 'if value is None and found[name][1] == check_word(text, found[name][0]):', "if value is None:"),
    ("a start takes the other copy first", 'for name in "ab":\n        if value is None', 'for name in "ba":\n        if value is None'),
    ("a start does not mend the other copy", ', copy("ba"["ab".index(name)], value)]', "]"),
    ("a start leaves a copy that is right as it is", 'out = ["value " + show(value), copy("ba"["ab".index(name)], value)]',
     'other = "ba"["ab".index(name)]\n            out = ["value " + show(value)] + ([] if found[other][1] == check_word(text, found[other][0]) else [copy(other, value)])'),
    ("only one copy gets the first value", 'copy("a", first), copy("b", first)]', 'copy("a", first)]'),
    ("a write stores the other copy first", '[copy(name, value) for name in "ab"]', '[copy(name, value) for name in "ba"]'),
    ("a write stores one copy", '[copy(name, value) for name in "ab"]', '[copy(name, value) for name in "a"]'),
    ("the gaps keep what the core holds there", "bytes(0 if k in gaps else x for k, x in enumerate(value))", "value"),
    ("the gaps of the first value alone are cleared", "value = clean(value[:at] + new + value[at + len(new):])", "value = value[:at] + new + value[at + len(new):]"),
    ("a store into a field stores the first copy alone", '[copy(name, value) for name in "ab"]', '[copy(name, value) for name in ("a" if w[0] == "store" else "ab")]'),
    ("a store into a field forgets the others", "value[:at] + new + value[at + len(new):]", "bytes(at) + new + bytes(len(value) - at - len(new))"),
    ("a retained value may be lent", 'if ["lend"] in words:', "if False:"),
]


def main(args):
    source = open(os.path.join(HERE, "retained.py")).read()
    first = types.ModuleType("first")
    exec(source, first.__dict__)
    if args == ["--wrong"]:
        vectors, r, missed = first.read(os.path.join(HERE, "retained.txt")), random.Random(5), 0
        programs = [make(r) for _ in range(2000)]
        for name, old, new in WRONG:
            assert source.count(old) == 1, (name, source.count(old))
            wrong = types.ModuleType("wrong")
            exec(source.replace(old, new), wrong.__dict__)
            seen, found = sum(wrong.result(x) != want for x, want in vectors), sum(wrong.result(x) != second(x) for x in programs)
            missed += seen < 5 or not found
            print("%-50s %4d vectors, %5d of 2000 programs" % (name, seen, found))
        print("%d wrong versions, %d missed" % (len(WRONG), missed))
        return missed > 0
    r = random.Random(int(args[0]))
    differ = sum(first.result(x) != second(x) for x in (make(r) for _ in range(int(args[1]))))
    print("%s programs: %d differ" % (args[1], differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
