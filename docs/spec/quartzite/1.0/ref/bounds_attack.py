#!/usr/bin/env python3
"""Second program for chapter 4a. It knows no rule about bounds. It draws numbers, and true values as far from them as their bounds allow, computes the line with
both, once with every rounding and once without any, and holds the distance of the two results against the bound that the reference states.
  lines   <seed> <n>      random lines; every end is above or below the true result, and no further away than the bound and one step
  counts  <seed> <n>      an end against a constant: the one comparison that the reference states, at every count near its turning point
usage: python3 -I bounds_attack.py lines|counts <seed> <n> [a wrong version of bounds.py]"""
import importlib.util
import os
import random
import re
import sys
from collections import Counter
from fractions import Fraction as Q
from math import ceil, floor

HERE = os.path.dirname(os.path.abspath(__file__))
NEAR = {".round": lambda v: floor(v + Q(1, 2)) if v >= 0 else -floor(Q(1, 2) - v), ".floor": floor, ".ceil": ceil, ".trunc": lambda v: floor(v) if v >= 0 else ceil(v)}
TYPES = [("mV<u8>", Q(1, 1000), 0, 255), ("V<i8>", Q(1), -128, 127), ("mV<i16>", Q(1, 1000), -32768, 32767), ("V<int<0..=30>>", Q(1), 0, 30), ("V<fixed<i16, frac: 8>>", Q(1, 256), -32768, 32767),
         ("mV<int<-5..=5>>", Q(1, 1000), -5, 5), ("V<fixed<u8, frac: 4>>", Q(1, 16), 0, 255)]
PLAIN = [("u8", Q(1), 0, 255), ("i8", Q(1), -128, 127), ("int<1..=9>", Q(1), 1, 9), ("fixed<i8, frac: 7>", Q(1, 128), -128, 127), ("int<-7..=-2>", Q(1), -7, -2)]


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def number(v):
    """an exact decimal, or a fraction"""
    k = next((k for k in range(12) if (v * 10 ** k).denominator == 1), None)
    return "%s" % v if k is None or k == 0 else ("-" if v < 0 else "") + ("%0*d" % (k + 1, abs(v * 10 ** k)))[:-k] + "." + ("%0*d" % (k, abs(v * 10 ** k)))[-k:]


