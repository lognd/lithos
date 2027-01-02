#!/usr/bin/env python3
"""Second program for chapter 4. It has no kinds and no rule about points. It knows what each unit is made of, and computes with the values.
A law of nature does not ask in which units one counts, nor where a scale begins. So every accepted line is computed again in other units of length, mass, time,
current, temperature, radian and turn, with the zero of the temperatures and of the clock at another place, and with whole turns added to the angles that go
round. Its answer has to go over in the same way: a comparison stays true or false, a stored value is the same thing in the new units.
A line that is refused for its kinds has to change its meaning in some of these worlds.
  lines    <seed> <n>       random lines with names of 40 types; also the values of quantities.py are compared
  angles   <seed> <n>       degrees and radians in f32, on the floating point unit of this machine
  units    <seed> <n>       an f32 in another unit, such as km/h in m/s: its product with 5, rounded, through 18, rounded again
  waits    <seed> <n>       a tick with a random phase, whose clock wanders inside its band
usage: python3 -I quantities_attack.py lines|angles|units|waits <seed> <n> [a wrong version of quantities.py]"""
import importlib.util
import os
import random
import re
import struct
import sys
from collections import Counter
from fractions import Fraction as Q

HERE = os.path.dirname(os.path.abspath(__file__))
# each unit from others; the bases are m, kg, s, A, K, rad and rev
MADE = {"N": "kg*m/s^2", "J": "N*m", "W": "J/s", "C": "A*s", "V": "W/A", "ohm": "V/A", "Hz": "1/s", "Pa": "N/m^2", "F": "C/V", "H": "V*s/A"}
SIZE = {"g": (Q(1, 1000), "kg"), "min": (60, "s"), "h": (3600, "s"), "deg": (Q(1, 360), "rev"), "rpm": (Q(1, 60), "rev/s"), "bar": (10 ** 5, "Pa"), "Ah": (3600, "C"), "Wh": (3600, "J"),
        "cm": (Q(1, 100), "m"), "hPa": (100, "Pa"), "%": (Q(1, 100), "1"), "ppm": (Q(1, 10 ** 6), "1")}
FRONT = {"p": -12, "n": -9, "u": -6, "m": -3, "k": 3, "M": 6, "G": 9}
BASE = ["m", "kg", "s", "A", "K", "rad", "rev"]


def made(text, seen=()):
    """the size of a unit in the bases, and how often each base is in it"""
    size, parts, sign = Q(1), Counter(), 1
    for word in re.findall(r"\(|\)|\*|/|[A-Za-z%]+\^?-?\d*|1", text):
        if word in "()*/":
            sign = -sign if word == "/" else sign
            if word == "*" and "(" not in text: sign = 1
            continue
        s, _, p = word.partition("^")
        p = int(p or 1) * sign
        if s == "1": f, d = Q(1), Counter()
        elif s in BASE: f, d = Q(1), Counter({s: 1})
        elif s in MADE: f, d = made(MADE[s])
        elif s in SIZE: f, d = made(SIZE[s][1]); f *= SIZE[s][0]
        else: f, d = made(s[1:]); f *= Q(10) ** FRONT[s[0]]
        size *= f ** p
        for b in d: parts[b] += d[b] * p
        if "(" not in text: sign = 1
    return size, {b: n for b, n in parts.items() if n}


# the names of a line: type, step in the unit, counts to try, the unit, what sort of thing
TYPES = [("mV<u8>", "mV"), ("V<i8>", "V"), ("mA<i8>", "mA"), ("A<u8>", "A"), ("ohm<u8>", "ohm"), ("W<u8>", "W"), ("mW<i8>", "mW"), ("ms<u8>", "ms"), ("s<u8>", "s"), ("Hz<u8>", "Hz"),
         ("m<i8>", "m"), ("cm<u8>", "cm"), ("kg<u8>", "kg"), ("g<u8>", "g"), ("N<i8>", "N"), ("J<u8>", "J"), ("Pa<u8>", "Pa"), ("K<i8>", "K"), ("deg<i8>", "deg"), ("rev<i8>", "rev"), ("rad<i8>", "rad"),
         ("rpm<u8>", "rpm"), ("[m/s]<i8>", "m/s"), ("[m/s^2]<i8>", "m/s^2"), ("[rad/s]<i8>", "rad/s"), ("[deg/s]<i8>", "deg/s"), ("[V/A]<u8>", "V/A"), ("[1/K]<u8>", "1/K"), ("[J/K]<u8>", "J/K"),
         ("uF<u8>", "uF"), ("mH<u8>", "mH"), ("mAh<u8>", "mAh"), ("C<u8>", "C"), ("u8", "1"), ("i8", "1"), ("u8", "1"), ("degC<i8>", "degC"), ("degC<i8>", "degC"), ("Instant", "Instant"), ("Instant", "Instant"),
         ("rot2<u16>", "rot2"), ("rot2<u16>", "rot2"), ("min<u8>", "min"), ("h<u8>", "h"), ("Wh<u8>", "Wh")]
