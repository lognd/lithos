#!/usr/bin/env python3
"""Random programs with `f32` for floats.py, run on the floating point unit of this machine by floats_attack.c.
The values have to lie in the range that the reference gives, to reach its ends where each name stands once, and to be the values that the
reference gives. Then the accepted programs run on three machines that chapter 3 does not allow: each has to break a range.
usage: gcc -O2 -ffp-contract=off -o floats_attack floats_attack.c -lm
       python3 -I floats_attack.py <seed> <programs> [a wrong version of floats.py]"""
import importlib.util
import os
import random
import re
import subprocess
import sys
from collections import Counter
from fractions import Fraction as Q
from struct import pack, unpack

HERE = os.path.dirname(os.path.abspath(__file__))
OPS = ["name", "const", "+", "-", "*", "/", "neg", "abs", "min", "max", "clamp", "if", "sqrt", "from", "to f32", "to int"]
WHY = {"R25001": 4 | 8, "Q45301": 1, "R25414": 2, "Q25504": 16}
ROUNDS, RANGES = ["", ".round", ".floor", ".ceil", ".trunc"], ["", ".sat", ".trap", ".check"]
ENDS = ["0", "1", "-1", "4", "-4", "10", "100", "0.1", "-0.1", "0.3", "1.3", "0.5", "3.3", "1e-38", "1.2e-38", "1.5e-38", "2e-38", "1.4e-45", "1e-40", "-1e-40", "1e38", "3e38",
        "-3e38", "1.7e38", "16777216", "16777215", "1e19", "1.8446744e19", "1e-20", "3.14159", "0.333333333", "1e10", "7", "-20", "0.02", "2.5e-3"]


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def f32(s):
    """the f32 of a decimal, by the library"""
    if "inf" in str(s): return float(s)
    try: return unpack("<f", pack("<f", float(s)))[0] + 0.0
    except OverflowError: return float("inf") if float(s) > 0 else float("-inf")


def bits(x):
    return unpack("<I", pack("<f", x))[0]


class Maker:
    def __init__(self, r):
        self.r, self.names = r, []

    def add(self, **n):
        n.update(name="abcdef"[len(self.names)])
        self.names.append(n)
        return len(self.names) - 1

    def number(self):
        r = self.r
        if r.random() < .6: return r.choice(ENDS)
        return "%s%.*e" % (r.choice(["", "-"]), r.randrange(8), r.uniform(1, 10) * 10.0 ** r.choice([0, 0, 0, 1, 2, -1, -2, -3, 7, r.randrange(-44, 38)]))

    def name(self):
        r = self.r
        if self.names and (r.random() < .12 or len(self.names) > 3):
            same = [k for k, n in enumerate(self.names) if not n["int"]]
            if same: return ("name", r.choice(same))
        if len(self.names) > 4: return self.const()
        if r.random() < .12: return ("name", self.add(text="f32", lo=-f32("3.4028235e38"), hi=f32("3.4028235e38"), int=0))
        lo, hi = sorted((self.number(), self.number()), key=f32)
        if f32(lo) <= 0 < f32(hi) and r.random() < .3: lo = "1.4e-45"                                  # what a test `x > 0` leaves
        return ("name", self.add(text="f32<%s..=%s>" % (lo, hi), lo=f32(lo), hi=f32(hi), int=0))

    def const(self):
        s = self.number()
        return ("const", s) if abs(f32(s)) != float("inf") else ("const", "1")

    def whole(self):
        """a whole number or a fixed point number made an f32"""
        r = self.r
        if len(self.names) > 4: return self.const()
        n, signed, kind = r.choice([8, 16, 24, 25, 32, 48, 63, 64]), r.random() < .5, r.random()
        lo, hi = (-2 ** (n - 1), 2 ** (n - 1) - 1) if signed else (0, 2 ** n - 1)
        word, frac, dec = "%s%d" % ("i" if signed else "u", n), 0, 1
        if kind < .3:
            frac = r.choice([1, 4, 11, n - 1])
            word = "fixed<%s, frac: %d>" % (word, frac)
        elif kind < .4 and n <= 24: word, dec = "Duty", 10000
        if dec > 1: lo, hi = 0, 10000
        k = self.add(text=word, lo=lo, hi=hi, int=1, unit=Q(1, 2 ** frac * dec))
        return ("from", k, frac, dec, r.random() < .85)

    def tree(self, depth):
        r = self.r
        if not depth or r.random() < .12: return r.choice([self.name, self.name, self.name, self.const, self.whole])()
        op, sub = r.choice(["+", "+", "-", "-", "*", "*", "/", "/", "neg", "abs", "min", "max", "clamp", "if", "sqrt", "square"]), lambda: self.tree(depth - 1)
        if op == "square":
            x = self.name()
            return ("*", x, x) if x[0] == "name" else x
        if op in ("+", "-", "*", "/", "min", "max"): return (op, sub(), sub())
        if op == "clamp": return (op, sub(), *sorted((self.const(), self.const()), key=lambda c: f32(c[1])))
        if op == "if":
            lo, hi = sorted((-abs(f32(self.number())) - 1e-30, abs(f32(self.number())) + 1e-30))
            c = self.add(text="f32<%s..=%s>" % ("%.9g" % f32(max(lo, -3e38)), "%.9g" % f32(min(hi, 3e38))), lo=f32("%.9g" % f32(max(lo, -3e38))), hi=f32("%.9g" % f32(min(hi, 3e38))), int=0) if len(self.names) < 5 else None
            return (op, ("name", c), sub(), sub()) if c is not None else sub()
        if op == "sqrt" and r.random() < .7: return (op, ("abs", sub()))
        return (op, sub())


