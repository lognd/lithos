#!/usr/bin/env python3
"""Reference for page 07 of cuprite 1.0: the references of parts (7.3), the value texts of a drawing (7.6), the names taken from it (7.7).

usage: python3 -I drawing.py <file>            answers each line
       python3 -I drawing.py --check <file>    compares with what stands behind `=>`, prints the lines that differ

  refs <list> | <part>:<letter> .. | <part>=<ref> ..     the list of the board file's neighbour (`R1:r_led`, `R2:-` for a number that is used up),
      => <part>=<ref> .. | <new list>  or  C53120 <..>   the parts of the board in their order, the lines of its `refdes` block
  join <list> | <list>        => <list>  or  C53120 <..>     two branches that both made exports
  value <R|C|L> <text>        => <lo> <hi> [<volts>] [assumed]  in ohm, farad, henry  or  unreadable
  names <name> ..             => <name> ..                   names of nets, each as it is written in KiCad
"""
import re
import sys
from fractions import Fraction as F

MILLI = {"p": F(1, 10**12), "n": F(1, 10**9), "u": F(1, 10**6), "m": F(1, 1000), "": F(1), "R": F(1), "k": F(1000), "K": F(1000), "M": F(10**6)}
SIGN = {"R": "mRkKM", "C": "pnum", "L": "num"}
SIZES = "0201 0402 0603 0805 1206 1210 2010 2512".split()


def refs(old, parts, fixed):
    """the reference of each part, and the list afterwards; the list holds each reference once and each part once"""
    parts, rows = [p.split(":") for p in parts], dict(x.split(":") for x in old)
    here, wish = {p for p, _ in parts}, [x.split("=") for x in fixed]
    for p, ref in wish:
        if p not in here or not re.fullmatch("[A-Z]+[1-9][0-9]*", ref) or [r for _, r in wish].count(ref) > 1 or [q for q, _ in wish].count(p) > 1:
            return "C53120 " + ref
    for p, ref in wish:                                              # a line of the board goes before the list
        owner = rows.get(ref, "-")
        if owner != p and owner in here and owner not in dict(wish):
            return "C53120 " + ref
    for p, ref in wish:
        rows.update({r: "-" for r, q in rows.items() if q == p})     # the number that it had is used up
    rows.update({ref: p for p, ref in wish})
    for p, letter in parts:
        if p not in rows.values():
            used = [int(m[1]) for m in (re.fullmatch(letter + "([0-9]+)", r) for r in rows) if m]
            rows[letter + str(max(used, default=0) + 1)] = p
    mine = {p: r for r, p in rows.items()}
    return "%s | %s" % (" ".join("%s=%s" % (p, mine[p]) for p, _ in parts), " ".join("%s:%s" % x for x in rows.items()))


def join(one, two):
    rows = list(dict.fromkeys(one + two))
    for k in (0, 1):
        names = [r.split(":")[k] for r in rows]
        bad = [n for n in names if names.count(n) > 1 and n != "-"]
        if bad:
            return "C53120 " + bad[0]
    return " ".join(rows)


def value(kind, text):
    """a number with its multiplier, which may take the place of the point; then a tolerance, a voltage, a size, the class of a ceramic"""
    lo = None
    tolerance, volts = None, None
    for k, w in enumerate(text.replace("\u00b5", "u").replace("\u03bc", "u").replace("\u03a9", "ohm").replace("\u2126", "ohm").split()):
        if k == 0:
            unit = {"R": "(?:ohm)?", "C": "F?", "L": "H?"}[kind]
            m = re.fullmatch("([0-9]+(?:[.][0-9]+)?)([%s]?)%s" % (SIGN[kind], unit), w) or re.fullmatch("([0-9]+)([%s])([0-9]+)%s" % (SIGN[kind], unit), w)
            if not m or kind != "R" and not m[2]:                    # `100` on a capacitor: nobody knows of what
                return "unreadable"
            lo = F(m[1] + ("." + m[3] if m.re.groups == 3 else "")) * MILLI[m[2]]
            if lo == 0 and kind != "R":
                return "unreadable"
        elif re.fullmatch("[0-9]+(?:[.][0-9]+)?%", w) and tolerance is None and F(w[:-1]) < 100:
            tolerance = F(w[:-1]) / 100
        elif re.fullmatch("[0-9]+(?:[.][0-9]+)?V", w) and volts is None:
            volts = F(w[:-1])
        elif w not in SIZES and not re.fullmatch("[XYZ][4-8][PRSTUV]|C0G|NP0", w):
            return "unreadable"
    if lo is None:
        return "unreadable"
    t = tolerance if tolerance is not None else F(5 if kind == "R" else 20, 100)
    return "%g %g" % (lo * (1 - t), lo * (1 + t)) + (" %gV" % volts if volts is not None else "") + " assumed" * (tolerance is None and lo > 0)


def names(some):
    """small letters; `p` and `m` for a sign in front; `_` for what a name cannot have; a number behind one that is taken"""
    out, want = [], []
    for n in some:
        n = re.sub("^/+", "", n)
        n = re.sub("[^a-z0-9_]", "_", re.sub("^-", "m", re.sub("^[+]", "p", n)).lower())
        want.append("n" + n if not re.match("[a-z]", n) else n)
    for n in want:
        k, x = 1, n
        while x in out or k > 1 and x in want:
            k, x = k + 1, "%s_%d" % (n, k + 1)
        out.append(x)
    return " ".join(out)


def answer(line):
    what, _, rest = line.partition(" ")
    if what == "refs":
        return refs(*[x.split() for x in rest.split("|")])
    if what == "join":
        return join(*[x.split() for x in rest.split("|")])
    return value(*rest.partition(" ")[::2]) if what == "value" else names(rest.split())


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    bad = n = 0
    for line in re.sub(r"\\u([0-9a-f]{4})", lambda m: chr(int(m[1], 16)), open(sys.argv[-1], encoding="utf-8").read()).splitlines():
        if line.strip() and line[0] != "#":
            ask, _, want = line.partition(" => ")
            got, n = answer(ask), n + 1
            if "--check" not in sys.argv or got != want:
                bad += 1
                print(ask + " => " + got)
    if "--check" in sys.argv:
        print("%d lines, %d differ" % (n, bad))
        sys.exit(bool(bad))


if __name__ == "__main__":
    main()