LITERAL = {"degC": "degC", "rot2": "deg"}


class World:
    """a choice of units, of the zero of each scale, and of whole turns"""
    def __init__(self, r=None, wide=0):
        self.r = r
        self.by = {b: Q(r.randrange(1, 40), r.randrange(1, 40)) * Q(10) ** r.randrange(-wide, wide + 1) if r else Q(1) for b in BASE}
        self.zero = {"degC": Q(r.randrange(-300, 300)) if r else Q(0), "Instant": Q(r.randrange(-9000, 9000), 7) if r else Q(0)}

    def scale(self, dims):
        f = Q(1)
        for b, n in dims.items(): f *= self.by[b] ** n
        return f

    def of(self, value, sort, dims):
        """a value of the first world, told in this one"""
        if sort in self.zero: return self.scale(dims) * value + self.zero[sort]
        if sort == "rot2": return self.scale(dims) * (value + (self.r.randrange(-3, 4) if self.r else 0))
        return self.scale(dims) * value

    def back(self, value, sort, dims):
        if sort in self.zero: return (value - self.zero[sort]) / self.scale(dims)
        return value / self.scale(dims) % 1 if sort == "rot2" else value / self.scale(dims)


def unit_of(u):
    """size, bases and sort of the unit of a type"""
    if u in ("degC", "Instant", "rot2"): return Q(1), {"degC": {"K": 1}, "Instant": {"s": 1}, "rot2": {"rev": 1}}[u], u
    return (*made(u), "plain")


class Line:
    def __init__(self, r):
        self.r, self.names = r, {}

    def leaf(self, u=None):
        r = self.r
        if u is None: u = r.choice(self.pool)
        t, u = next((t, w) for t, w in r.sample(TYPES, len(TYPES)) if w == u)
        size, dims, sort = unit_of(u)
        if r.random() < .3 and sort != "Instant":
            k = r.choice([90, 45, 180, 30, 1]) if sort == "rot2" else r.choice([-20, -5, 5, 20]) if sort == "degC" else r.choice([1, 2, 5, 10, 90])
            text = "%d" % k if u == "1" else ("%d[%s]" % (k, u) if "/" in u else "%d%s" % (k, LITERAL.get(u, u)))
            return ("leaf", text, Q(k) * size if sort != "rot2" else Q(k, 360), dims, "bare" if u == "1" else "plain" if sort == "rot2" else sort, None)     # 90deg is a number, no angle that goes round
        name = "x%d" % len(self.names)
        if sort == "Instant": value = Q(r.randrange(0, 5000), 1000)
        elif sort == "rot2": value = Q(r.randrange(0, 65536), 65536)
        else: value = Q(r.randrange(-100, 100) if "i8" in t else r.randrange(0, 200)) * size
        self.names[name] = (t, value / size if sort not in ("Instant", "rot2") else value, u)
        return ("leaf", name, value, dims, sort, name)

    def tree(self, deep):
        r = self.r
        if not deep or r.random() < .25: return self.leaf()
        if "rot2" in self.pool and r.random() < .4:                  # what only an angle that goes round has
            a = self.leaf("rot2") if r.random() < .5 else (r.choice("+-"), self.leaf("rot2"), self.leaf("rot2"))
            return ("signed", a) if r.random() < .6 else ("wind", a, r.randrange(2, 9))
        op = r.choice(["+", "+", "-", "-", "-", "*", "*", "/", "min", "max", "neg", "abs", "if"])
        if op == "/":
            b = self.leaf("1") if r.random() < .5 else self.leaf()
            return ("/", self.tree(deep - 1), b) if b[5] is None and b[4] not in ("degC", "rot2") else self.tree(deep - 1)
        if op in ("neg", "abs"): return (op, self.tree(deep - 1))
        return (op, self.tree(deep - 1), self.tree(deep - 1))

    def make(self):
        r = self.r
        self.pool = r.sample([u for _, u in TYPES], r.choice([1, 2, 2, 3]))
        if "degC" in self.pool and r.random() < .7: self.pool.append("K")
        if "Instant" in self.pool and r.random() < .7: self.pool.append(r.choice(["ms", "s"]))
        if r.random() < .45:                                         # where the rules of 4.4 and 4.5 are
            self.pool = r.choice([["degC", "K"], ["degC", "K", "1"], ["degC", "K", "1/K"], ["Instant", "ms"], ["Instant", "s", "Hz"], ["rot2", "deg", "rev"], ["rot2", "1"], ["rad", "rev", "1"], ["rad", "deg"],
                                  ["rad", "rad/s", "s"], ["rpm", "Hz", "s", "1"], ["deg/s", "rad/s", "Hz"], ["h", "min", "s"], ["Wh", "J"], ["Wh", "W", "h"], ["mAh", "C"], ["uF", "mH"], ["uF", "mH", "s"]])
        a = self.tree(r.choice([1, 1, 2, 2, 3]))
        if r.random() < .5: return ("test", r.choice(["<", ">", "<=", ">=", "==", "!="]), a, self.tree(r.choice([0, 0, 1])))
        return ("store", r.choice([u for _, u in TYPES] + self.pool * 40), a)


