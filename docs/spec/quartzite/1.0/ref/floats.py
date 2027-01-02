#!/usr/bin/env python3
"""Reference for the `f32` of chapter 3: numbers that round, under the law of number_law.py. Python 3, standard library only.

usage: python3 -I floats.py <file> | --check <file> | -e '<line>'       as number_law.py; every line of numbers.txt gives the same answer here

  types     f32: the finite numbers of single precision;  f32<-4..=4>: a range of them, each end the f32 nearest to it;  V<f32> counts volts
  answer    a range and `f32`; a value is the shortest decimal that reads back as the same f32; `inf` where a result can be too great
"""
import os
import sys
from fractions import Fraction as Q
from itertools import combinations, product as every
from math import floor

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import lines                                                                      # noqa: E402
import number_law as whole                                                        # noqa: E402
from lines import BOOL, No, Num, Stop, run, truth                                 # noqa: E402
from number_law import one_kind                                                   # noqa: E402

MAX, INF = Q(2) ** 128 - Q(2) ** 104, Q(2) ** 128                                # the greatest f32; what is too great
KEEP = {"neg": lambda x: -x, "abs": abs, "min": min, "max": max, "clamp": whole.DO["clamp"]}
MAKE = {"+": whole.DO["+"], "-": whole.DO["-"], "*": whole.DO["*"], "/": lambda x, y: x / y}

def near(v):
    """the f32 nearest to v, of two the even one; INF for what is too great"""
    if not v: return Q(0)
    a, e = abs(v), abs(v.numerator).bit_length() - v.denominator.bit_length()
    if a < Q(2) ** e: e -= 1                                         # 2^e <= a < 2^(e + 1)
    unit = Q(2) ** (max(e, -126) - 23)
    n = floor(a / unit)
    n += (a / unit - n, n % 2) > (Q(1, 2), 0)
    return min(n * unit, INF) * (1 if v > 0 else -1)

def beside(v, up, strict, t):
    """the nearest count of the type t on one side of v: above or below it, or v itself if it may be"""
    if t.how != "f32": return (floor(v) + 1 if strict else whole.ceil(v)) if up else (whole.ceil(v) - 1 if strict else floor(v))
    x, sign = max(min(near(v), MAX), -MAX), 1 if up else -1
    if x == v and not strict or (x > v) == up and x != v: return x
    gap = Q(1, 2 ** 149) if not x else max(Q(1, 2 ** 149), Q(2) ** (abs(x.numerator).bit_length() - x.denominator.bit_length() - 26))
    while near(x + sign * gap) == x: gap *= 2
    return near(x + sign * gap)

def times(v, s):
    """v in another unit: an f32, times the whole number above the line of s, divided by the one below it; each step rounds"""
    v, p, q = near(v), near(Q(s.numerator)), near(Q(s.denominator))
    if s == 1 or abs(v) == INF: return v
    w = near(v * p)
    if abs(w) == INF and q != 1: raise No("R25001", "`.to`: on the way into the other unit this can be too great for an f32")
    return w if abs(w) == INF else near(w / q)

def count(v, t):
    return near(v) if t.how == "f32" else whole.count(v, t)

def least(t):
    if t.how == "f32": raise SyntaxError("no test proves that an f32 is not zero: `!=` is R25506")
    return 1

def exact(v, n):
    if n.how != "f32": return lines.exact(v, n)
    if abs(v) == INF: return "-inf" if v < 0 else "inf"
    return "%.9g" % float(next(d for d in (Q("%.*e" % (k, float(v))) for k in range(9)) if near(d) == v) * n.unit)

def f32(args):
    lo, hi = [near(lines.value(z)) for z in args[0].split("..=")] if args else (-MAX, MAX)
    if lo > hi or max(-lo, hi) > MAX: raise No("Q25514", args[0])
    return Num(lo, hi, how="f32")

lines.MORE["f32"] = f32