def text(t, n):
    op = t[0]
    if op == "name": return n[t[1]]["name"]
    if op == "const": return "(%s)" % t[1] if t[1][0] == "-" else t[1]
    if op == "from": return ("(%s / 100%%).to(f32%s)" if n[t[1]]["text"] == "Duty" else "%s.to(f32%s)") % (n[t[1]]["name"], ", .round" if t[4] else "")
    if op == "neg": return "(-%s)" % text(t[1], n)
    if op == "if": return "(if %s > 0 { %s } else { %s })" % tuple(text(x, n) for x in t[1:])
    if op in ("abs", "min", "max", "clamp", "sqrt"): return "%s(%s)" % (op, ", ".join(text(x, n) for x in t[1:]))
    return "(%s %s %s)" % (text(t[1], n), op, text(t[2], n))


def parts(t):
    return [x for x in t[1:] if isinstance(x, tuple)]


def used(t):
    """the names of a tree; a name times itself counts once"""
    return [t[1]] if t[0] in ("name", "from") else used(t[1]) if t[0] == "*" and t[1] == t[2] and t[1][0] == "name" else [k for x in parts(t) for k in used(x)]


def pure(t):
    """a part without a name: the reference computes it exactly, and rounds once"""
    return bool(parts(t)) and (not used(t) or t[0] == "if" and not used(t[2]) + used(t[3]) or any(pure(x) for x in parts(t)))


def tight(t):
    return not (t[0] == "abs" and t[1][0] != "name") and all(tight(x) for x in parts(t))


def divisors(t):
    return [x for p in parts(t) for x in divisors(p)] + ([t[2]] if t[0] == "/" else [])


def postfix(t):
    row = lambda op, *a, b=0: [OPS.index(op), *(list(a) + [0] * 6)[:6], b]
    if t[0] == "name": return [row("name", t[1])]
    if t[0] == "const": return [row("const", b=bits(f32(t[1])))]
    if t[0] == "from": return [row("from", t[1], t[2], t[3], int(t[4]))]
    return [x for p in parts(t) for x in postfix(p)] + [row(t[0])]