def text(t):
    if t[0] == "leaf": return t[1]
    if t[0] in ("min", "max"): return "%s(%s, %s)" % (t[0], text(t[1]), text(t[2]))
    if t[0] == "abs": return "abs(%s)" % text(t[1])
    if t[0] == "neg": return "(-(%s))" % text(t[1])
    if t[0] == "signed": return "(%s).signed()" % text(t[1])
    if t[0] == "wind": return "(%s).wind(%d)" % (text(t[1]), t[2])
    if t[0] == "if": return "(if c { %s } else { %s })" % (text(t[1]), text(t[2]))
    return "(%s %s %s)" % (text(t[1]), t[0], text(t[2]))


def dims_of(t):
    """the unit in which the first value of an expression counts, to compare two differences"""
    while t[0] != "leaf": t = t[1]
    return t[3]


def vary(t, r):
    """the same expression with other values in its names"""
    if t[0] != "leaf": return (t[0], *(vary(z, r) if isinstance(z, tuple) else z for z in t[1:]))
    if t[5] is None: return t
    return (*t[:2], Q(r.randrange(0, 65536), 65536) if t[4] == "rot2" else t[2] * Q(r.randrange(0, 100), r.randrange(1, 100)) + r.choice([0, 0, 1, Q(1, 1000)]), *t[3:])


KINDS = ("R25201", "R25301", "R25303", "R25314", "R25214", "R20204", "R20102")


def compute(t, w, truth):
    """the value of an expression in a world: numbers and nothing else"""
    if t[0] == "leaf": return w.of(t[2], t[4], t[3])
    if t[0] in ("signed", "wind"):
        x = compute(t[1], w, truth) / w.by["rev"]                    # in turns
        return (x * t[2] if t[0] == "wind" else (x + Q(1, 2)) % 1 - Q(1, 2)) * w.by["rev"]
    x = [compute(z, w, truth) for z in t[1:]]
    return {"+": lambda: x[0] + x[1], "-": lambda: x[0] - x[1], "*": lambda: x[0] * x[1], "/": lambda: x[0] / x[1], "min": lambda: min(x), "max": lambda: max(x), "neg": lambda: -x[0],
            "abs": lambda: abs(x[0]), "if": lambda: x[0 if truth else 1]}[t[0]]()


def round_angles(t):
    return t[0] != "signed" and any(round_angles(z) for z in t if isinstance(z, tuple)) or t[0] == "leaf" and t[4] == "rot2"