class Line:
    def __init__(self, r):
        self.r, self.names = r, []

    def name(self, volts=True):
        r = self.r
        if len(self.names) > 3: return self.const(volts)
        t, step, lo, hi = r.choice(TYPES if volts else PLAIN)
        band, text = None, ""
        if r.random() < (.75 if volts else .1):
            a, b = r.choice([(0, 0), (1, 0), (3, 0), (0, 1), (2, 3), (Q(1, 2), 5), (7, 10)])
            band = Q(a) * step, Q(b, 100)
            text = " +/- (%s%s, %s%%)" % (number(band[0] * 1000 if volts else band[0]), "mV" if volts else "", number(band[1] * 100))
        self.names.append((t + text, step, lo, hi, band))
        return ("name", len(self.names) - 1)

    def const(self, volts=True):
        v = self.r.choice([Q(0), Q(1), Q(5), Q(-3), Q(1, 2), Q(33, 10), Q(12)])
        return ("const", v, volts)

    def tree(self, deep, volts=True):
        r = self.r
        if volts and deep and r.random() < .06: return ("+", *(("-", ("const", Q(r.choice([2, 5, 30])), True), self.name(True)) for _ in "vw"))
        if volts and r.random() < .15: return (r.choice("+-"), self.const(volts), self.name(volts))      # a share that counts from another value
        if not deep or r.random() < .2: return self.name(volts) if r.random() < .8 else self.const(volts)
        op = r.choice(["+", "+", "-", "-", "*", "*", "/", "min", "max", "clamp", "neg", "abs", "if", "to", "to", "over"])
        sub = lambda: self.tree(deep - 1, volts)
        if op in ("+", "-", "min", "max", "if"): return (op, sub(), sub())
        if op == "clamp": return (op, sub(), Q(-1), r.choice([Q(1), Q(4)]), volts)
        if op == "*": return (op, sub(), self.tree(0, False)) if r.random() < .8 else (op, self.tree(0, False), sub())
        if op == "/": return (op, sub(), r.choice([Q(2), Q(-4), Q(3), Q(1, 8)]))
        if op == "to" and volts:
            t = r.choice(TYPES)
            return (op, sub(), t, r.choice(list(NEAR)), r.choice(["", ".sat", ".sat"]))
        if op == "over" and volts:
            self.names.append(r.choice([("int<1..=9>", Q(1), 1, 9, None), ("int<-7..=-2>", Q(1), -7, -2, None), ("fixed<int<3..=40>, frac: 4>", Q(1, 16), 3, 40, None)]))
            by = ("name", len(self.names) - 1)
            return (op, sub(), by, r.choice(TYPES), r.choice(list(NEAR)))
        return (op, sub()) if op in ("neg", "abs") else self.name(volts)

    def text(self, t):
        op, f = t[0], self.text
        if op == "name": return "x%d" % t[1]
        if op == "const": return "(%s%s)" % (number(t[1]), "V" if t[2] else "") if t[1] < 0 else number(t[1]) + ("V" if t[2] else "")
        if op in ("min", "max"): return "%s(%s, %s)" % (op, f(t[1]), f(t[2]))
        if op == "clamp": return "clamp(%s, %s%s, %s%s)" % (f(t[1]), number(t[2]), "V" if t[4] else "", number(t[3]), "V" if t[4] else "")
        if op == "if": return "(if c { %s } else { %s })" % (f(t[1]), f(t[2]))
        if op == "neg": return "(-(%s))" % f(t[1])
        if op == "abs": return "abs(%s)" % f(t[1])
        if op == "/": return "(%s / (%s))" % (f(t[1]), number(t[2]))
        if op == "to": return "(%s).to(%s, %s%s)" % (f(t[1]), t[2][0], t[3], ", " + t[4] if t[4] else "")
        if op == "over": return "(%s / %s).to(%s, %s, .sat)" % (f(t[1]), f(t[2]), t[3][0], t[4])
        return "(%s %s %s)" % (f(t[1]), op, f(t[2]))


def bounded(t, names):
    return any(bounded(z, names) for z in t[1:] if isinstance(z, tuple) and isinstance(z[0], str) and z[0] in KINDS) if t[0] != "name" else names[t[1]][4] is not None


KINDS = "+ - * / min max clamp neg abs if to over name const".split()


def compute(t, x, c, rounds, names=()):
    """the value of a line; without its roundings a `.to` of a number with a bound only holds it inside the type"""
    op, g = t[0], lambda k: compute(t[k], x, c, rounds, names)
    if op == "name": return x[t[1]]
    if op == "const": return t[1]
    if op == "if": return g(1) if c else g(2)
    if op in ("to", "over"):
        _, step, lo, hi = t[2] if op == "to" else t[3]
        v = g(1) if op == "to" else g(1) / g(2)
        if rounds or not bounded(t, names): v = NEAR[t[3] if op == "to" else t[4]](v / step) * step
        return min(max(v, lo * step), hi * step)
    a = g(1)
    if op == "neg": return -a
    if op == "abs": return abs(a)
    if op == "clamp": return min(max(a, t[2]), t[3])
    if op == "/": return a / t[2]
    b = g(2)
    return a + b if op == "+" else a - b if op == "-" else a * b if op == "*" else min(a, b) if op == "min" else max(a, b)


