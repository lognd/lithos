#!/usr/bin/env python3
"""Random programs for the reference of chapter 3, judged a second time by another way.
  small   types of at most 4 bits: numbers_attack.c computes every input and says what it saw
  big     types of up to 64 bits: exact fractions at the ends of all ranges and around zero, and each count that a word has to hold
A program that the reference accepts may show no event; its range has to hold every value, and to be no wider than the values where each
name stands once. A program that it refuses has to fail for some input; where a name stands twice the range may be too wide: `cautious`.
usage: gcc -O2 -o numbers_attack numbers_attack.c
       python3 -I numbers_attack.py <seed> <small programs> <big programs> [a wrong version of number_law.py]
       python3 -I numbers_attack.py --vectors numbers.txt        computes each vector as a big program"""
import importlib.util
import os
import random
import re
import subprocess
import sys
from collections import Counter
from fractions import Fraction as Q
from itertools import product as every
from math import ceil, floor

HERE = os.path.dirname(os.path.abspath(__file__))
OPS = ["name", "const", "+", "-", "*", "/", "neg", "abs", "min", "max", "clamp", "/_", "/^", "/~", "%", "&", "|", "^", "<<", ">>", "if", "<", "<=", ">", ">=",
       "==", "!=", "and", "or", "not", ".to", "~", "[:]", "++", "[]", "catch"]
EVENT = {"MIXED": 1, "ZERODIV": 2, "NEGDIV": 4, "NEGBITS": 8, "NOTWHOLE": 16, "CROSSED": 32, "OFFSTEP": 64, "OUTSIDE": 128, "OFFCLAIM": 2048, "NOBIT": 4096, "FOLDED": 8192}
TRUES, FALSES, TOOBIG = 256, 512, 1024
WHY = {"R25001": 128, "Q25102": 128, "R25009": 64, "Q45301": 2, "R25301": 1, "R25201": 1, "Q25409": 32, "R25414": 4 | 8 | 16, "Q45302": 4096}
WORDS = [("i32", -2 ** 31, 2 ** 31 - 1), ("u32", 0, 2 ** 32 - 1), ("i64", -2 ** 63, 2 ** 63 - 1), ("u64", 0, 2 ** 64 - 1)]
FACTOR = {"V": Q(2), "A": Q(3), "s": Q(5), "W": Q(6), "ohm": Q(2, 3), "Hz": Q(1, 5), "C": Q(15), "F": Q(15, 2), "H": Q(10, 3), "J": Q(30)}
UNITS = {"V": (Q(1), (1, 0, 0)), "mV": (Q(1, 1000), (1, 0, 0)), "A": (Q(1), (0, 1, 0)), "mA": (Q(1, 1000), (0, 1, 0)), "s": (Q(1), (0, 0, 1)), "ms": (Q(1, 1000), (0, 0, 1))}
OWN = {"+|": ("+", ".sat"), "-|": ("-", ".sat"), "*|": ("*", ".sat"), "+%": ("+", ".wrap"), "-%": ("-", ".wrap")}       # the type of the left side takes the result
PLAIN, ROUNDS, RANGES = (0, 0, 0), ["", ".round", ".floor", ".ceil", ".trunc"], ["", ".sat", ".wrap", ".trap", ".check"]


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


# ---- programs: a tree is (operator, parts..); a name is ("name", index), a constant ("const", value, exponents, text) ----

def num(v):
    return str(v) if v.denominator == 1 else "(%d/%d)" % (v.numerator, v.denominator)


def sym(e):
    return "[%s]" % "*".join("%s^%d" % (s, k) for s, k in zip("VAs", e) if k)


def text(t, names):
    op = t[0]
    if op == "name": return names[t[1]]["name"]
    if op == "const": return t[3]
    if op == "neg": return "(-%s)" % text(t[1], names)
    if op == "not": return "(not %s)" % text(t[1], names)
    if op == "~": return "(~%s)" % text(t[1], names)
    if op in ("abs", "min", "max", "clamp"): return "%s(%s)" % (op, ", ".join(text(x, names) for x in t[1:]))
    if op == "if": return "(if %s { %s } else { %s })" % tuple(text(x, names) for x in t[1:])
    if op == ".to": return "(%s).to(%s)" % (text(t[1], names), ", ".join([t[2]["text"]] + [w for w in t[3:] if w]))
    if op == "[:]": return "%s[%d:%d]" % (text(t[1], names), t[2], t[3])
    if op == "[]": return "%s[%s]" % (text(t[1], names), text(t[2], names))
    return "(%s %s %s)" % (text(t[1], names), op, text(t[2], names))


def small_type(r, e):
    pick, frac = r.random(), 0
    if pick < .4:
        n = r.choice([1, 2, 3, 3, 4])
        lo, hi, word = (0, 2 ** n - 1, "u%d" % n) if n == 1 or r.random() < .5 else (-2 ** (n - 1), 2 ** (n - 1) - 1, "i%d" % n)
    else:
        lo = r.randrange(-7, 7)
        hi = lo + r.randrange(0, 9)
        word = "int<%d..=%d>" % (lo, hi)
    if r.random() < .35:
        frac = r.choice([1, 1, 2, 3])
        word = "fixed<%s, frac: %d>" % (word, frac)
    return wrap(r, word, lo, hi, Q(1, 2 ** frac), e)


def big_type(r, e):
    if r.random() < .08:                                             # what goes round here is no power of two
        lo, hi = sorted((r.randrange(-1000, 1000), r.choice([r.randrange(-1000, 1000), r.randrange(-2 ** 62, 2 ** 62)])))
        return wrap(r, "int<%d..=%d>" % (lo, hi), lo, hi, Q(1), e)
    n, frac, signed = r.choice([8, 16, 16, 24, 32, 32, 40, 48, 60, 63, 64, 64]), 0, r.random() < .5
    lo, hi, word = (-2 ** (n - 1), 2 ** (n - 1) - 1, "i%d" % n) if signed else (0, 2 ** n - 1, "u%d" % n)
    if r.random() < .4:
        frac = r.choice([1, 2, 8, 11, 15, n - 1])
        word = "fixed<%s, frac: %d>" % (word, frac)
    return wrap(r, word, lo, hi, Q(1, 2 ** frac), e)


def wrap(r, word, lo, hi, unit, e):
    if e != PLAIN:
        same = [u for u, (_, k) in UNITS.items() if k == e]
        u = r.choice(same) if same else sym(e)
        word, unit = "%s<%s>" % (u, word), unit * (UNITS[u][0] if same else 1)
    return {"text": word, "lo": lo, "hi": hi, "unit": unit, "e": e}


def big_edge(r, n):
    lo, hi, word = r.choice([(0, 2 ** 64 - 1, "u64"), (0, 2 ** 63 - 1, "u63"), (-2 ** 63, 2 ** 63 - 1, "i64"), (-2 ** 62, 2 ** 62 - 1, "i63")])
    f = Q(1, 2 ** r.choice([0, 0, 1, 11]))
    if n["e"] != PLAIN: return {}
    if f != 1: word = "fixed<%s, frac: %d>" % (word, f.denominator.bit_length() - 1)
    return dict(text=word, lo=lo, hi=hi, own=(lo, hi), unit=f, fact="", nz=0)