def program(r, m):
    while True:
        k = Maker(r)
        alone = r.random() < .1                                      # one number, into an exact place
        t = k.name() if alone else k.tree(r.choice([1, 1, 2, 2, 3]))
        if not k.names or pure(t): continue
        n, body, end, sink = k.names, text(t, k.names), [], r.random() if not alone else .4
        lines = ", ".join("%s: %s" % (x["name"], x["text"]) for x in n)
        if sink < .5:
            try: first = sys.modules["lines"].judge("%s ; %s" % (lines, body), m)[0]
            except Exception as e: first = "stops"
            got = re.match(r"(\S+)\.\.=(\S+) f32", first)
            if sink < .3:
                lo, hi = sorted((k.number(), k.number()), key=f32) if not got or r.random() < .3 or "inf" in first else got.groups()
                if abs(f32(lo)) == float("inf") or abs(f32(hi)) == float("inf"): continue
                w = r.choice(RANGES)
                body, end = "(%s).to(f32<%s..=%s>%s)" % (body, lo, hi, ", " + w if w else ""), [[OPS.index("to f32"), bits(f32(lo)), bits(f32(hi)), RANGES.index(w), 0, 0, 0, 0]]
            else:
                name, lo, hi, d = r.choice([("u8", 0, 255, 1), ("i16", -32768, 32767, 1), ("u32", 0, 2 ** 32 - 1, 1), ("Duty", 0, 10000, 10000), ("fixed<i16, frac: 11>", -32768, 32767, 2048), ("int<-3..=5>", -3, 5, 1)])
                w, h = r.choice(RANGES), r.choice(ROUNDS[1:])
                if name == "Duty" and "inf" in first: name, lo, hi, d = "u8", 0, 255, 1
                if name == "Duty" and r.random() < .9: body += " * 100%"      # without it the place turns the number away
                body, end = "(%s).to(%s, %s%s)" % (body, name, h, ", " + w if w else ""), [[OPS.index("to int"), lo, hi, RANGES.index(w), ROUNDS.index(h), d, 0, 0]]
        env = []
        for x in n:
            if x["int"]:
                near = (2 * r.getrandbits(24) + 1 << r.randrange(40)) + r.choice([-1, 0, 1])                            # beside the middle of two f32
                env.append(r.choice([x["lo"], x["hi"], r.randrange(x["lo"], x["hi"] + 1), *[near, near, -near][:3 if x["lo"] <= -near and near <= x["hi"] else 2 if near <= x["hi"] else 0]]))
            elif end and end[0][0] == OPS.index("to int") and t[0] == "name" and r.random() < .7:
                v = f32("%.9g" % ((r.choice([0, r.randrange(-40, 400), r.randrange(2 ** 22, 2 ** 24)]) + r.choice([0, .5])) / end[0][5]))
                if r.random() < .3 and v: v = unpack("<f", pack("<I", bits(v) - 1))[0]                                  # just below a half
                env.append(min(max(v, x["lo"]), x["hi"]))
            else: env.append(r.choice([x["lo"], x["hi"], min(max(f32("%.*e" % (r.randrange(9), r.uniform(x["lo"] / 2, x["hi"] / 2) * 2)), x["lo"]), x["hi"])]))
        given = " ".join("%s=%s" % (x["name"], "%.9g" % v if not x["int"] else str(v * x["unit"])) for x, v in zip(n, env))
        line = "%s ; %s ; %s" % (lines, body, given)
        try: answer = sys.modules["lines"].judge(line, m)[0]
        except Exception as e: answer = "stops: %s" % e
        return dict(tree=t, names=n, line=line, answer=answer, env=env, ops=postfix(t) + end)


def compare(p, z, out):
    a, t, (seen, some, state, least, most, here) = p["answer"], p["tree"], z
    once = len(set(used(t))) == len(used(t)) and tight(t)
    if a[:5] == "stops": return "the reference stops"
    if re.fullmatch(r"[QR]\d{5}", a):
        if seen & WHY.get(a, 0) or a == "R25001" and re.search(r"\.(trap|check)", p["line"]) and not some: return out.update(["refused, and an input fails"])
        if seen: return out.update(["refused, and an input fails at another place before"])
        if a == "Q45301" and any(x[0] not in ("name", "const") for x in divisors(t)): return out.update(["cautious"])
        return "refused with %s, and no input fails" % a if a in WHY and once else out.update(["cautious" if a in WHY else "refused by its form"])
    if seen & ~4 or seen & 4 and "inf" not in a: return "accepted, and an input shows %d" % seen
    head, _, value = a.partition("; ")
    if not re.match(r"(\S+)\.\.=(\S+) (f32|step (\S+))", head) or not value: return "an answer of another form"
    m = re.match(r"(\S+)\.\.=(\S+) (f32|step (\S+))", head)
    turn = f32 if m[3] == "f32" else lambda s: float(Q(s) / Q(m[4]))
    lo, hi, v = turn(m[1]), turn(m[2]), value if value[:1] in "pe" else turn(value)
    if some and not lo <= least <= most <= hi: return "the values go from %.9g to %.9g" % (least, most)
    if some and once and (least, most) != (lo, hi) and m[3] == "f32" and not re.search(r"\.(trap|check)", p["line"]): return "the range is too wide: %.9g to %.9g" % (least, most)
    if state == 9: return "accepted, and the given input fails"
    if v != (["", None, "panic", "error.RangeError"][state] or here): return "the value is %.9g" % here
    return out.update(["accepted"])


def asked(line, m):
    try: return sys.modules["lines"].judge(line, m)[0]
    except Exception as e: return "R stops: %s" % e


def nearest(true):
    """no formula: of an f32 near to it and its two neighbours the nearest is taken, of two the even one"""
    k = bits(f32(float(true)))
    return min((unpack("<f", pack("<I", z))[0] for z in (max(k - 1, 0), k, k + 1)), key=lambda x: (abs(Q(x) - true), bits(x) & 1))


