#!/usr/bin/env python3
"""Reference for chapter 4: units, points of a scale, angles, and how many ticks a time is. Python 3, standard library only.
Counts and steps follow number_law.py, `f32` follows floats.py; this file adds which kinds meet. All lines of numbers.txt and floats.txt have the same answers here.

usage: python3 -I quantities.py <file> | --check <file> | -e '<line>'       as number_law.py

  names     also  unit dps = deg/s     degC<i16>     Instant     rot2<u16>     and in front of `const` a unit alone: const k: [V/A] = 0.2[V/A]
  words     a.wind(k)   a.signed()     for an angle `rot2<u16>`
  answer    `degC` and `Instant` where a kind stands: a point of the scale. An Instant is given in seconds. The tick of these lines is 1ms.
  waits     wait 100ms ; 1kHz +/- 1% => 102 ticks, 100ms to 103.030304ms         every 2.5ms ; 1kHz => Q34808
"""
import os
import re
import sys
from fractions import Fraction as Q
from itertools import combinations
from math import ceil

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import floats                                                                     # noqa: E402
import lines                                                                      # noqa: E402
import number_law as whole                                                        # noqa: E402
from floats import count, exact, least, operand                                   # noqa: E402, F401
from lines import BOOL, KIND, PLAIN, No, Num, const, run, truth                    # noqa: E402

TICK, TURN, LONG = Q(1, 1000), 2 ** 16, 2 ** 62
lines.METHODS.update({".wind": 1, ".signed": 0})
ALIKE = ("+", "-", "+|", "-|", "+%", "-%", "min", "max", "clamp", "if", "catch", "in", *whole.TRUTH)
KEEP = ("min", "max", "clamp", "if", "catch")

def turn_type(args):
    if args != ["u16"]: raise No("R20102", "write `rot2<u16>`")
    return Num(0, TURN - 1, Q(1, TURN), kind=KIND["rev"], point="rot2")

lines.MORE["rot2"] = turn_type
lines.MORE["Instant"] = lambda args: Num(-LONG, LONG - 1, TICK, kind=KIND["s"], point="Instant")
lines.MORE["duration"] = lambda args: Num(0, 0, how="any", kind=KIND["s"])