class Maker:
    def __init__(self, r, big):
        self.r, self.big, self.names, self.room = r, big, [], 3000

    def name(self, e, uint=False, divides=False):
        r = self.r
        same = [k for k, n in enumerate(self.names) if n["e"] == e and (not uint or re.fullmatch(r"u\d+", n["text"]))]
        if same and (r.random() < .12 or len(self.names) > 3): return ("name", r.choice(same))
        t = (big_type if self.big else small_type)(r, e)
        if divides and r.random() < .6 and not self.big: t = wrap(r, "i3", -4, 3, Q(1), e)
        if uint:
            n = r.choice([8, 16, 32]) if self.big else r.choice([1, 2, 3, 4])
            t = {"text": "u%d" % n, "lo": 0, "hi": 2 ** n - 1, "unit": Q(1), "e": PLAIN}
        size = t["hi"] - t["lo"] + 1
        if len(self.names) > (2 if self.big else 3) or not self.big and size > self.room: return self.const(e)
        self.room //= size
        t.update(name="abcdefgh"[len(self.names)], fact="", nz=0, own=(t["lo"], t["hi"]))
        if r.random() < (.4 if uint else .15) and size > 2:
            t["lo"], t["hi"] = sorted((r.randrange(t["lo"], t["hi"] + 1), r.randrange(t["lo"], t["hi"] + 1)))
            t["fact"] = " in %s..=%s" % tuple(self.literal(t[k] * t["unit"], e) for k in ("lo", "hi"))
        elif r.random() < (.8 if divides else .2) and t["lo"] <= 0 <= t["hi"] and size > 1: t.update(nz=1, fact=" != 0")
        self.names.append(t)
        return ("name", len(self.names) - 1)

    def literal(self, v, e):
        if e == PLAIN: return "-" * (v < 0) + num(abs(v)).strip("()")
        n, d = abs(v).numerator, abs(v).denominator
        return "-" * (v < 0) + "%d%s" % (n, sym(e)) + ("/%d" % d if d > 1 else "")

    def const(self, e):
        r = self.r
        v = Q(r.choice([0, 1, 1, 2, 3, 5, 7, 10, 100] if r.random() < .8 or not self.big else [1000, 4096, 65535, 2 ** 31, 10 ** 9]), r.choice([1, 1, 1, 2, 3, 4, 5, 8, 10]))
        v = -v if r.random() < .3 else v
        return self.constant(v, e)

    def constant(self, v, e):
        s = self.literal(v, e)
        return ("const", v, e, "(%s)" % s if "-" in s or "/" in s else s)

    def tree(self, e, depth):
        r = self.r
        if r.random() < .03: e = r.choice([PLAIN, (1, 0, 0), (0, 1, 0)])                                                     # a kind that does not fit
        if not depth or r.random() < .15: return self.name(e) if r.random() < .8 else self.const(e)
        op = r.choice(["+", "+", "-", "-", "*", "*", "neg", "abs", "min", "max", "clamp", "/c", "/_", "/^", "/~", "%", "if", "catch", "trap", "square", *OWN])
        sub = lambda e=e: self.tree(e, depth - 1)
        if op in OWN:
            x = self.name(e)
            return (op, x, sub(PLAIN) if op == "*|" else sub()) if x[0] == "name" else x
        if op in ("+", "-", "min", "max"): return (op, sub(), sub())
        if op == "%": return (op, sub(), self.name(e, False, True) if r.random() < .6 else sub())
        if op == "clamp": return (op, sub(), self.const(e), self.const(e)) if r.random() < .6 else (op, sub(), sub(), sub())
        if op in ("/_", "/^", "/~") and e == PLAIN:
            k = r.choice([PLAIN, (1, 0, 0), (0, 0, 1)])
            return (op, sub(k), self.name(k, False, True) if r.random() < .7 else sub(k))
        if op == "/c":
            k = r.choice([PLAIN, PLAIN, (0, 1, 0)])
            return ("/", sub(tuple(a + b for a, b in zip(e, k))), self.const(k))
        if op == "*":
            k = r.choice([PLAIN, PLAIN, PLAIN, (1, 0, 0), (0, 1, 0), (0, 0, 1)])
            a, b = sub(k), sub(tuple(a - b for a, b in zip(e, k)))
            return (op, a, b) if r.random() < .5 else (op, b, a)
        if op == "square" and e == PLAIN:
            x = self.name(e)
            return ("*", x, x) if x[0] == "name" else x
        if op == "if": return (op, self.truth(), sub(), sub())
        if op == "trap":
            x, how = (".to", sub(), self.place(e, None, None), r.choice(ROUNDS[1:]), ".trap"), r.random()
            return ("*", x, self.constant(Q(0), PLAIN)) if how < .4 else x
        if op == "catch": return (op, (".to", sub(), self.place(e, None, None), r.choice(ROUNDS[1:]), ".check"), sub())
        return (op if op in ("neg", "abs") else "neg", sub())

    def signed(self, n, e, unit):
        return ("const", Q(n, 100), e, "%d%s" % (n, unit))

    def percent(self, depth):
        """numbers in percent, each constant beside them with its sign"""
        r = self.r
        def leaf():
            if r.random() < .15: return self.name(PLAIN)             # a number without the sign
            if r.random() < .1: return ("*", self.signed(r.randrange(1, 9), (-1, 0, 0), "[%/V]"), self.name((1, 0, 0)))
            if r.random() < .1: return ("*", ("*", self.signed(r.randrange(1, 9), (-1, 0, -1), "[%/(V*s)]"), self.name((1, 0, 0))), self.name((0, 0, 1)))
            lo, n, f = r.randrange(0, 12), r.randrange(2, 8), r.choice([1, 1, 100])
            if r.random() < .4 or len(self.names) > 3 or n > self.room: return ("const", Q(lo, 100 * f), PLAIN, "%s%%" % (lo if f == 1 else "0.%02d" % lo))
            self.room //= n
            word = "pct<u8, %d%%..=%d%%>" % (lo, lo + n - 1) if f == 1 else "pct<u16, 0.%02d%%..=0.%02d%%>" % (lo, lo + n - 1)
            self.names.append(dict(text=word, lo=lo, hi=lo + n - 1, own=(lo, lo + n - 1), unit=Q(1, 100 * f), e=PLAIN, name="abcdefgh"[len(self.names)], fact="", nz=0))
            return ("name", len(self.names) - 1)
        if not depth: return leaf()
        if r.random() < .12: return self.tree(PLAIN, depth)
        if r.random() < .1: return ("/", self.percent(depth - 1), self.signed(r.choice([20, 25, 50]), PLAIN, "%"))
        op, sub = r.choice(["+", "-", "min", "max", "clamp", "*", "/c", "neg", "%", "/_", *OWN]), lambda: self.percent(depth - 1)
        if op == "*": return (op, sub(), r.choice([self.name, self.const])(PLAIN))
        if op == "/c": return ("/", sub(), self.const(PLAIN))
        if op in OWN:
            x = leaf()
            return (op, x, self.name(PLAIN) if op == "*|" else sub()) if x[0] == "name" else x
        return (op, sub()) if op == "neg" else (op, sub(), sub(), sub()) if op == "clamp" else (op, sub(), sub())

    def truth(self):
        r = self.r
        e = r.choice([PLAIN, PLAIN, (1, 0, 0)])
        return (r.choice(["<", "<=", ">", ">=", "==", "!="]), self.name(e), self.const(e) if r.random() < .7 else self.name(e))

    def quotient(self, e, depth):
        r = self.r
        k = r.choice([PLAIN, PLAIN, (0, 1, 0)])
        by = self.tree(k, depth) if r.random() < .3 else self.name(k, False, True)
        q = ("/", self.tree(tuple(a + b for a, b in zip(e, k)), depth), (r.choice(["neg", "abs"]), by) if r.random() < .15 else by)
        for _ in range(r.choice([0, 0, 1, 2])):
            c = self.name(PLAIN, False, r.random() < .5) if r.random() < .7 else self.const(PLAIN)
            q = r.choice([("*", q, c), ("*", c, q), ("/", q, c), ("neg", q)])
        return q

    def bits(self, depth):
        r = self.r
        if self.big and r.random() < .4: return ("*", self.name(PLAIN, True), self.constant(Q(r.choice([3, 2 ** 32, 2 ** 40, 2 ** 48, 2 ** 56])), PLAIN))
        if not depth or r.random() < .2: return self.name(PLAIN, True)
        op = r.choice(["&", "|", "^", "~", "[:]", "++", "<<", ">>", "[]"])
        if op in ("&", "|", "^"): return (op, self.bits(depth - 1), self.bits(depth - 1) if r.random() < .6 else self.const(PLAIN) if r.random() < .3 else self.constant(Q(r.choice([1, 3, 5, 15])), PLAIN))
        if op in ("<<", ">>"): return (op, self.bits(depth - 1) if r.random() < .6 else self.name(PLAIN), self.constant(Q(r.randrange(4)), PLAIN) if r.random() < .6 else self.name(PLAIN))
        if op == "++": return (op, self.bits(depth - 1), self.bits(depth - 1))
        if op == "~": return (op, self.bits(depth - 1))
        if op == "[]": return (op, self.name(PLAIN, True), self.name(PLAIN))
        h = r.randrange(4)
        return (op, self.name(PLAIN, True), h, r.randrange(h + 1))

    def place(self, e, lo, hi):
        """a type for a value of the kind e; its ends near to lo and hi if they are given"""
        r = self.r
        scale, u = (Q(1), None) if e == PLAIN else r.choice([(UNITS[u][0], u) for u in UNITS if UNITS[u][1] == e] or [(Q(1), sym(e))])
        frac = r.choice([0, 0, 0, 1, 2, 3]) if not self.big else r.choice([0, 0, 1, 11, 15])
        unit = Q(1, 2 ** frac) * scale
        if lo is None: lo, hi = sorted((r.randrange(-9, 9), r.randrange(-9, 9)))
        else: lo, hi = floor(lo / unit) + r.choice([-1, 0, 0, 0, 1, 1]), ceil(hi / unit) + r.choice([-1, -1, 0, 0, 0, 1])
        lo, hi = max(min(lo, hi), -2 ** 63), min(max(lo, hi), 2 ** 63 - 1)
        if lo > hi: lo = hi = 0
        word = "int<%d..=%d>" % (lo, hi)
        if frac: word = "fixed<%s, frac: %d>" % (word, frac)
        return {"text": "%s<%s>" % (u, word) if u else word, "lo": lo, "hi": hi, "unit": unit, "e": e}


