#!/usr/bin/env python3
"""Wrong versions of bounds.py and printed.py, one plausible mistake each: an attack has to see every one, and at least five answers of bounds.txt and
printed.txt together have to change. A version marked `answers` changes only what is refused, not what an accepted line means.
usage: python3 -I bounds_wrong.py [first] [last]"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
B, P = "bounds.py", "printed.py"
WRONG = [
    (B, "the share is forgotten", "    return a + b * abs(x - z)\n", "    return a\n"),
    (B, "an end is rounded to the nearest step", "f = (lambda v: ceil(v + bound(", "f = (lambda v: round(v + bound("),
    (B, "the lower end is rounded to the inside", "(lambda v: floor(v - bound(", "(lambda v: ceil(v - bound("),
    (B, "the bound of a difference is the difference", "else (E[0] + E[1], Q(0), Q(0))\n    elif op in (\"*\"", "else (abs(E[0] - E[1]), Q(0), Q(0))\n    elif op in (\"*\""),
    (B, "two shares add up on both sides of zero", "and side(x) and side(x) == sign * side(y) else", "else"),
    (B, "of two shares the smaller one counts", "(a + c, max(b, d), z + sign * w)", "(a + c, min(b, d), z + sign * w)"),
    (B, "the share of a sum counts from zero", "(a + c, max(b, d), z + sign * w)", "(a + c, max(b, d), Q(0))"),
    (B, "a constant does not move the zero of the share", "r.band = (p, q, z + k) if op == \"+\" else (p, q, z - k) if c is y else (p, q, k - z)", "r.band = (p, q, z)"),
    (B, "a constant minus a number leaves the zero where it is", "else (p, q, k - z)", "else (p, q, z)"),
    (B, "a factor does not scale the fixed part", "zip((abs(k), 1, k), v.band)", "zip((1, 1, k), v.band)"),
    (B, "a product forgets that both can be wrong at once", "(size(x) * c * (1 + b) + size(y) * a * (1 + d) + a * c, b + d + b * d, Q(0))", "(size(x) * c + size(y) * a, b + d, Q(0))"),
    (B, "the bounds of a product are added", "(size(x) * c * (1 + b) + size(y) * a * (1 + d) + a * c, b + d + b * d, Q(0))", "(a + c, b + d, Q(0))"),
    (B, "what is rounded does not join the bound", "n.band = (a + lost * (1 + b), b, z)", "n.band = (a, b, z)"),
    (B, "every rounding loses half a step", "t.unit / 2 if r == \".round\" else t.unit", "t.unit / 2"),
    (B, "of two bounds the smaller one counts", "x.band == y.band else (max(E), Q(0), Q(0))", "x.band == y.band else (min(E), Q(0), Q(0))"),
    (B, "a quotient keeps the fixed part of what is divided", "flat(x)[0] / (whole.gap(y) * y.unit)", "flat(x)[0]"),
    (B, "a number beside exact ones has the greatest bound of its type", "some[0] if len(some) == 1 or some", "some[0] if some", "answers"),
    (B, "the absolute value keeps a share that counts from elsewhere", "r.band = (*flat(x), Q(0))", "r.band = x.band"),
    (B, "a comparison turns one count too late", "\"<\" if first else \">=\", hi)", "\"<\" if first else \">=\", hi + 1)"),
    (B, "a bound is dropped at a store", "    if x.band and not t.band and op != \".to\": held(x, op)\n", "", "answers"),
    (B, "a declared bound may be too small", "and bound(n.band, v) > bound(t.band, v):", "and False:", "answers"),
    (B, "a declared bound is compared at the upper end alone", "for v in (n.lo * n.unit, n.hi * n.unit, z, t.band[2]):", "for v in (n.hi * n.unit,):", "answers"),
    (B, "a comparison without an end is taken", "            if z.kind != BOOL and z.band: raise No(\"R25406\"", "            if False: raise No(\"R25406\"", "answers"),
    (B, "an end stands inside a larger expression", "    if any(isinstance(m, Node) and m.op in ENDS for m in n.a): raise", "    if False: raise", "answers"),
    (P, "a half goes up, below zero too", "    return whole.ROUND[\".round\"](v)\n", "    return floor(v + Q(1, 2))\n"),
    (P, "a half goes to the even digit", "    return whole.ROUND[\".round\"](v)\n", "    return round(v)\n"),
    (P, "the bound is rounded to nearest", "q = ceil(e * ten + abs(v * ten - p))", "q = round_(e * ten + abs(v * ten - p))"),
    (P, "the bound knows nothing of the rounded value", "q = ceil(e * ten + abs(v * ten - p))", "q = ceil(e * ten)"),
    (P, "the bound has three digits", "if not self.band or q < 100 or not self.free: break", "if not self.band or q < 1000 or not self.free: break"),
    (P, "the bound has one digit", "if not self.band or q < 100 or not self.free: break", "if not self.band or q < 10 or not self.free: break"),
    (P, "a small number below zero is -0", "        return digits(p, k) + (", "        return \"-\" * (p == 0 and v < 0) + digits(p, k) + ("),
    (P, "the digits stop one before the step", "else lambda k: Q(1, 10 ** k) <= step", "else lambda k: Q(1, 10 ** k) <= step * 10"),
    (P, "zeros in front of the point are left out", "    s = s + \"0\" * -d if d < 0 and p else s\n", ""),
    (P, "the greatest length forgets the minus sign", "for z in (x.lo, x.hi))", "for z in (abs(x.lo), abs(x.hi)))"),
    (P, "another unit divides where it should multiply", "        v, k = count * self.x.unit / self.size, self.k\n", "        v, k = count * self.x.unit * self.size, self.k\n"),
    (P, "a number that ends one digit earlier is never longer", "long = max(long, number(k) + 5", "long = max(long, number(max(k, 0)) + 5"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    for k, (where, name, old, new, *mark) in enumerate(WRONG):
        if not first <= k <= last: continue
        work = os.path.join(HERE, "wrong_bounds_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in ("lines.py", "number_law.py", "floats.py", "quantities.py", B, P): shutil.copy(os.path.join(HERE, f), work)
        path = os.path.join(work, where)
        source = open(path).read()
        assert source.count(old) == 1, (name, source.count(old))
        open(path, "w").write(source.replace(old, new))
        differ = seen = 0
        for f in (B, P):
            got = subprocess.run([sys.executable, "-I", os.path.join(work, f), "--check", os.path.join(HERE, f[:-2] + "txt")], capture_output=True, text=True)
            differ += int((re.search(r"(\d+) differ", got.stdout) or [0, 999])[1])
        for attack, mode, n in (("bounds", "lines", "3000"), ("bounds", "counts", "200"), ("printed", "random", "1500"), ("printed", "whole", "4")):
            if attack != where[:-3]: continue
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, attack + "_attack.py"), mode, str(300 + k), n, os.path.join(work, where)], capture_output=True, text=True)
            seen += int((re.search(r"wrong (\d+)", got.stdout) or [0, 1 if got.stderr else 0])[1])
        bad = differ < 5 or seen < 1 and "answers" not in mark
        blind += bad
        print("%-62s attack %s, answers %s%s" % (name, seen, differ, "   <<<" if bad else ""), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