# the ratio of a turn to a radian, two times pi, by the series of Machin to 400 bits
def arctan_of(n, one=1 << 420):
    total, term, k = 0, one // n, 0
    while term: total, term, k = total + (-1) ** k * (term // (2 * k + 1)), term // (n * n), k + 1
    return Q(total, one)

TWO_PI = 2 * (16 * arctan_of(5) - 4 * arctan_of(239))

def without_angle(kind):
    return kind[:5]

def bare(x):
    return x.how == "const" and x.kind == PLAIN and x.pct < 1

def meet(x, y, op):
    """two numbers that a sum, a comparison or a store brings together: one kind, both points of one scale or neither"""
    if BOOL in (x.kind, y.kind) or x.out or y.out: return
    if x.kind != y.kind and without_angle(x.kind) == without_angle(y.kind) and not bare(x) and not bare(y): raise No("R25314", "`%s`: turns, radians and plain numbers are three kinds" % op)
    if x.kind == y.kind and x.point != y.point: raise No("R25303", "`%s`: a point of a scale and a distance on it" % op)
    floats.one_kind(x, y, op)

def other_angle(x, t):
    """the power of two pi that brings x from turns to the radians of t, or back; None where the kinds differ in more"""
    if BOOL in (x.kind, t.kind) or x.point or t.point or x.kind == t.kind or without_angle(x.kind) != without_angle(t.kind) or sum(x.kind[5:]) != sum(t.kind[5:]): return None
    return t.kind[5] - x.kind[5]

def as_f32(x, t, op):
    """a constant beside an f32 of the other unit of angle: the f32 is nearest to it in its own unit"""
    p = other_angle(x, t)
    if x.how != "const" or t.how != "f32" or p is None: return x
    return const(x.lo * x.unit * TWO_PI ** p, t.kind)

def into(x, t, w, op, node=None, notes=None, held=True, never=True):
    if t.how == "any":                                               # the type of an exact constant
        if operand(x, op).how != "const": raise No("R20102", "a unit alone is the type of a constant; this place wants a number behind it")
        meet(x, t, op)
        return const(x.lo * x.unit, x.kind, x.pct, x.near)
    if t.point == "rot2": return into_turn(x, t, w, op)
    x = as_f32(x, t, op)
    p = other_angle(x, t)
    if p and op == ".to" and t.how == "f32" and x.how in ("f32", "step"):          # a number in turns becomes one in radians: an f32, times the f32 nearest to the factor
        if whole.words(w, op)[0] != ".round": raise No("R25009", "`%s`: turns into radians rounds; write .round" % op)
        if x.how == "step": x = floats.into(x, Num(-floats.MAX, floats.MAX, x.unit, how="f32", kind=x.kind), [".round"], ".to")
        f = floats.near(x.unit / t.unit * TWO_PI ** p)
        x = floats.ends(lambda v: floats.near(v * f), [x], t.unit, t.kind)
    meet(x, t, op)
    if t.point == "Instant" and not whole.words(w, op)[1]: w = [*w, ".sat"]        # the ends lie 146,000 years away with a tick of 1us
    n = floats.into(x, t, w, op, node, notes, held, never)
    n.point = t.point
    return n

def into_turn(x, t, w, op):
    """an angle that goes round takes whole steps; whole turns fall away"""
    r = whole.words(w, op)[0]
    if x.point == "rot2": return x
    if x.point or x.kind != t.kind: meet(x, t, op)
    if x.how == "f32": raise No("Q25502", "`%s`" % op)
    n = floats.into(x, Num(-LONG * 2, LONG * 2 - 1, t.unit, kind=t.kind), [r] if r else [], op)
    return Num(0, TURN - 1, t.unit, lambda v: int(n.at(v) * n.unit / t.unit) % TURN, kind=t.kind, type=t, point="rot2")

def turns(n, op, a):
    """what an angle `rot2<u16>` can do"""
    x, y = a[0], a[1] if len(a) > 1 else None
    t = next(z for z in a if isinstance(z, Num) and z.point == "rot2")
    if op == ".signed": return Num(-TURN // 2, TURN // 2 - 1, t.unit, lambda v: (x.at(v) + TURN // 2) % TURN - TURN // 2, kind=t.kind)
    if op == ".wind":
        k = whole.whole(y, op)
        return Num(0, TURN - 1, t.unit, lambda v: x.at(v) * k.at(v) % TURN, kind=t.kind, type=t.type, point="rot2")
    if op == "neg": return Num(0, TURN - 1, t.unit, lambda v: -x.at(v) % TURN, kind=t.kind, type=t.type, point="rot2")
    if op in ("+", "-", "==", "!="):
        for z in a:
            if bare(z): raise No("R25201", "`%s`" % op)
        p, q = (into_turn(z, t, [], op) for z in a)
        if op in whole.TRUTH: return truth(lambda v: whole.TRUTH[op](p.at(v), q.at(v)))
        return Num(0, TURN - 1, t.unit, lambda v: (p.at(v) + (q.at(v) if op == "+" else -q.at(v))) % TURN, kind=t.kind, type=t.type or t, point="rot2")
    if op in ("if", "catch"):
        if op == "if" and x.kind != BOOL: raise No("Q25209", "`%s`" % n.a[0].text)
        p, q = (into_turn(z, t, [], op) for z in a[-2:])
        return Num(0, TURN - 1, t.unit, lambda v: (p if x.at(v) else q).at(v), kind=t.kind, type=t.type or t, point="rot2")
    raise No("R25214", "`%s`: an angle that goes round is no number; `a.signed()` is one, and `a.wind(k)` is k times the angle" % op)

def rule(n, op, a, notes):
    """the law of one operator: which kinds meet, then the counts"""
    nums = [z for z in a if isinstance(z, Num)]
    if op == ".to": return whole.kept(into(a[0], a[1], a[2], op, never=n.never) if a[0].point != "rot2" or a[1].point == "rot2" else turns(n, op, a), op, a)
    if any(z.point == "rot2" for z in nums): return turns(n, op, a)
    if op in (".wind", ".signed"): raise No("R20204", "`%s` belongs to an angle `rot2<u16>`" % op)
    some = nums[1:] if op == "if" else nums
    if op in ALIKE:
        f = next((z for z in some if z.how == "f32"), None)
        if f:
            for k, z in enumerate(a):
                if isinstance(z, Num) and z in some: a[k] = as_f32(z, f, op)
            some = [z for z in (a[1:] if op == "if" else a) if isinstance(z, Num)]
    scale = next((z.point for z in some if z.point), False)
    if scale:
        x, y = some[0], some[1] if len(some) > 1 else None
        if op == "neg" and n.a[0].op == "const" and n.text[1:2] != "(": pass      # -5degC is a number
        elif op in ("+", "-", "+|", "-|", "+%", "-%"):
            both = x.point and y.point
            if both and (x.point != y.point or op != "-") or y.point and not x.point and op != "+": raise No("R25303" if x.kind == y.kind else "R25301", "`%s`: points of a scale" % n.text)
            meet(*(Num(0, 0, kind=z.kind, how=z.how, pct=z.pct) for z in (x, y)), op)
            step = next((z for z in (x, y) if not z.point), None)
            if scale == "Instant" and step and step.how == "f32": raise No("Q25502", "`%s`" % n.text)
            if scale == "Instant" and step and (step.lo * step.unit if step.how == "const" else step.unit) % TICK: raise No("R25009", "`%s`: an Instant counts ticks, and this is no whole number of them" % n.text)
            if both: scale = False
        elif op in ALIKE:
            for p, q in combinations(some, 2): meet(p, q, op)
        else: raise No("R25303", "`%s`: a point of a scale is not multiplied, divided or negated" % n.text)
    elif op in ALIKE:
        for p, q in combinations(some, 2): meet(p, q, op)
    r = floats.rule(n, op, a, notes)
    if r.kind != BOOL: r.point = scale
    return r

def law(n, names, notes):
    return whole.law(n, names, notes, rule)

# ---- times and ticks ----

def ticks(text):
    """how many ticks a wait counts so that it is never shorter than its time, whatever the phase and the clock; a period is a whole number of them"""
    word, d, f, tol = re.fullmatch(r"(wait|every) (\S+) ; (\S+)(?: \+/- (\S+))?", text).groups()
    d, f, tol = lines.value(d), lines.value(f), lines.value(tol) if tol else Q(0)
    if word == "every":
        if (d * f).denominator != 1: raise No("Q34808", "%s is %s ticks" % (d, d * f))
        return "%d ticks" % (d * f)
    n = ceil(d * f * (1 + tol)) + 1
    return "%d ticks, %sms to %sms" % (n, ms((n - 1) / (f * (1 + tol)), False), ms(n / (f * (1 - tol)), True))

def ms(v, up):
    """in milliseconds, six digits behind the point, rounded to the side that is safe"""
    v = v * 10 ** 9
    return lines.show(Q(ceil(v) if up else v.numerator // v.denominator, 10 ** 6))

def judge(text, ref):
    try: return (ticks(text), "") if re.match("(wait|every) ", text) else lines.judge(text, ref)
    except No as no: return no.args

if __name__ == "__main__":
    run(sys.modules[__name__])