# ---- what is known about a tree without the reference ----

def used(t):
    """the names of a tree; a name times itself counts once"""
    return [t[1]] if t[0] == "name" else used(t[1]) if t[0] == "*" and t[1] == t[2] and t[1][0] == "name" else [k for x in parts(t) for k in used(x)]


def parts(t):
    return [x for x in t[1:] if isinstance(x, tuple) and isinstance(x[0], str)]


def tight(t):
    """the ends of the range are values, when every name stands once"""
    if t[0] in ("%", "&", "|", "^", "[:]", "[]", "catch", "+%", "-%") or t[0] == "abs" and t[1][0] != "name": return False
    if t[0] == ".to" and t[4] not in ("", ".sat") or t[0] == "if" and not used(t[1]): return False
    return all(tight(x) for x in parts(t))


def rest(t, names):
    """a % b with a from 0 up, in one step: every value up to its end is reached"""
    if t[0] != "%" or t[1][0] != "name" or t[2][0] not in ("name", "const"): return False
    a, b = names[t[1][1]], names[t[2][1]]["unit"] if t[2][0] == "name" else t[2][1]
    return a["lo"] == 0 and not a["nz"] and (b == a["unit"] or t[2][0] == "const" and (b / a["unit"]).denominator == 1)


def still(t):
    """the value of a tree that is a constant whatever its names are"""
    a = [still(x) for x in parts(t)]
    if t[0] == "const": return t[1]
    if t[0] in ("*", "*|") and 0 in a: return Q(0)
    if None in a or t[0] not in ("+", "-", "*", "/", "neg", "abs", "min", "max") or t[0] == "/" and not a[1]: return None
    return {"+": lambda: a[0] + a[1], "-": lambda: a[0] - a[1], "*": lambda: a[0] * a[1], "/": lambda: a[0] / a[1], "neg": lambda: -a[0], "abs": lambda: abs(a[0]), "min": lambda: min(a), "max": lambda: max(a)}[t[0]]()


def kind(t, names):
    """the powers of V, A and s; None where a sum or a store mixes two. It stands in where a value is always zero and shows no kind"""
    if t[0] in ("name", "const"): return names[t[1]]["e"] if t[0] == "name" else t[2]
    k = [kind(x, names) for x in parts(t)]
    if t[0] == "if": k = k[:1] and k[0] and k[1:]
    if not k or None in k: return None
    if t[0] in ("*", "/"): return tuple(a + b * (1 if t[0] == "*" else -1) for a, b in zip(*k))
    if t[0] == "*|": return k[0] if k[1] == PLAIN else None
    if t[0] in ("&", "|", "^", "<<", ">>", "~", "[:]", "++", "[]"): return PLAIN
    if len(set(k)) > 1 or t[0] == ".to" and k[0] != t[2]["e"]: return None
    return PLAIN if t[0] in ("/_", "/^", "/~", "<", "<=", ">", ">=", "==", "!=") else k[0]


def dark(t, fact):
    """a branch that may never be taken: it hangs on two equal numbers, or on a comparison that a test has answered before"""
    return t[0] == "if" and (fact or t[1][0] in ("==", "!=")) or any(dark(x, fact) for x in parts(t))


def plain(t):
    """a divisor whose range holds zero only if it can be zero: a name, or a name times a constant"""
    return t[0] in ("name", "const") or t[0] in ("neg", "abs") and plain(t[1]) or t[0] == "*" and "const" in (t[1][0], t[2][0]) and all(plain(x) for x in t[1:])


def divisors(t):
    return [x for p in parts(t) for x in divisors(p)] + ([t[2]] if t[0] in ("/", "/_", "/^", "/~", "%") else [])


def stepwise(t, names):
    """every step of the result is needed"""
    if t[0] == "name": return names[t[1]]["hi"] > names[t[1]]["lo"] and not names[t[1]]["nz"]
    return t[0] == "const" or t[0] in ("+", "-", "*", "neg") and all(stepwise(x, names) for x in parts(t)) or t[0] == "/" and t[2][0] == "const" and stepwise(t[1], names)


def postfix(t, names):
    op, row = t[0], lambda op, a=(), v=Q(1): (OPS.index(op), *(list(a) + [0] * 7)[:7], v.numerator, v.denominator)
    if op == "name": return [row(op, [t[1]])]
    if op == "const": return [row(op, t[2], t[1])]
    out = [x for p in parts(t) for x in postfix(p, names)]
    if op in OWN: return out + [row(OWN[op][0])] + postfix((".to", ("none",), *own(t, names)), names)
    if op == "none": return []
    if op == ".to": return out + [row(op, [*t[2]["e"], t[2]["lo"], t[2]["hi"], ROUNDS.index(t[3]), RANGES.index(t[4])], t[2]["unit"])]
    if op == "~": return out + [row(op, [2 ** bits_of(t[1], names) - 1])]
    if op == "[:]": return out + [row(op, [t[2], t[3]])]
    if op == "++": return out + [row(op, [bits_of(t[2], names)])]
    if op == "[]": return out + [row(op, [bits_of(t[1], names)])]
    return out + [row(op, [1] if op in ("if", "<", "<=", ">", ">=", "==", "!=") else [])]