def lines_(ref, seed, n):
    r, out, bad = random.Random(seed), Counter(), []
    ops = {"<": lambda a, b: a < b, ">": lambda a, b: a > b, "<=": lambda a, b: a <= b, ">=": lambda a, b: a >= b, "==": lambda a, b: a == b, "!=": lambda a, b: a != b}
    for _ in range(n):
        line = Line(r)
        try: t = line.make()
        except ZeroDivisionError: continue
        if t[0] == "test": body = "%s %s %s" % (text(t[2]), t[1], text(t[3]))
        else:
            u = t[1]
            size, dims, sort = unit_of(u)
            body = "let y: %s = %s" % ({"degC": "degC<i64>", "Instant": "Instant", "rot2": "rot2<u16>", "1": "i64"}.get(u, "[%s]<i64>" % u), text(t[2]))
        names = ["%s: %s" % (k, z[0]) for k, z in line.names.items()] + ["c: bool"]
        env = ["%s=%s%s" % (k, "%s" % z[1] if z[1].denominator == 1 else "%d/%d" % (z[1].numerator, z[1].denominator), "" if z[2] == "1" else {"degC": "degC", "Instant": "s", "rot2": "rev"}.get(z[2], z[2] if "/" not in z[2] else "[%s]" % z[2]) if z[1].denominator == 1 else "")
               for k, z in line.names.items()]
        first = {k: Q(z[1]) for k, z in line.names.items()}
        code, value = ask(ref, ", ".join(names), body, first, line.names)
        def outcome(w, c, sharp=False):
            if t[0] == "test" and sharp and t[1] in ("==", "!="):       # equal by chance is rare: the difference has to go over
                return (compute(t[2], w, c) - compute(t[3], w, c)) / w.scale(dims_of(t[2]) or {}) % (1 if round_angles(t) else 10 ** 40)
            if t[0] == "test":
                a, b = compute(t[2], w, c), compute(t[3], w, c)
                if t[1] in ("==", "!=") and round_angles(t): a, b = a / w.by["rev"] % 1, b / w.by["rev"] % 1
                return ops[t[1]](a, b)
            return w.back(compute(t[2], w, c), sort, dims)
        same = all(outcome(World(random.Random(k)), c) == outcome(World(), c) for k in range(3) for c in (True, False))
        for k in range(40 if code in KINDS and same else 0):         # a refused line: other values and stranger worlds, until its meaning changes
            t = tuple(vary(z, r) if isinstance(z, tuple) else z for z in t)
            if any(outcome(World(random.Random(k), 4), c, True) != outcome(World(), c, True) for c in (True, False)): same = False; break
        if code and code not in KINDS: out["refused for its counts (%s)" % code] += 1; continue       # not the matter of this chapter
        if code:
            out["refused %s, and it means something else in other units" % code if not same else "refused %s, and it would mean the same" % code] += 1
            if same and os.environ.get("SAME"): print(code, ", ".join(names), ";", body)
            continue
        if not same: bad.append("%s ; %s: accepted, and it means something else in other units" % (", ".join(names), body)); continue
        want = outcome(World(), True)
        if value is not None and value != want: bad.append("%s ; %s ; %s: %s, and computed %s" % (", ".join(names), body, " ".join(env), value, want)); continue
        out["accepted, and it means the same in all units"] += 1
    return out, bad


def ask(ref, names, body, values, types):
    """the code of a refusal, or the value of an accepted line in the bases (None where a store has none)"""
    lines = ref.lines
    try:
        known, notes = lines.names_of(names, ref), []
        m = re.fullmatch(r"let y: (.*?) = (.*)", body)
        n = ref.law(lines.Parser(m[2] if m else body).whole(), known, notes)
        if m: n = ref.into(n, lines.read_type(m[1]), [], "=", None, None)
    except lines.No as no: return no.args[0], None
    env = {"c": True}
    for k, v in values.items():
        size = made(types[k][2])[0] if types[k][2] not in ("degC", "Instant", "rot2") else Q(1)
        env[k] = int(v * size / known[k].unit)
    v = n.at(env)
    return None, bool(v) if n.how == "bool" else v * n.unit


# ---- turns and radians in f32 ----

def f32(x):
    try: return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError: return float("inf")


def angles(ref, seed, n):
    """the product of two f32 in double precision is exact, so one rounding of it is what the unit does"""
    r, out, bad = random.Random(seed), Counter(), []
    pi = 3.14159265358979323846
    ways = [("[deg/s]", "[rad/s]", pi / 180), ("deg", "rad", pi / 180), ("rpm", "[rad/s]", pi / 30), ("rev", "rad", 2 * pi), ("[rad/s]", "[deg/s]", 180 / pi), ("rad", "rev", 1 / (2 * pi)), ("[rad/s]", "rpm", 30 / pi)]
    for _ in range(n):
        a, b, f = r.choice(ways)
        x = f32(r.choice([r.uniform(-1000, 1000), r.uniform(-1, 1), r.randrange(-32768, 32768), r.uniform(-1, 1) * 10 ** r.randrange(-6, 7)]))
        lines = ref.lines
        t = lines.read_type("%s<f32>" % a)
        n_ = ref.into(lines.Num(-ref.floats.MAX, ref.floats.MAX, t.unit, lambda v: v, "f32", t.kind), lines.read_type("%s<f32>" % b), [".round", ".sat"], ".to")
        got, want = float(n_.at(Q(x))), f32(x * f32(f))
        if got != want: bad.append("%r%s in %s: %r, computed %r" % (x, a, b, got, want))
        if b[-6:] == "rad/s]" and abs(x) > 1e-3:                     # a constant in turns beside a number in radians
            k, x = r.randrange(1, 900), f32(r.uniform(-1000, 1000))
            m = ref.law(lines.Parser("x + %d%s" % (k, a)).whole(), lines.names_of("x: [rad/s]<f32>", ref), [])
            got, want = float(m.at({"x": Q(x)}) * m.unit), f32(x + f32(k * f))
            if got != want: bad.append("%r[rad/s] + %d%s: %r, computed %r" % (x, k, a, got, want))
        out["%s to %s" % (a, b)] += 1
    return out, bad