def counts(m, r, count):
    """a count becomes an f32 in one rounding, and then its step divides it: V from mV through 1000"""
    wrong = []
    for _ in range(count):
        a, (at, to, by) = (2 * r.getrandbits(24) + 1 << r.randrange(39)) + r.choice([-1, -1, 0, 1, 1]), r.choice([("%s", "f32", 1)] * 3 + [("mV<%s>", "V<f32>", 1000), ("us<%s>", "s<f32>", 10 ** 6), ("ms<%s>", "min<f32>", 60000)])
        unit = to.split("<")[0] if by > 1 else ""
        line = "a: %s ; a.to(%s, .round) ; a=%d%s" % (at % "u64", to, a, at[:2] if by > 1 else "")
        answer, best = asked(line, m), nearest(Q(nearest(Q(a))) / by)
        if answer[:1] in "QR" or f32(Q(answer.split("; ")[1]) / (60 if unit == "min" else 1)) != best: wrong.append("%s => %s, and it is %.9g%s" % (line, answer, best, unit))
    return wrong


def quotients(m, r, count):
    """the exact quotient of two whole numbers becomes an f32 in one rounding"""
    wrong = []
    for _ in range(count):
        n, d, f = r.choice([8, 16, 25, 32, 48, 64]), r.choice([1, 8, 16, 32, 63, 64]), r.choice([0, 0, 0, 1, 4, 11])
        a, b = r.choice([2 ** n - 1, r.getrandbits(n), r.getrandbits(n) >> r.randrange(n)]), r.choice([2 ** d - 1, 1, r.getrandbits(d) | 1, 3 % 2 ** d])
        line = "a: %s, b: u%d != 0 ; (a / b).to(f32, .round) ; a=%s b=%d" % ("fixed<u%d, frac: %d>" % (n, f) if f else "u%d" % n, d, Q(a, 2 ** f), b)
        answer, true = asked(line, m), Q(a, 2 ** f * b)
        if d + f > 64:                                               # the count that divides
            if answer != "R25101": wrong.append("%s => %s, and a count needs more than 64 bits" % (line, answer))
            continue
        best = nearest(true)
        if answer[:1] in "QR" or f32(answer.split("; ")[1]) != best: wrong.append("%s => %s, and the nearest is %.9g" % (line, answer, best))
    return wrong


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m, r = load(os.path.join(HERE, sys.argv[3] if len(sys.argv) > 3 else "floats.py")), random.Random(seed)
    all_, rows, out, wrong, codes = [], [], Counter(), [], Counter()
    for i in range(count):
        p = program(r, m)
        all_.append(p)
        rows.append(" ".join(str(x) for x in [i, len(p["names"])] + [x for n, v in zip(p["names"], p["env"]) for x in (repr(n["lo"]), repr(n["hi"]), n["int"], repr(v))]
                             + [len(p["ops"])] + [x for o in p["ops"] for x in o]))
    answers = []
    for machine in "0123":
        got = subprocess.run([os.path.join(HERE, "floats_attack"), machine], input="\n".join(rows) + "\n", capture_output=True, text=True, check=True).stdout.splitlines()
        assert len(got) == count
        answers.append([[int(z[1]), int(z[2]), int(z[3]), float(z[4]), float(z[5]), float(z[6])] for z in map(str.split, got)])
    for p, z in zip(all_, answers[0]):
        codes[p["answer"] if re.fullmatch(r"[QR]\d{5}", p["answer"]) else "accepted"] += 1
        say = compare(p, z, out)
        if say: wrong.append("%s\n    => %s\n    %s" % (p["line"], p["answer"], say))
    wrong += quotients(m, r, count // 8) + counts(m, r, count // 8)
    print("programs %d wrong %d: %s" % (count, len(wrong), ", ".join("%d %s" % (n, k) for k, n in out.most_common())))
    print("codes: " + ", ".join("%s %d" % x for x in codes.most_common()))
    for name, a in zip(("small results become zero", "product and sum rounded once", "a double between the operations"), answers[1:]):
        broken = [p for p, z in zip(all_, a) if re.search(r"^\S+ f32", p["answer"]) and "=" in p["answer"] and (z[0] & 1 or z[1] and not f32(re.match(r"(\S+)\.\.=(\S+)", p["answer"])[1]) <= z[3] <= z[4] <= f32(re.match(r"(\S+)\.\.=(\S+)", p["answer"])[2]))]
        print("machine with %s: %d programs leave their range or divide by zero%s" % (name, len(broken), "" if not broken or not os.environ.get("SHOW") else ", as " + min((p["line"] + " => " + p["answer"] for p in broken), key=len)))
    for x in wrong[:int(os.environ.get("SHOW", 3))]: print(x)
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