def own(t, names):
    """the type and the words that +| -| *| +% -% bring their result into"""
    x = t[1]
    if x[0] == "name": x = dict(names[x[1]], lo=names[x[1]]["own"][0], hi=names[x[1]]["own"][1])
    else: x = own(x, names)[0] if x[0] in OWN else x[2] if x[0] == ".to" else x[4] if x[0] == "const" and len(x) > 4 else None
    return x, "", OWN[t[0]][1]


def bits_of(t, names):
    """the width of a value that has a type of bits; 0 if it has none"""
    n = dict(names[t[1]], lo=names[t[1]]["own"][0], hi=names[t[1]]["own"][1]) if t[0] == "name" else t[2] if t[0] == ".to" else t[4] if t[0] == "const" and len(t) > 4 else None
    if n: return n["hi"].bit_length() if not n["lo"] and not n["hi"] & (n["hi"] + 1) and n["unit"] == 1 and n.get("e", PLAIN) == PLAIN else 0
    if t[0] == "const": return -(t[1].numerator.bit_length()) if t[1] >= 0 and t[1].denominator == 1 else 0
    if t[0] == "[:]": return t[2] - t[3] + 1
    if t[0] == "~": return bits_of(t[1], names)
    if t[0] == "++": return bits_of(t[1], names) + bits_of(t[2], names)
    if t[0] in ("&", "|", "^"):
        a = [bits_of(x, names) for x in t[1:]]
        typed = [t[k + 1][0] != "const" or len(t[k + 1]) > 4 and t[k + 1][4] is not None for k in (0, 1)]
        if all(x > 0 if y else x < 0 or t[k + 1][1] == 0 for k, (x, y) in enumerate(zip(a, typed))) and any(typed): return max(map(abs, a))
    return 0


def factor(kind):
    f, kind = Q(1), re.sub(r"/\((.*?)\)", lambda m: "/" + m[1].replace("*", "/"), kind.strip("[]"))
    for sign, s, k in re.findall(r"([*/]?)([A-Za-z]+|1)(?:\^(-?\d+))?", kind): f *= FACTOR.get(s, Q(1)) ** (int(k or 1) * (-1 if sign == "/" else 1))
    return f


def judge(line, m):
    try: return sys.modules["lines"].judge(line, m)
    except Exception as e: return "stops: %s %s" % (type(e).__name__, e), ""


def told(answer):
    """the parts of an answer"""
    head, _, v = answer.partition("; ")
    head = head.split(", ")[0]
    m = re.fullmatch(r"(\S+)\.\.=(\S+) step (\S+)( \S+?)?( or error\.RangeError)? (i32|u32|i64|u64|None)", head)
    if m: return dict(form="number", lo=Q(m[1]), hi=Q(m[2]), step=Q(m[3]), kind=(m[4] or "").strip(), word=m[6], value=v)
    m = re.fullmatch(r"const (\S+)( \S+)?", head)
    if m: return dict(form="number", lo=Q(m[1]), hi=Q(m[1]), step=abs(Q(m[1])), kind=(m[2] or "").strip(), word=None, value=v)
    if head[:5] == "stops": return dict(form="code", code="stops", value="")
    if head[:4] == "bool": return dict(form="bool", say=head[6:], value=v)
    return dict(form="store" if head == "ok" else "code", code=head, value=v)


def signs(p):
    """for each sum, test, choice and store of plain numbers: which of its parts have the sign %. The program is computed once more with a sign of twice the size:
    what has it grows by 2, 4 .. with it, what has it not stays or shrinks. None: always zero, an error, or a sum that hides it"""
    t, names, out = p["tree"], p["names"], []
    twice = lambda place: dict(place, unit=2 * place["unit"]) if place and place.get("text", "")[:3] == "pct" else place
    def larger(x): return ("const", 2 * x[1], *x[2:]) if x[0] == "const" and "%" in x[3] else tuple(larger(z) if isinstance(z, tuple) and isinstance(z[0], str) else twice(z) if isinstance(z, dict) else z for z in x)
    wide = [twice(n) for n in names]
    def has(x):
        v = [(value(x, names, e), value(larger(x), wide, e)) for e in p["env"]]
        ratio = {b / a for a, b in v if isinstance(a, Q) and isinstance(b, Q) and a}
        return next(iter(ratio)) > 1 if len(ratio) == 1 and ratio <= {Q(2) ** k for k in range(-5, 6)} else None
    def look(x):
        for z in parts(x): look(z)
        meet, place = parts(x)[x[0] == "if":], x[2] if x[0] == ".to" else own(x, names)[0] if x[0] in OWN else None
        if x[0] in OWN: meet = [(OWN[x[0]][0], *x[1:])] if x[0] == "*|" else [*meet, (OWN[x[0]][0], *x[1:])]
        elif place is None and x[0] not in ("+", "-", "min", "max", "clamp", "%", "/_", "/^", "/~", "if", "catch", "<", "<=", ">", ">=", "==", "!="): return
        if place and place.get("e", PLAIN) != PLAIN or any(kind(z, names) != PLAIN for z in meet): return
        out.append({has(z) for z in meet} | ({place.get("text", "")[:3] == "pct"} if place else set()))
    look(t)
    return out


def misplaced(p):
    """5 is no 5%: what has the sign and what has it not are not added, compared or stored into each other, and nothing else is turned away for it"""
    if p["told"]["form"] == "code" and p["told"]["code"] != "Q25512" or "%" not in p["line"]: return None
    met = signs(p)
    if p["told"]["form"] != "code" and any({True, False} <= z for z in met): return "a percentage meets a plain number"
    if p["told"]["form"] == "code" and not any({True, False} <= z or None in z for z in met): return "refused for a sign, and no percentage meets a plain number"


def compare(p, c, out):
    """one program, what the C program saw, and the counters; the text of a difference"""
    t, names, a, (seen, some, uneven, least, most, ratio, here) = p["tree"], p["names"], p["told"], c
    if misplaced(p): return misplaced(p)
    once = len(set(used(t))) == len(used(t)) and not dark(t, p.get("fact"))
    if a.get("code") == "stops": return "the reference stops"
    if p["fact"] and a["form"] == "code" and told(p["free"])["form"] != "code": return "what a test has proved makes it refused: without it %s" % p["free"]
    if seen & TOOBIG: return out.update(["beyond 128 bits"])
    if a["form"] == "code":
        want = WHY.get(a["code"])
        if a["code"] == "Q29901" and t[0] in ("<", "<=", ">", ">=", "==", "!="): ok = not (seen & TRUES and seen & FALSES)
        elif a["code"] == "R25414" and not seen & want: return out.update(["refused by its form"])
        elif want: ok = bool(seen & want) or t[0] == ".to" and t[4] in (".trap", ".check") and not some
        else: return out.update(["refused by its form"])
        if ok: return out.update(["refused, and an input fails"])
        if a["code"] in ("R25301", "R25201") and not kind(t, names): return out.update(["refused, and the kind of a zero differs"])
        if a["code"] == "Q45301" and not all(plain(x) for x in divisors(t)): return out.update(["cautious"])
        if a["code"] in ("R25301", "R25201") or once and tight(t) and (a["code"] != "R25009" or stepwise(t[1] if t[0] == ".to" else t, names)): return "refused with %s, and no input fails" % a["code"]
        return out.update(["cautious"])
    bad = [k for k, bit in EVENT.items() if seen & bit]
    if bad: return "accepted, and an input shows %s" % bad
    if a["form"] == "bool":
        if once and tight(t) and not p["fact"] and t[0] in ("<", "<=", ">", ">=") and not (seen & TRUES and seen & FALSES) and None in (still(t[1]), still(t[2])): return "a comparison with one answer is accepted"
        values = [["", "panic", "error.RangeError"][e] or v for v, e in here]
        return "the values are %s" % values if read(a["value"]) != values else out.update(["accepted"])
    if a["form"] == "number":
        if some and not a["lo"] <= least <= most <= a["hi"]: return "the values go from %s to %s" % (least, most)
        if some and once and (tight(t) or rest(t, names)) and (least, most) != (a["lo"], a["hi"]): return "the range is too wide: %s to %s" % (least, most)
        if uneven or ratio is not None and ratio != factor(a["kind"]): return "the kind is another: factor %s" % ratio
        w = [w for w, lo, hi in WORDS if a["step"] and lo * a["step"] <= a["lo"] and a["hi"] <= hi * a["step"]]
        if a["word"] and w[0] != a["word"]: return "the word is %s" % w[0]
    values = [["", "panic", "error.RangeError"][e] or v for v, e in here]
    return "the values are %s" % values if values != read(a["value"]) else out.update(["accepted"])


