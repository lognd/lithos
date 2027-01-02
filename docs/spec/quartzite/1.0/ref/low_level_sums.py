#!/usr/bin/env python3
"""Reference for section 23.4 of quartzite 1.0: what every arithmetic operation of the low-level form gives. Python 3, standard library only.

usage: python3 -I low_level_sums.py <file>           prints the result of every line of the file
       python3 -I low_level_sums.py --check <file>   compares the results with those in the file

A line is `<operation> <type> [to <type>] <operands> = <result>`; a remark begins with `#`:
  sdiv i8 128, 255 = 128
  ftoi.s f32 to i32 7fc00000 = 0
Numbers are written like those of `iconst`, an `f32` by its bits.
"""
import re
import sys
from math import isqrt

BITS = {"i1": 1, "i8": 8, "i16": 16, "i32": 32, "i64": 64, "f32": 32}
NAN, INFINITE, BIG = 0x7fc00000, 0x7f800000, 1 << 600


def signed(a, w):
    return a - (a >> w - 1 << w)


def divide(a, b):
    return 0 if b == 0 else abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)


INTEGER = {
    "add": lambda w, a, b: a + b, "sub": lambda w, a, b: a - b, "mul": lambda w, a, b: a * b,
    "udiv": lambda w, a, b: divide(a, b), "sdiv": lambda w, a, b: divide(signed(a, w), signed(b, w)),
    "urem": lambda w, a, b: a - divide(a, b) * b,
    "srem": lambda w, a, b: signed(a, w) - divide(signed(a, w), signed(b, w)) * signed(b, w),
    "shl": lambda w, a, b: a << min(b, w), "lshr": lambda w, a, b: a >> min(b, w), "ashr": lambda w, a, b: signed(a, w) >> min(b, w),
    "and": lambda w, a, b: a & b, "or": lambda w, a, b: a | b, "xor": lambda w, a, b: a ^ b, "not": lambda w, a, b: ~a,
    "icmp.eq": lambda w, a, b: a == b, "icmp.ne": lambda w, a, b: a != b,
    "icmp.ult": lambda w, a, b: a < b, "icmp.ule": lambda w, a, b: a <= b,
    "icmp.slt": lambda w, a, b: signed(a, w) < signed(b, w), "icmp.sle": lambda w, a, b: signed(a, w) <= signed(b, w),
    "zext": lambda w, a, b: a, "sext": lambda w, a, b: signed(a, w), "trunc": lambda w, a, b: a, "bitcast": lambda w, a, b: a,
}


def steps(p):
    """the number of a pattern in steps of 2^-149, None for a NaN; an infinity is so many that what comes out is infinite too"""
    e, m = p >> 23 & 255, p & 0x7fffff
    n = (None if m else BIG) if e == 255 else (m | 1 << 23) << e - 1 if e else m
    return -n if n and p >> 31 else n


def nearest(minus, p, q=1):
    """the pattern nearest to p / q steps, half way to the even one"""
    up = max(0, (p // q).bit_length() - 24)
    n, rest = divmod(p, q << up)
    n += 2 * rest > q << up or (2 * rest == q << up and n & 1)
    return minus << 31 | min((up << 23) + n, INFINITE)


def real(op, a, b, x, y):
    """fadd fsub fmul fdiv fsqrt; a, b: the patterns, x, y: their steps"""
    minus = (a ^ b) >> 31
    if x is None or y is None:
        return NAN
    if op in ("fadd", "fsub"):
        b, y = (b, y) if op == "fadd" else (b ^ 1 << 31, -y)
        if abs(x) == BIG and x == -y:
            return NAN
        return nearest(x + y < 0, abs(x + y)) if x + y else a & b & 1 << 31
    if op == "fmul":
        return NAN if {abs(x), abs(y)} == {0, BIG} else nearest(minus, abs(x * y), 1 << 149)
    if op == "fdiv":
        if abs(x) == abs(y) and abs(x) in (0, BIG):
            return NAN
        return nearest(minus, abs(x) << 149, abs(y)) if y else minus << 31 | INFINITE
    if x <= 0:
        return NAN if x else a
    root = isqrt(x << 153)                                           # four times the root, and a last bit for "and a little more"
    return nearest(0, 2 * root + (root * root != x << 153), 8)


def calc(op, ty, to, v):
    """the result, of type `to`, of a line of arithmetic with operands of type `ty`"""
    a, b, x, y = v[0], v[1] if len(v) > 1 else 0, None, None
    if op[0] == "f":
        x, y = steps(a), steps(b)
    if op in INTEGER:
        r = INTEGER[op](BITS[ty], a, b)
    elif op == "select":
        r = b if a else v[2]
    elif op[:4] == "itof":
        n = signed(a, 32) if op == "itof.s" else a
        r = nearest(n < 0, abs(n) << 149)
    elif op[:4] == "ftoi":
        n, low, high = x or 0, *((-1 << 31, (1 << 31) - 1) if op == "ftoi.s" else (0, (1 << 32) - 1))
        r = max(low, min(high, abs(n) >> 149 if n > 0 else -(abs(n) >> 149)))
    elif op in ("fneg", "fabs"):
        r = a ^ 1 << 31 if op == "fneg" else a & ~(1 << 31)
    elif op[:4] == "fcmp":
        r = op == "fcmp.uno" if None in (x, y) else {"fcmp.oeq": x == y, "fcmp.olt": x < y, "fcmp.ole": x <= y, "fcmp.uno": False}[op]
    else:
        r = real(op, a, b, x, y)
    return int(r) & (1 << BITS[to]) - 1


def show(v, ty=None):
    return f"{v:08x}" if ty == "f32" else str(v) if v < 65536 else hex(v)


def value(text, ty=None):
    return int(text, 16) if ty == "f32" else int(text, 0)


def arithmetic(line):
    """the result of one line of arithmetic, as text"""
    op, ty, to, rest = re.fullmatch(r"(\S+) (\w+)(?: to (\w+))? (.*)", line).groups()
    to = to or ("i1" if "cmp" in op else ty)
    return show(calc(op, ty, to, [value(x, ty) for x in rest.split(", ")]), to)


# ---- files of vectors, also for low_level.py and low_level_run.py

def text(usage):
    """the file that the command names"""
    names = [a for a in sys.argv[1:] if a[:2] != "--"]
    if len(names) != 1:
        sys.exit(usage)
    return open(names[0], encoding="utf-8").read()


def cases(text):
    """name, unit lines, lines of the run, lines of the answer of each case"""
    out = []
    for line in text.split("\n"):
        if line[:5] == "case ":
            out.append((line[5:], [], [], []))
        elif line and line[0] != "#":
            out[-1][{">": 2, "=": 3}.get(line[0], 1)].append(line[2:] if line[0] in ">=" else line)
    return out


def report(entries):
    """prints the answers, with --check only those that are not what the file has"""
    check, bad = "--check" in sys.argv, [e for e in entries if e[1] != e[2]]
    for name, got, want in bad if check else entries:
        print(name + ":", *got, *["expected", *want] * check, sep="\n  " if check or len(got) > 1 else " ")
    if check:
        print(f"{len(entries)} entries, {len(bad)} differ")
        sys.exit(len(bad) > 0)


def main():
    lines = [l.split(" = ") for l in text(__doc__).split("\n") if l and l[0] != "#"]
    report([(x, [arithmetic(x)], want) for x, *want in lines])


if __name__ == "__main__":
    main()
