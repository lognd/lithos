#!/usr/bin/env python3
"""Second program for the printing of chapter 4a. It makes no text. It reads the text that the reference makes, as a person does, and asks what the chapter promises:
the number is the nearest one with these digits, of two the one farther from zero; the bound covers all that the true value can be, and a bound one smaller does not;
it has two digits at most, and with one digit more it would have three; without a bound neighbouring counts can be told apart; no text is longer than the report says.
  random  <seed> <n>      types, units, bounds and values at random
  whole   <seed> <n>      n types of 8 or 10 bits with every one of their values: some text has the greatest length, or one byte less
usage: python3 -I printed_attack.py random|whole <seed> <n> [a wrong version of printed.py]"""
import importlib.util
import os
import random
import re
import sys
from collections import Counter
from decimal import ROUND_HALF_UP, Decimal, localcontext
from fractions import Fraction as Q

HERE = os.path.dirname(os.path.abspath(__file__))
SIZE = {"mV": Q(1, 1000), "V": Q(1), "uV": Q(1, 10 ** 6), "kV": Q(1000)}


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def draw(r, bits=None):
    """a type with a bound or none, the unit and the digits that the text asks for"""
    n = bits or r.choice([8, 10, 16, 16, 24, 32])
    signed, frac = r.random() < .5, r.choice([0, 0, 0, 1, 2, 4, 8, 11]) if (bits or n) >= 12 else r.choice([0, 0, 0, 1, 3, 7])
    short = not bits and r.random() < .05                             # up to 7.9, with a bound near 99: it ends one digit earlier, and 7.9 becomes 10
    if short: n, signed, frac = r.choice([(8, False, 5), (8, True, 4), (10, False, 7), (10, True, 6)])
    base = "%s%d" % ("i" if signed else "u", n)
    lo, hi = (-2 ** (n - 1), 2 ** (n - 1) - 1) if signed else (0, 2 ** n - 1)
    unit = r.choice(["mV", "V", "V", "mV", "uV"])
    step = SIZE[unit] / 2 ** frac
    text = "%s<%s>" % (unit, "fixed<%s, frac: %d>" % (base, frac) if frac else base)
    a = b = Q(0)
    if r.random() < .7:
        a = Q(r.choice([0, 1, 3, 9, 10, 74, 99, 100, 101, r.randrange(1, 5000)]), r.choice([1, 1, 2, 10])) * SIZE[unit] * r.choice([Q(1), Q(1, 100)])
        b = Q(r.choice([0, 0, 1, 13, 50]), 1000)
        if short: a, b = Q(r.randrange(980, 994), 10) * SIZE[unit], Q(0)
        text += " +/- (%sV, %s%%)" % (Decimal(a.numerator) / Decimal(a.denominator), Decimal(b.numerator * 100) / Decimal(b.denominator))
    out = r.choice([None, None, "mV", "V"])
    places = r.choice([None, None, None, 0, 1, 2, 3, 6])
    return text, lo, hi, step, a, b, unit, out, places