def read(values):
    return [v if v[:1] in "pe" else Q({"true": 1, "false": 0}.get(v, v)) for v in values.split(" | ") if v]


def program(r, m, big):
    """a random program: its tree, its names, its line and the answer of the reference"""
    while True:
        k, depth, family = Maker(r, big), r.choice([1, 2, 2, 3]), r.random()
        e = r.choice([PLAIN, PLAIN, PLAIN, (1, 0, 0), (1, 0, 0), (0, 0, 1), (1, 1, 0)])
        percent = .42 <= family < .54 and not big
        if big and family > .85:                                     # around the ends of 64 bits
            t = k.tree(e, 0)
            for n in k.names: n.update(big_edge(r, n))
            t = r.choice([("+", t, k.const(e)), ("-", t, k.const(e)), ("*", t, k.const(PLAIN)), ("neg", t), ("abs", t), ("+", t, t), ("-", k.const(e), t), ("+", t, k.name(e)), ("-", t, k.name(e)),
                          *[(op, t, k.name(e)) for op in ("+|", "-|", "+%", "-%") if t[0] == "name"], *[("*|", t, k.const(PLAIN))] * (t[0] == "name")])
            if family > .94:
                k, e = Maker(r, big), PLAIN
                x, y = k.name(e), k.name(e)
                if x[0] == y[0] == "name":
                    for n in k.names: n.update(big_edge(r, n))
                    t = (r.choice(["+%", "-%"]), x, y)
                    if x != y: k.names[y[1]].update(text="u64", lo=0, hi=2 ** 64 - 1, own=(0, 2 ** 64 - 1), unit=Q(1), fact="", nz=0)
            if t[0] in ("+%", "-%") and e == PLAIN and (family > .94 or r.random() < .7):                  # a sum beyond 64 bits goes round in a type whose size is no power of two
                lo, hi = sorted((r.randrange(-1000, 1000), r.randrange(-1000, 1000)))
                k.names[t[1][1]].update(text="int<%d..=%d>" % (lo, hi), lo=lo, hi=hi, own=(lo, hi), unit=Q(1), fact="", nz=0)
        elif family < .12: t = k.bits(2)
        elif family < .16: t = (r.choice(["<", "<=", ">", ">=", "==", "!="]), k.name(e), k.name(e))
        elif family < .3:                                            # a comparison with a constant: a chain of constants around one name
            t = k.name(e)
            for _ in range(r.randrange(4)):
                op = r.choice(["+", "-", "*", "/", "neg", "r-"])
                c = k.const(e if op in ("+", "-", "r-") else PLAIN)
                t = ("neg", t) if op == "neg" else ("-", c, t) if op == "r-" else (op, c, t) if op in "+*" and r.random() < .5 else (op, t, c)
        elif family < .42: t = k.quotient(e, 1)
        elif percent: t, e = k.percent(depth), PLAIN
        elif .54 <= family < .6:                                     # a panic below a catch
            low = lambda x, word: (".to", x, k.place(e, None, None), r.choice(ROUNDS[1:]), word)
            t = ("catch", low(low(k.tree(e, r.choice([0, 1])), ".trap"), ".check"), k.tree(e, 0))
        else: t = k.tree(e, depth)
        if not k.names: continue
        names, lines = k.names, ", ".join("%s: %s%s" % (n["name"], n["text"], n["fact"]) for n in k.names)
        first = told(judge("%s ; %s" % (lines, text(t, names)), m)[0]) if family >= .3 and family >= .42 or family < .12 else None
        if first and first["form"] == "code" and r.random() < .7: continue
        if family >= .3 and not (first and r.random() < .3):
            q = family < .42
            if q or first["form"] != "number": lo, hi = Q(-9), Q(9)
            else: lo, hi = first["lo"], first["hi"]
            place = k.place(e if r.random() < .97 else PLAIN, lo, hi)
            if percent and lo >= 0:
                f = r.choice([1, 1, 100])
                lo, hi = max(0, floor(lo * 100) + r.choice([-1, 0, 0, 1])), min(255, ceil(hi * 100) + r.choice([-1, 0, 0, 1]))
                if lo <= hi: place = dict(text="pct<%s, %d%%..=%d%%>" % ("u8" if f == 1 else "u16", lo, hi), lo=lo * f, hi=hi * f, unit=Q(1, 100 * f), e=PLAIN)
            if q or r.random() < .6: t = (".to", t, place, r.choice(ROUNDS if not q else ROUNDS[1:]), r.choice(["", "", ".sat", ".wrap", ".trap", ".check"]))
            else: t = (".to", t, place, "", "")
        elif .16 <= family < .3:
            env = [r.choice([n["lo"], n["hi"], r.randrange(n["lo"], n["hi"] + 1)]) for n in names]
            v = value(t, names, env)
            t = (r.choice(["<", "<=", ">", ">=", "==", "!="]), t, k.constant((v if v is not None else Q(3)) + r.choice([Q(0), Q(0), Q(1, 7), Q(-1, 7)]), e))
            if r.random() < .3: t = ({"<": ">", ">": "<", "<=": ">=", ">=": "<="}.get(t[0], t[0]), t[2], t[1])
        env = [[r.choice([n["lo"], n["hi"], r.randrange(n["lo"], n["hi"] + 1)]) for n in names] for _ in range(3)]
        if any(n["nz"] and not x for e in env for n, x in zip(names, e)): continue
        given = " | ".join(" ".join("%s=%s" % (n["name"], k.literal(x * n["unit"], n["e"])) for n, x in zip(names, e)) for e in env)
        store = t[0] == ".to" and not t[3] and not t[4] and r.random() < .8
        line = "%s ; %s ; %s" % (lines, "let y: %s = %s" % (t[2]["text"], text(t[1], names)) if store else text(t, names), given)
        fact = any(n["fact"] for n in names)
        free = judge(line.replace(lines, ", ".join("%s: %s" % (n["name"], n["text"]) for n in names), 1), m)[0] if fact else ""
        return dict(tree=t, names=names, line=line, env=env, answer=judge(line, m)[0], fact=fact, free=free)


# ---- big: exact fractions at the ends and around zero ----

class Event(Exception):
    pass