def units(ref, seed, n):
    """a product and a quotient of two f32 in double precision, rounded once more, are what the unit gives (it has more than twice their digits)"""
    r, out, bad = random.Random(seed), Counter(), []
    ways = [("[km/h]", "[m/s]", 5, 18), ("[m/s]", "[km/h]", 18, 5), ("mm", "m", 1, 1000), ("m", "cm", 100, 1), ("min", "h", 1, 60), ("s", "d", 1, 86400), ("hPa", "bar", 1, 1000),
            ("h", "ms", 3_600_000, 1), ("[m/h]", "[cm/min]", 5, 3), ("deg", "rev", 1, 360), ("rpm", "[deg/s]", 6, 1), ("Wh", "kJ", 18, 5)]
    for _ in range(n):
        a, b, p, q = r.choice(ways)
        x = f32(r.choice([r.uniform(-1000, 1000), r.uniform(-1, 1), r.randrange(-32768, 32768), r.uniform(-1, 1) * 10.0 ** r.randrange(-30, 30)]))
        t = ref.lines.read_type("%s<f32<-1e30..=1e30>>" % a)
        n_ = ref.into(ref.lines.Num(t.lo, t.hi, t.unit, lambda v: v, "f32", t.kind), ref.lines.read_type("%s<f32>" % b), [".round"], ".to")
        got, want = float(n_.at(Q(x))), f32(f32(x * p) / q)
        if got != want: bad.append("%r%s in %s: %r, computed %r" % (x, a, b, got, want))
        out["%s to %s" % (a, b)] += 1
    return out, bad


# ---- waits ----

def waits(ref, seed, n):
    """a wait of N ticks ends with the N-th tick after its call; each period of the clock is somewhere inside its band"""
    r, out, bad = random.Random(seed), Counter(), []
    for _ in range(n):
        f, tol = Q(r.choice([50, 100, 1000, 1024, 32768, 10000])), Q(r.choice([0, 20, 50, 1000, 10000, 100000]), 10 ** 6)
        d = Q(r.choice([0, 1, r.randrange(1, 100), r.randrange(1, 10 ** 5)]), r.choice([1000, 10 ** 4, 10 ** 6]))
        m = re.fullmatch(r"(\d+) ticks, (\S+)ms to (\S+)ms", ref.ticks("wait %sms ; %dHz +/- %sppm" % (ref.lines.show(d * 1000), f, ref.lines.show(tol * 10 ** 6))))
        count, least, most = int(m[1]), Q(m[2]) / 1000, Q(m[3]) / 1000
        short, long_ = 1 / (f * (1 + tol)), 1 / (f * (1 - tol))
        seen = []
        for phase in (Q(0), Q(1), Q(r.randrange(1, 100), 100), Q(r.randrange(1, 100), 100)):              # how much of the first period is over at the call
            for way in range(4):
                if count > 400 and way > 1: continue
                periods = [short, long_][way] * count if way < 2 else sum(short + (long_ - short) * Q(r.randrange(0, 101), 100) for _ in range(count))
                first = short if way == 0 else long_
                seen.append(periods - phase * first if way < 2 else max(periods - phase * short, periods - phase * long_))
        if min(seen) < d: bad.append("wait %s at %s +/- %s: %d ticks last %s" % (d, f, tol, count, min(seen)))
        if min(seen) < least or max(seen) > most: bad.append("wait %s at %s +/- %s: %s to %s, and seen %s to %s" % (d, f, tol, least, most, min(seen), max(seen)))
        if count > 1 and (count - 2) * short >= d: bad.append("wait %s at %s +/- %s: one tick less is enough" % (d, f, tol))
        out["waits"] += 1
    return out, bad


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def main():
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "quantities.py"))
    out, bad = {"lines": lines_, "angles": angles, "units": units, "waits": waits}[sys.argv[1]](ref, int(sys.argv[2]), int(sys.argv[3]))
    for k, v in sorted(out.items(), key=lambda z: -z[1]): print("%7d %s" % (v, k))
    for x in sorted(bad, key=len)[:int(os.environ.get("SHOW", 5))]: print(x)
    print("%s %s wrong %d" % (sys.argv[1], sys.argv[3], len(bad)))
    sys.exit(bool(bad))


main()