def operand(n, op):
    if whole.operand(n, op).how == "f32" and max(-n.lo, n.hi) == INF: raise No("R25001", "`%s`: this can be too great for an f32" % op)
    return n

def take(xs, op, u=None):
    """the operands as f32, counted in u: a constant is the f32 nearest to it, any other exact number wants its .to"""
    out = []
    for x in xs:
        if operand(x, op).how == "step": raise No("Q25502", "`%s`: a number that rounds and one that does not" % op)
        if x.how == "const":
            v = whole.told(lambda z: near(z / (u or 1)), x, op)
            x = Num(v, v, u or Q(1), lambda e, x=x, v=v: (x.at(e), v)[1], "f32", x.kind, pct=x.pct, fix=True)
            if abs(v) == INF: raise No("Q25102", "`%s`: a constant beyond the greatest f32" % op)
        if u and x.unit != u: raise No("R25009", "`%s`: two units; write .to(T, .round)" % op)
        out.append(x)
    return out

def alike(xs, op):
    """the operands of a sum, a comparison or a join: one kind, one unit"""
    for x, y in combinations([operand(x, op) for x in xs], 2): one_kind(x, y, op)
    return take(xs, op, next(x.unit for x in xs if x.how == "f32"))

def ends(f, xs, unit, kind, corners=None):
    """f of some f32: the least and the greatest of its values at the ends"""
    c = [f(*e) for e in corners or every(*((x.lo, x.hi) for x in xs))]
    return Num(min(c), max(c), unit, lambda v: f(*(x.at(v) for x in xs)), "f32", kind, fix=all(x.fix for x in xs))

def into(x, t, w, op, node=None, notes=None, held=True, never=True):
    if "f32" not in (x.how, t.how): return whole.into(x, t, w, op, node, notes, held, never)
    if x.out or op != ".to" and x.how == "over": raise No("Q25802" if x.out else "Q25304", "`%s`" % op)
    one_kind(x, t, op)
    (r, w), s = whole.words(w, op), x.unit / t.unit
    if op != ".to" and x.how != t.how and x.how != "const": raise No("Q25502", "`%s`: only .to goes between f32 and exact numbers" % op)
    if w == ".wrap" or t.how == "f32" and r not in ("", ".round"): raise No("Q20327", "`%s`" % (w if w == ".wrap" else r))
    turn = (lambda v: near(v * s) if x.how in ("const", "over") else times(v, s)) if t.how == "f32" else lambda v: whole.ROUND[r](v * s)
    if x.near: whole.told(lambda v: turn(v / x.unit), x, op)
    if x.how == "over": whole.divided(x, t, op)
    if not r and t.how != "f32": raise No("R25009", "`%s`: an f32 has no step; name the rounding" % op)
    if not r and x.how == "f32" and s != 1: raise No("R25009", "`%s`: another unit rounds; write .round" % op)
    if not r and x.how in ("step", "over") and (x.how == "over" or any(near(k * s) != k * s for k in (x.lo, min(x.lo + 1, x.hi), max(x.hi - 1, x.lo), x.hi))):
        raise No("Q25504", "`%s`: not every value is an f32; write .round" % op)
    def one(v):
        k = turn(v)
        if not t.lo <= k <= t.hi and w != ".sat": raise Stop("panic" if w == ".trap" else "error.RangeError")
        return min(max(k, t.lo), t.hi)
    lo, hi = turn(x.lo), turn(x.hi)
    if lo < t.lo or hi > t.hi:
        if not w or w in (".trap", ".check") and never and (hi < t.lo or lo > t.hi): raise No("Q25102" if (x.fix or x.how == "const") and not w else "R25001", "`%s`: outside the range" % op)
        lo, hi = min(max(lo, t.lo), t.hi), max(min(hi, t.hi), t.lo)
    return Num(lo, hi, t.unit, lambda v: one(x.at(v)), t.how, t.kind, pct=t.pct, type=t, out=w == ".check", fix=x.fix or x.how == "const")