def value(t, names, env, see=None):
    """the exact value; where `see` is given it keeps the value of each part, and an event is raised, else the value is None"""
    op = t[0]
    if op == "name": v = env[t[1]] * names[t[1]]["unit"]
    elif op == "const": v = t[1]
    else:
        a = [value(x, names, env, see) for x in parts(t)]
        if None in a: return None
        early = [x for x in (a[:1] if op == "if" else a if op != "catch" else []) if isinstance(x, str)]                    # a panic goes on through the whole expression
        if early: return early[0]
        def stop(what):
            if see is not None: raise Event(what)
        if op in ("/", "/_", "/^", "/~", "%") and not a[1]: return stop("ZERODIV")
        if op == "%" and a[1] < 0: return stop("NEGDIV")
        if op == "clamp" and a[1] > a[2]: return stop("CROSSED")
        if op in ("&", "|", "^", "<<", ">>", "~", "[:]", "++", "[]") and any(x.denominator > 1 for x in a): return stop("NOTWHOLE")
        if op in ("&", "|", "^") and min(a) < 0 or op in ("<<", ">>") and a[1] < 0: return stop("NEGBITS")
        if op == "[]" and not 0 <= a[1] < bits_of(t[1], names): return stop("NOBIT")
        if op == "<<" and a[1] > 200: return stop("BEYOND")
        if op in ("~", "++") and min(bits_of(x, names) for x in parts(t)) < 1: return None
        if op in OWN and not own(t, names)[0]: return None
        if op in OWN: v = stored(VALUE[OWN[op][0]](a, t, names), (".to", t, *own(t, names)), stop)
        else: v = stored(a[0], t, stop) if op == ".to" else VALUE[op](a, t, names)
    if see is not None: see[id(t)] = v
    return v