def lines_(ref, seed, n):
    r, out, bad, near = random.Random(seed), Counter(), [], [0, 0]
    for _ in range(n):
        line = Line(r)
        t = line.tree(r.choice([1, 2, 2, 3]))
        body, names = line.text(t), ", ".join(["x%d: %s" % (k, z[0]) for k, z in enumerate(line.names)] + ["c: bool"])
        try: m = ref.law(ref.lines.Parser(body).whole(), ref.lines.names_of(names, ref), [])
        except ref.lines.No as no:
            out["refused %s" % no.args[0]] += 1
            continue
        if m.how == "over": continue
        out["with a bound" if m.band and any(m.band) else "without a bound"] += 1
        reached = Q(0)
        for k in range(12):
            counts = [r.choice([z[2], z[3], r.randrange(z[2], z[3] + 1)]) for z in line.names]
            x = [q * z[1] for q, z in zip(counts, line.names)]
            true = [v + (z[4][0] + z[4][1] * abs(v)) * (r.choice([-1, 1]) if k % 3 else Q(r.randrange(-100, 101), 100)) if z[4] else v for v, z in zip(x, line.names)]
            c = r.random() < .5
            v, w = compute(t, x, c, True), compute(t, true, c, False, line.names)
            env = dict({"x%d" % i: q for i, q in enumerate(counts)}, c=c)
            y = m.at(env) * m.unit
            if y != v: bad.append("%s ; %s: %s, computed %s" % (names, body, y, v)); break
            e = ref.bound(m.band, y) if m.band else Q(0)
            if abs(w - v) > e: bad.append("%s ; %s ; counts %s: %s from %s, and the bound is %s" % (names, body, counts, abs(w - v), v, e)); break
            if e: reached = max(reached, abs(w - v) / e)
            if m.band and m.how != "const":
                try: hi, lo = (ref.end(m, up).at(env) * m.unit for up in (True, False))
                except ref.lines.No: continue
                if not (hi - m.unit < y + e <= hi and lo <= y - e < lo + m.unit): bad.append("%s ; %s: the ends %s and %s of %s +/- %s" % (names, body, lo, hi, y, e)); break
        near[0] += reached > Q(9, 10); near[1] += bool(m.band and any(m.band))
    out["whose bound is reached to nine tenths in twelve draws"] = near[0]
    return out, bad


def counts_(ref, seed, n):
    """the comparison that the reference states against the definition of an end, at each count near its turning point"""
    r, out, bad = random.Random(seed), Counter(), []
    ops = {"<": lambda a, b: a < b, ">": lambda a, b: a > b, "<=": lambda a, b: a <= b, ">=": lambda a, b: a >= b}
    for _ in range(n):
        step, a, b = Q(1, 1000), Q(r.randrange(0, 90), 1000), Q(r.randrange(0, 50), 1000)
        p, d = r.choice([Q(1), Q(1), Q(1), Q(-1), Q(2), Q(-3), Q(1, 2)]), Q(r.randrange(-50, 50), 10)
        up, op, limit = r.random() < .5, r.choice(list(ops)), Q(r.randrange(-60000, 60000), 1000)
        body = "(%s * v + (%sV))%s %s (%sV)" % (number(p) if p > 0 else "(%s)" % number(p), number(d), ".hi" if up else ".lo", op, number(limit))
        try: m = ref.law(ref.lines.Parser(body).whole(), ref.lines.names_of("v: mV<i16> +/- (%sV, %s%%)" % (number(a), number(b * 100)), ref), [])
        except ref.lines.No as no: out["refused %s" % no.args[0]] += 1; continue
        say = re.fullmatch(r"v (<|>=) (-?\d+)", m.say or "")
        if not say: bad.append("%s: nothing is stated" % body); continue
        sign, k = say[1], int(say[2])
        for c in range(k - 40, k + 41):
            if not -32768 <= c <= 32767: continue
            v = c * step
            y, e = p * v + d, abs(p) * (a + b * abs(v))
            unit = Q(1, 1000) * Q(abs(p)) if d % (abs(p) * step) == 0 else None
            if unit is None: break
            end = ceil((y + e) / unit) * unit if up else floor((y - e) / unit) * unit
            if ops[op](end, limit) != (c < k if sign == "<" else c >= k): bad.append("%s with +/- (%s, %s) at %d: %s stated" % (body, a, b, c, m.say)); break
        out["comparisons"] += 1
    return out, bad


def main():
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "bounds.py"))
    out, bad = {"lines": lines_, "counts": counts_}[sys.argv[1]](ref, int(sys.argv[2]), int(sys.argv[3]))
    for k, v in sorted(out.items(), key=lambda z: -z[1]): print("%7d %s" % (v, k))
    for x in sorted(bad, key=len)[:int(os.environ.get("SHOW", 5))]: print(x)
    print("%s %s wrong %d" % (sys.argv[1], sys.argv[3], len(bad)))
    sys.exit(bool(bad))


main()