def rule(n, op, a, notes):
    r = whole.kept(law_of(n, op, a, notes), op, a)
    if r.how == "f32" and op != ".to": r.pct = whole.percent(op, a)
    return r

def law_of(n, op, a, notes):
    """the law of one operator with an f32 among its operands or as its type"""
    if not any(isinstance(z, Num) and z.how == "f32" for z in a) or op in ("and", "or", "not") or op == "if" and a[0].kind != BOOL: return whole.rule(n, op, a, notes)
    x, y = a[0], a[1] if len(a) > 1 else None
    if op == ".to": return into(x, y, a[2], op, never=n.never)
    if op in ("==", "!="): raise No("R25506", "`%s`: ask for a range" % n.text)
    if op in whole.TRUTH or op == "in":
        if op == "in": whole.in_order(*a[1:])
        c = [(o, *alike([x, z], op)) for o, z in ([(op, y)] if op != "in" else [(">=", y), ("<=", a[2])])]
        got = [{whole.TRUTH[o](p, q) for p in (l.lo, l.hi) for q in (m.lo, m.hi)} for o, l, m in c]
        if n.never and not all(l.fix and m.fix for _, l, m in c) and not whole.named(n) and ({False} in got or all(g == {True} for g in got)): raise No("Q29901", "`%s` is always %s" % (n.text, {False} not in got))
        return truth(lambda v: all(whole.TRUTH[o](l.at(v), m.at(v)) for o, l, m in c))
    if op in ("if", "catch"):
        if op == "catch" and not x.out: raise SyntaxError("`catch` behind a value that is no outcome (chapter 14)")
        p, q = alike(a[1:] if op == "if" else [Num(x.lo, x.hi, x.unit, x.at, x.how, x.kind), y], op)
        def at(v):
            if op == "if": return (p if x.at(v) else q).at(v)
            try: return p.at(v)
            except Stop as stop: return whole.panics(stop) and q.at(v)
        return Num(min(p.lo, q.lo), max(p.hi, q.hi), p.unit, at, "f32", p.kind)
    if op in KEEP:                                                   # no rounding
        xs = alike(a, op)
        if op == "clamp" and xs[1].hi > xs[2].lo: raise No("Q25409", "`%s`" % n.text)
        r = ends(KEEP[op], xs, xs[0].unit, xs[0].kind)
        if op == "abs" and x.lo < 0 < x.hi: r.lo = Q(0)
        return r
    if op in ("+", "-"):
        xs = alike(a, op)
        return ends(lambda p, q: near(MAKE[op](p, q)), xs, xs[0].unit, xs[0].kind)
    if whole.twice(n):
        return ends(lambda b: near(b * b), take([x], op), x.unit ** 2, tuple(2 * k for k in x.kind), [(b,) for b in (x.lo, x.hi, Q(0)) if x.lo <= b <= x.hi])
    if op in ("*", "/"):
        (p, q), sign = take(a, op), 1 if op == "*" else -1
        if op == "/" and q.lo <= 0 <= q.hi: raise No("Q45301", "the divisor may be zero")
        return ends(lambda b, c: near(MAKE[op](b, c)), [p, q], p.unit * q.unit ** sign, tuple(b + sign * c for b, c in zip(p.kind, q.kind)))
    if op in ("+|", "-|", "*|"):
        return into(rule(n, op[0], a, notes), whole.own(x, op), [".sat"], ".to")      # the sign % of the left side stays
    if op == "sqrt":
        unit = whole.root(x.unit)
        if operand(x, op).lo < 0 or any(k % 2 for k in x.kind) or unit ** 2 != x.unit: raise No("R25414", "`%s`" % n.text)
        return ends(lambda v: near(whole.root(v)) if v else v, take(a, op), unit, tuple(k // 2 for k in x.kind))
    raise No("R25414", "`%s` counts steps, and an f32 has none" % op)

def law(n, names, notes):
    return whole.law(n, names, notes, rule)

if __name__ == "__main__":
    run(sys.modules[__name__])