def ask(t, text, x, bad, line):
    """what the chapter promises of one text"""
    _, _, _, step, a, b, unit, out, places = t
    say = lambda why: bad.append("%s: %r: %s" % (line, text, why)) or True
    m = re.fullmatch(r"(-?)(\d+)(?:\.(\d+))?(?: \+/- (\d+)(?:\.(\d+))?)? (\w+)", text)
    if not m or m[6] != (out or unit): return say("no number, bound and unit")
    size, bound = SIZE[out or unit], a + b * abs(x)
    seen = len(m[3] or "")
    p = Q(int(m[2] + (m[3] or "")), 10 ** seen) * (-1 if m[1] else 1)
    if m[1] and not p: return say("a minus sign and nothing behind it")
    if (a or b) != bool(m[4]) and bool(a or b) != bool(m[4]): return say("a bound that is missing, or one that is not there")
    x, bound, step = x / size, bound / size, step / size
    if m[4]:
        if len(m[5] or "") != seen: return say("the value and the bound end at different digits")
        q = Q(int(m[4] + (m[5] or "")), 10 ** seen)
    fine = next(k for k in range(5) if Q(1, 10 ** k) <= step or k == 4)      # neighbouring counts can be told apart, or there are four digits
    def number(k):
        """the nearest number with k digits, by the decimal arithmetic of Python"""
        with localcontext() as c:
            c.prec = 80
            d = Decimal(abs(x).numerator) / Decimal(abs(x).denominator)
            return Q(d.quantize(Decimal(1).scaleb(-k), rounding=ROUND_HALF_UP)) * (-1 if x < 0 else 1)
    def least(k):
        """the least bound with k digits that covers the true value"""
        u, need = Q(10) ** -k, max(x + bound - number(k), number(k) - (x - bound))
        return -(-need // u) * u
    if places is not None: k = places
    elif not m[4]: k = fine
    else: k = next(k for k in range(fine, -30, -1) if least(k) / Q(10) ** -k <= 99)
    if seen != max(k, 0): return say("%d digits behind the point, and %d are right" % (seen, max(k, 0)))
    if p != number(k): return say("the nearest is %s" % number(k))
    if m[4]:
        if not (p - q <= x - bound and x + bound <= p + q): return say("the true value can lie outside")
        if q != least(k): return say("a smaller bound is enough")
        if places is None and len(str(int(q / Q(10) ** -k))) > 2: return say("more than two digits")
    return False


def main():
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "printed.py"))
    mode, r, n = sys.argv[1], random.Random(int(sys.argv[2])), int(sys.argv[3])
    out, bad, slack = Counter(), [], Counter()
    for _ in range(n):
        t = draw(r, r.choice([8, 10]) if mode == "whole" else None)
        name, form = t[0], "" if t[7] is None and t[8] is None else ":" + (".%d" % t[8] if t[8] is not None else "") + (t[7] or "")
        try: h = ref.Hole("v", ".%d" % t[8] if t[8] is not None else None, t[7], ref.lines.names_of("v: " + name, ref))
        except ref.lines.No as no:
            out["refused %s" % no.args[0]] += 1
            continue
        counts = range(t[1], t[2] + 1) if mode == "whole" else [t[1], t[2], 0] + [r.randrange(t[1], t[2] + 1) for _ in range(3)] + [r.randrange(max(t[1], -50), 50) for _ in range(2)]
        most = 0
        for c in counts:
            text = h.text(c)
            most = max(most, len(text))
            if ask(t, text, c * t[3], bad, "v: %s, {v%s}, count %d" % (name, form, c)): break
            out["texts"] += 1
        if most > h.longest(): bad.append("v: %s, {v%s}: %d bytes, and the report says at most %d" % (name, form, most, h.longest()))
        if mode == "whole":
            slack[h.longest() - most] += 1
            if h.longest() - most > 2: bad.append("v: %s, {v%s}: at most %d bytes, and the longest has %d" % (name, form, h.longest(), most))
    # f32: the exact value, by the decimal arithmetic
    if mode == "random":
        import struct
        for _ in range(n // 4):
            k = r.randrange(0, 10)
            x = struct.unpack("f", struct.pack("I", r.getrandbits(32)))[0] if r.random() < .5 else struct.unpack("f", struct.pack("f", r.choice([r.uniform(-10, 10), r.randrange(-4000, 4000) / 256, r.uniform(-1e6, 1e6)])))[0]
            if x != x or abs(x) == float("inf"): continue
            h = ref.Hole("x", ".%d" % k, None, ref.lines.names_of("x: f32", ref))
            with localcontext() as c:
                c.prec = 200
                d = Decimal(abs(x)).quantize(Decimal(1).scaleb(-k), rounding=ROUND_HALF_UP)
            want, got = ("-" if x < 0 and d else "") + "{:f}".format(d), h.text(Q(x))
            if got != want: bad.append("%r with %d digits: %s, and by decimals %s" % (x, k, got, want))
            if len(got) > h.longest(): bad.append("%r: longer than %d" % (x, h.longest()))
            out["f32"] += 1
    print(", ".join("%d %s" % (v, k) for k, v in out.most_common()), "; bytes that the report says too many: %s" % dict(slack) if slack else "")
    for x in sorted(bad, key=len)[:int(os.environ.get("SHOW", 5))]: print(x)
    print("%s %d wrong %d" % (mode, n, len(bad)))
    sys.exit(bool(bad))


main()