VALUE = {"+": lambda a, t, n: a[0] + a[1], "-": lambda a, t, n: a[0] - a[1], "*": lambda a, t, n: a[0] * a[1], "/": lambda a, t, n: a[0] / a[1], "neg": lambda a, t, n: -a[0],
         "abs": lambda a, t, n: abs(a[0]), "min": lambda a, t, n: min(a), "max": lambda a, t, n: max(a), "clamp": lambda a, t, n: sorted(a)[1], "/_": lambda a, t, n: Q(a[0] // a[1]),
         "/^": lambda a, t, n: Q(-(-a[0] // a[1])), "/~": lambda a, t, n: turned(a[0] / a[1], ".round"), "%": lambda a, t, n: a[0] - a[0] // a[1] * a[1],
         "&": lambda a, t, n: Q(int(a[0]) & int(a[1])), "|": lambda a, t, n: Q(int(a[0]) | int(a[1])), "^": lambda a, t, n: Q(int(a[0]) ^ int(a[1])), "<<": lambda a, t, n: a[0] * 2 ** int(a[1]),
         ">>": lambda a, t, n: Q(a[0] // 2 ** min(int(a[1]), 200)), "~": lambda a, t, n: 2 ** bits_of(t[1], n) - 1 - a[0], "[:]": lambda a, t, n: Q(int(a[0]) // 2 ** t[3] % 2 ** (t[2] - t[3] + 1)),
         "++": lambda a, t, n: a[0] * 2 ** bits_of(t[2], n) + a[1], "[]": lambda a, t, n: Q(int(a[0]) // 2 ** int(a[1]) % 2), "if": lambda a, t, n: a[1] if a[0] else a[2],
         "catch": lambda a, t, n: a[1] if a[0] == "error.RangeError" else a[0], "<": lambda a, t, n: Q(a[0] < a[1]), "<=": lambda a, t, n: Q(a[0] <= a[1]), ">": lambda a, t, n: Q(a[0] > a[1]),
         ">=": lambda a, t, n: Q(a[0] >= a[1]), "==": lambda a, t, n: Q(a[0] == a[1]), "!=": lambda a, t, n: Q(a[0] != a[1]),
         "and": lambda a, t, n: a[0] * a[1], "or": lambda a, t, n: max(a), "not": lambda a, t, n: 1 - a[0]}


def turned(v, how):
    k = v // 1
    if how == ".floor" or v == k: return Q(k)
    if how == ".ceil": return Q(k + 1)
    if how == ".trunc": return Q(k + (v < 0))
    return Q(k + (v - k > Q(1, 2) or v - k == Q(1, 2) and v > 0))


def stored(v, t, stop):
    c, (lo, hi) = v / t[2]["unit"], (t[2]["lo"], t[2]["hi"])
    if not t[3] and c.denominator > 1: return stop("OFFSTEP")
    k = turned(c, t[3]) if t[3] else c
    if not lo <= k <= hi:
        if not t[4]: return stop("OUTSIDE")
        if t[4] in (".trap", ".check"): return "panic" if t[4] == ".trap" else "error.RangeError"
        k = min(max(k, lo), hi) if t[4] == ".sat" else lo + (k - lo) % (hi - lo + 1)
    return k * t[2]["unit"]


def measure(p, q):
    """the greatest number that goes into both a whole number of times (Euclid)"""
    while q: p, q = q, p % q
    return p


def step(t, names):
    op, s = t[0], [step(x, names) for x in parts(t)]
    if op == "name": return names[t[1]]["unit"]
    if still(t) == 0: return Q(0)
    if not used(t):                                                  # a constant is one step or none
        v = value(t, names, [])
        return abs(v) if isinstance(v, Q) else Q(0)
    if op == "if": s = s[1:]
    if op in OWN: return s[0]
    if op in ("+", "-", "min", "max", "clamp", "if", "%", "catch"):
        for x in s[1:]: s[0] = measure(s[0], x)
        return s[0]
    if op == "*": return s[0] * s[1]
    if op == "/": return s[0] / s[1] if not used(t[2]) and s[1] else Q(1)
    return t[2]["unit"] if op == ".to" else s[0] if op in ("neg", "abs") else Q(1)


def counts(t, names):
    """what a word has to hold: (tree, its step) for each result and each side of a sum; for a .to the count it divides and the divisor"""
    out, op = [], t[0]
    for x in parts(t): out += counts(x, names)
    if t[0] in ("name", "const"): return out
    if op == ".to":
        x, over = t[1], quotient(t[1])
        if over is None: over = (x, ("const", Q(1), PLAIN, "1"))
        else: out = [c for y in over for c in counts(y, names)]
        a, b = step(over[0], names), step(over[1], names)
        if not a or not b or not used(x): return out
        f = a / b / t[2]["unit"]
        return out + [(over[0], a / f.numerator), (over[1], b / f.denominator)]
    if op == "*|": return out + [c for c in counts((".to", ("*", *t[1:]), *own(t, names)), names) if c not in out]
    if op in OWN: return out + [(x, measure(step(t[1], names), step(t[2], names))) for x in t[1:]]
    if op in ("<", "<=", ">", ">=", "==", "!=") and "const" in (t[1][0], t[2][0]): return out
    if op in ("&", "|", "^", "<<", ">>", "~", "[:]", "++", "[]") and used(t): out += [(x, Q(1)) for x in parts(t)]      # a bit operator counts in ones
    s = step(t, names)
    if op in ("<", "<=", ">", ">=", "==", "!=", "/_", "/^", "/~"): s = measure(step(t[1], names), step(t[2], names))
    if op in ("+", "-", "min", "max", "clamp", "%", "<", "<=", ">", ">=", "==", "!=", "/_", "/^", "/~", "if", "catch") and s and used(t): out += [(x, s) for x in parts(t)[op == "if":] if x[0] != ".to"]
    return out + ([(t, step(t, names))] if step(t, names) and used(t) and op not in ("<", "<=", ">", ">=", "==", "!=") else [])


def quotient(t):
    """n and d of a chain with a run-time divisor"""
    if t[0] == "neg":
        q = quotient(t[1])
        return q and (("neg", q[0]), q[1])
    if t[0] not in ("*", "/"): return None
    (a, b), one = [quotient(x) for x in t[1:]], ("const", Q(1), PLAIN, "1")
    if t[0] == "/" and used(t[2]) and not a and not b: return t[1], t[2]
    if not a and not b: return None
    a, b = a or (t[1], one), b or (t[2], one)
    mul = lambda x, y: x if y == one else y if x == one else ("*", x, y)
    return (mul(a[0], b[0]), mul(a[1], b[1])) if t[0] == "*" else (mul(a[0], b[1]), mul(a[1], b[0]))


def sampled(p, r):
    """as the C program, from the ends of all ranges and the numbers next to zero"""
    t, names, seen, seenv = p["tree"], p["names"], set(), []
    need = [(x, s, []) for x, s in counts(t, names)]
    ends = [[x for x in {n["lo"], n["hi"], *([-1, 1] if n["nz"] else [0])} if n["lo"] <= x <= n["hi"] and not (n["nz"] and not x)] for n in names]
    more = [[x for x in {n["lo"], n["hi"], n["lo"] + 1, n["hi"] - 1, -1, 0, 1, r.randrange(n["lo"], n["hi"] + 1)} if n["lo"] <= x <= n["hi"] and not (n["nz"] and not x)] for n in names]
    for env in list(every(*ends)) + [[r.choice(x) for x in more] for _ in range(12)] + p["env"]:
        memo = {}
        try: v = value(t, names, env, memo)
        except Event as x: seen.add(str(x)); v = None
        if v is not None: seenv.append(v)
        for x, s, got in need:
            c = memo[id(x)] if id(x) in memo else value(x, names, env)
            if isinstance(c, Q): got.append(c / s)
    small = all(not got or any(lo <= min(got) and max(got) <= hi for _, lo, hi in WORDS) for _, _, got in need)
    return seen, seenv, small, [value(t, names, env) for env in p["env"]]


def weigh(p, r, out):
    if p["told"].get("code") == "stops": return "the reference stops"
    if p.get("fact") and p["told"]["form"] == "code" and told(p["free"])["form"] != "code": return "what a test has proved makes it refused: without it %s" % p["free"]
    if misplaced(p): return misplaced(p)
    t, names, a, (seen, seenv, small, here) = p["tree"], p["names"], p["told"], sampled(p, r)
    once, values = len(set(used(t))) == len(used(t)) and not dark(t, p.get("fact")), [v for v in seenv if isinstance(v, Q)]
    if a["form"] == "code":
        want = {"R25001": "OUTSIDE", "Q25102": "OUTSIDE", "R25009": "OFFSTEP", "Q45301": "ZERODIV", "Q25409": "CROSSED", "Q45302": "NOBIT"}.get(a["code"])
        if a["code"] == "R25101": ok = not small or "BEYOND" in seen
        elif a["code"] == "Q29901" and t[0] in ("<", "<=", ">", ">=", "==", "!="): ok = len(set(values)) == 1
        elif not want: return out.update(["refused by its form"])
        else: ok = want in seen or a["code"] == "Q45301" and not all(plain(x) for x in divisors(t))
        if ok: return out.update(["refused, and an input fails" if a["code"] != "R25101" else "refused, and a count needs more than 64 bits"])
        return "refused with %s, and no input fails" % a["code"] if once and tight(t) and (a["code"] != "R25009" or stepwise(t[1] if t[0] == ".to" else t, names)) else out.update(["cautious"])
    if seen: return "accepted, and an input shows %s" % seen
    if not small: return "accepted, and a count needs more than 64 bits"
    if a["form"] == "number":
        if values and not a["lo"] <= min(values) <= max(values) <= a["hi"]: return "the values go from %s to %s" % (min(values), max(values))
        if values and once and tight(t) and (min(values), max(values)) != (a["lo"], a["hi"]): return "the range is too wide: %s to %s" % (min(values), max(values))
        if any(a["step"] and v % a["step"] for v in values): return "a value is no whole number of steps"
        if a["word"] and a["word"] != next(w for w, lo, hi in WORDS if lo * a["step"] <= a["lo"] and a["hi"] <= hi * a["step"]): return "the word is another"
    return "the values are %s" % here if read(a["value"]) != here else out.update(["accepted"])


# ---- the vectors, judged by the same exact fractions ----

def vectors(path, r, m):
    """each line of a file of vectors, read by lines.py and computed here"""
    global PLAIN
    lines, out, wrong = sys.modules["lines"], Counter(), []
    PLAIN = lines.PLAIN                                              # all seven powers
    for row in open(path):
        row = row.split("#")[0].strip()
        if not row: continue
        line, answer = (x.strip() for x in row.split("=>"))
        part = [x.strip() for x in line.split(";")]
        try: known = lines.names_of(part[0], m)
        except lines.No: known = None
        if known is None or "sqrt" in line:
            out.update(["a type or a constant that is refused" if known is None else "a root"])
            continue
        names, place = [], {}
        for k, n in known.items():
            if n.how == "const" or n.how == "bool" and not n.at: continue
            t = n.type
            names.append(dict(name=k, lo=int(n.lo), hi=int(n.hi), nz=int(bool(n.nz)), own=(int(t.lo), int(t.hi)), unit=n.unit, e=n.kind, bool=n.how == "bool"))
        where = {n["name"]: k for k, n in enumerate(names)}
        def tree(n):
            if n.op == "const": return ("const", n.a[0].lo * n.a[0].unit, n.a[0].kind, "")
            if n.op == "name" and n.text in where: return ("name", where[n.text])
            if n.op == "name": return ("const", Q(n.text == "true"), PLAIN, "") if n.text in ("true", "false") else ("const", known[n.text].lo * known[n.text].unit, known[n.text].kind, "", known[n.text].type and vars(known[n.text].type))
            if n.op == ".to": return (".to", tree(n.a[0]), dict(lo=n.a[1].lo, hi=n.a[1].hi, unit=n.a[1].unit, e=n.a[1].kind), "".join(w for w in n.a[2] if w in ROUNDS), "".join(w for w in n.a[2] if w in RANGES))
            if n.op == "in": return ("and", (">=", tree(n.a[0]), tree(n.a[1])), ("<=", tree(n.a[0]), tree(n.a[2])))
            a = [tree(x) for x in n.a]
            if n.op == "bits": return ("[]", *a) if len(a) == 2 else ("[:]", a[0], int(value(a[1], names, []) or 0), int(value(a[2], names, []) or 0))
            if n.op in ("min", "max") and len(a) > 2: return (n.op, (n.op, a[0], a[1]), a[2])
            return ({"inv": "~"}.get(n.op, n.op), *a)
        g = re.fullmatch(r"(let )?(\w+)(?:\s*:\s*(.*?))? (\+\||-\||\*\||\+%|-%|[-+*])?= (.*)", part[1])
        body = "%s %s (%s)" % g.group(2, 4, 5) if g and g[4] else g[5] if g else part[1]
        if answer == "Q25707":                                       # an end of x[h:l] is no constant, or they are turned
            out.update(["refused by its form"])
            continue
        t = tree(lines.Parser(body).whole())
        if g and (g[3] or not g[1]) and answer[:1] != "?":
            n = known[g[2]] if not g[1] else None
            p = lines.read_type(g[3]) if g[1] else n.type
            if p.how != "bool": t = (".to", t, dict(lo=p.lo, hi=p.hi, unit=p.unit, e=p.kind), "", ".sat" if n and n.sat else "")
        env = [[dict(z.split("=", 1) for z in x.split()).get(n["name"]) for n in names] for x in (part[2] if len(part) > 2 else "").split("|") if x.strip()]
        env = [[n["lo"] or n["nz"] if v is None else int(v == "true") if n["bool"] else int(lines.value(v) / n["unit"]) for n, v in zip(names, e)] for e in env]
        for n in names: n["unit"], n["e"] = (Q(1), PLAIN) if n["bool"] else (n["unit"], n["e"])
        p = dict(tree=t, names=names, env=env, line=line, told=told(answer), answer=answer)
        say = weigh(p, r, out)
        if say: wrong.append("%s\n    => %s\n    %s" % (line, answer, say))
    return out, wrong


def roots(r, m, count):
    """a comparison with p * sqrt(q), and its .to: judged by squares, without a root; and sqrt(a) * sqrt(b) that is a fraction: right, or refused"""
    wrong = []
    for _ in range(count):
        a, b, f = r.randrange(2, 30), Q(r.randrange(1, 12), r.randrange(1, 9)), r.randrange(1, 9)
        true, op, w = a * b, r.choice(["<", "<=", ">", ">=", "=="]), r.choice(ROUNDS[1:])
        limit = true + r.choice([Q(0), Q(0), Q(1, 1000), Q(-1, 1000)])
        c = "sqrt(%d) * sqrt(%d * (%d/%d) * (%d/%d))" % (a, a, b.numerator, b.denominator, b.numerator, b.denominator)
        for line, want in (("; %s %s (%d/%d)" % (c, op, limit.numerator, limit.denominator), {"<": true < limit, "<=": true <= limit, ">": true > limit, ">=": true >= limit, "==": true == limit}[op]),
                           ("x: u16 ; x * (1/%d) < %s ; x=%d" % (f, c, floor(true * f)), Q(floor(true * f), f) < true), ("; (%s).to(fixed<i32, frac: 3>, %s)" % (c, w), turned(true * 8, w) / 8)):
            if line[0] == ";" and "to(" not in line: line = "n: u8 ; %s ; n=0" % line[2:]
            answer = judge(line, m)[0]
            if answer == "R25009": continue
            got = {"true": True, "false": False}.get(answer.split("; ")[-1]) if "to(" not in line else Q(answer.split()[1])
            if got != want: wrong.append("%s => %s, and it is %s" % (line, answer, want))
        frac, q, p = r.randrange(0, 31), Q(r.randrange(2, 400), r.randrange(1, 40)), Q(r.choice([-1, 1]) * r.randrange(1, 60), r.randrange(1, 60))
        word, op = r.choice(ROUNDS[1:]), r.choice(["<", "<=", ">", ">="])
        def above(k):
            """k steps lie above p * sqrt(q)"""
            k = Q(k) / 2 ** frac
            return k > 0 and (p < 0 or k * k > p * p * q) if k > 0 or p > 0 else p < 0 and k * k < p * p * q
        c = "%s%d * sqrt(%d/%d) / %d" % ("-" * (p < 0), abs(p.numerator), q.numerator, q.denominator, p.denominator)
        if (abs(p) ** 2 * q).numerator ** .5 % 1 == 0 and Q(int((p * p * q).numerator ** .5), max(1, int((p * p * q).denominator ** .5))) ** 2 == p * p * q: continue
        answer = judge("; (%s).to(fixed<i64, frac: %d>, %s)" % (c, frac, word), m)[0]
        if answer == "R25009":                                       # no fraction: its digits decide
            wrong.append("; (%s).to(fixed<i64, frac: %d>, %s) => %s" % (c, frac, word, answer))
            continue
        k = Q(answer.split()[1]) * 2 ** frac
        up = above(k)                                                # the result lies above the root, or below it
        ok = {".floor": not up and above(k + 1), ".ceil": up and not above(k - 1), ".round": above(k + Q(1, 2)) and not above(k - Q(1, 2)), ".trunc": (up and not above(k - 1)) if p < 0 else (not up and above(k + 1))}[word]
        if not ok: wrong.append("; (%s).to(fixed<i64, frac: %d>, %s) => %s" % (c, frac, word, answer))
        answer = judge("x: fixed<i64, frac: %d> ; x %s %s" % (frac, op, c), m)[0]
        if answer == "R25009": continue
        k = int(answer.split()[-1])                                  # x < k has to be true for the last count below the root
        ok = above(k) and not above(k - 1) if op in ("<", ">=") else above(k + 1) and not above(k)
        if not ok: wrong.append("x: fixed<i64, frac: %d> ; x %s %s => %s" % (frac, op, c, answer))
    return wrong


def main():
    if sys.argv[1] == "--vectors":
        out, wrong = vectors(sys.argv[2], random.Random(1), load(os.path.join(HERE, "number_law.py")))
        print(", ".join("%d %s" % (n, k) for k, n in out.most_common()), *wrong, "vectors %d wrong %d" % (sum(out.values()) + len(wrong), len(wrong)), sep="\n")
        sys.exit(bool(wrong))
    seed, small, big = (int(x) for x in sys.argv[1:4])
    m, r = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "number_law.py")), random.Random(seed)
    out, wrong, codes = [Counter(), Counter()], [], Counter()
    def note(p, say, k):
        if say: wrong.append("%s\n    => %s\n    %s" % (p["line"], p["answer"], say))
        codes[p["told"].get("code", "accepted")] += 1
    left = small
    while left:
        batch, rows = [], []
        for _ in range(min(left, 20000)):
            p = program(r, m, False)
            p["told"] = a = told(p["answer"])
            fold = (-1, 0, 0)
            f = re.fullmatch(r"([a-h]) (<|<=|>|>=|==|!=) (-?\d+)", a.get("say") or "")
            if f: fold = ("abcdefgh".index(f[1]), OPS.index(f[2]), int(f[3]))
            ops, claim = postfix(p["tree"], p["names"]), a["step"] if a["form"] == "number" else Q(0)
            rows.append(" ".join(str(x) for x in [len(batch), len(p["names"])] + [x for n, *at in zip(p["names"], *p["env"]) for x in (n["lo"], n["hi"], n["nz"], n["unit"].numerator, n["unit"].denominator, *n["e"], *at)]
                                 + [len(ops)] + [x for o in ops for x in o] + [claim.numerator, claim.denominator, *fold]))
            batch.append(p)
        got = subprocess.run([os.path.join(HERE, "numbers_attack")], input="\n".join(rows) + "\n", capture_output=True, text=True, check=True).stdout.splitlines()
        assert len(got) == len(batch)
        for p, x in zip(batch, got):
            z = [int(y) for y in x.split()]
            q = lambda k: Q(z[k], z[k + 1]) if z[k + 1] else None
            out[0]["inputs"] += z[4]
            note(p, compare(p, (z[1], z[2], z[3], q(5), q(7), q(9), [(q(k), z[k + 2]) for k in (11, 14, 17)]), out[0]), 0)
        left -= len(batch)
    for _ in range(big):
        p = program(r, m, True)
        p["told"] = told(p["answer"])
        note(p, weigh(p, r, out[1]), 1)
    wrong += roots(r, m, (small + big) // 20)
    for name, c in zip(("small", "big"), out):
        if c: print("%s: %s" % (name, ", ".join("%d %s" % (n, k) for k, n in c.most_common())))
    print("codes: " + ", ".join("%s %d" % x for x in codes.most_common()))
    for x in wrong[:int(os.environ.get("SHOW", 3))]: print(x)
    print("programs %d wrong %d" % (small + big, len(wrong)))
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
