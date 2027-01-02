#!/usr/bin/env python3
"""Reference for chapter 4a: numbers with a bound. The true value lies at most  a + b * |x - z|  from the number x: a fixed part, and a share of the distance from z.
Python 3, standard library only. Counts, units and points follow number_law.py and quantities.py; this file adds the bound.

usage: python3 -I bounds.py <file> | --check <file> | -e '<line>'       as number_law.py

  names     v: mV<u16> +/- 40mV       +/- 2%       +/- (24mV, 1.3%)       +/- (0.1A, 1%, 5A)   the share counts from 5A;   d: Duty +/- 1%   from 49% to 51%
            r: reading<0..=4095, 0.8mV> +/- (4mV, 1%)       what `read()` gives: a count, the size of a step, and where the count 0 lies if not at 0
  words     v.hi   v.lo   v.nominal
  store     let w: V<u16> +/- 50mV = v       let w: mV<u16> +/- auto = r
  answer    behind the word of the number  +/- 0.024 and 1.3% from 5  ; with an input the value and its bound      3.812 +/- 0.073556
            a comparison of an end with a constant: what is computed, one comparison of the count                  bool: v < 3233
"""
import os
import sys
from fractions import Fraction as Q
from math import ceil, floor

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import lines                                                                      # noqa: E402
import number_law as whole                                                        # noqa: E402
import quantities                                                                 # noqa: E402
from lines import BOOL, No, Node, Num, run, truth                                 # noqa: E402
from quantities import exact, least, operand                                      # noqa: E402, F401

lines.METHODS.update({".hi": None, ".lo": None, ".nominal": None})
ENDS, NONE = (".hi", ".lo"), (Q(0), Q(0), Q(0))
AUTO = "auto"

def count(v, t):
    """an input for a reading is what it reads, not its count"""
    zero = getattr(t.type or t, "zero", None)
    return quantities.count(v - (zero.a[0].lo * zero.a[0].unit / t.unit if zero else 0), t)

def read_band(text, t):
    """a bound as a type writes it"""
    if text == AUTO: return AUTO
    parts, a, b, z = lines.split(text.strip("()")), Q(0), Q(0), Q(0)
    for k, p in enumerate(parts):
        c = lines.Parser(p.strip()).whole().a[0]
        v = c.lo * c.unit
        if c.pct and not t.pct: b = v                                # a share; beside a percentage 1% is a fixed part
        elif c.kind != t.kind or c.point and k < 2: raise No("R25303" if c.point else "R25201" if quantities.bare(c) else "R25301", "the bound `%s`" % p.strip())
        elif k and (a or b): z = v
        else: a = v
    if a < 0 or not 0 <= b < 1: raise No("Q25514", "the bound `%s`" % text)
    return a, b, z

def reading(args):
    """the number that a converter gives: zero + count * step"""
    lo, hi = (lines.value(z) for z in args[0].split("..="))
    step, *zero = (lines.Parser(z.strip()).whole() for z in args[1:])
    step = step.a[0]
    r = Num(int(lo), int(hi), step.lo * step.unit, kind=step.kind)
    r.zero = zero[0] if zero else None
    if zero and zero[0].op == "neg": c = zero[0].a[0].a[0]; r.zero = Node(zero[0].text, "const", lines.const(-c.lo * c.unit, c.kind))
    r.raw = True
    return r

lines.MORE["+/-"], lines.MORE["reading"] = read_band, reading

def bound(band, x):
    a, b, z = band
    return a + b * abs(x - z)

def most(x):
    """the greatest bound that x can have: at an end of its range"""
    return max(bound(x.band, x.lo * x.unit), bound(x.band, x.hi * x.unit)) if x.band else Q(0)

def flat(x):
    """the same bound with a share that counts from 0, for |x - z| is at most |x| + |z|"""
    a, b, z = x.band or NONE
    return a + b * abs(z), b

def side(x):
    """whether x never lies below the value from which its share counts, or never above it"""
    z = (x.band or NONE)[2]
    return 1 if x.lo * x.unit >= z else -1 if x.hi * x.unit <= z else 0

def size(x):
    return max(abs(x.lo * x.unit), abs(x.hi * x.unit))

def held(x, op):
    if x.band and any(x.band): raise No("R25401", "`%s`: the bound of a number would be lost here; write `.nominal`" % op)

def end(x, up):
    """the upper or the lower end in steps of x, rounded to the outside"""
    f = (lambda v: ceil(v + bound(x.band, v * x.unit) / x.unit)) if up else (lambda v: floor(v - bound(x.band, v * x.unit) / x.unit))
    r = Num(f(x.lo), f(x.hi), x.unit, lambda v: f(x.at(v)), x.how if x.how == "const" else "step", x.kind, pct=x.pct, point=x.point, type=None)
    r.end = up
    return whole.fits(r, "an end")

def rule(n, op, a, notes):
    nums = [z for z in a if isinstance(z, Num)]
    if op in (".hi", ".lo", ".nominal"):
        x = a[0]
        if x.band is None: raise No("R20204", "`%s` has no bound, so it has no `%s`" % (n.a[0].text, op))
        if op != ".nominal": return end(x, op == ".hi")
        return Num(x.lo, x.hi, x.unit, x.at, x.how, x.kind, pct=x.pct, point=x.point, type=x.type)
    if op in whole.TRUTH or op == "in":
        if op == "in": whole.in_order(*a[1:])
        for z in nums:
            if z.kind != BOOL and z.band: raise No("R25406", "`%s`: a number with a bound is compared by one end, `.hi` or `.lo`" % n.text)
        r = quantities.rule(n, op, a, notes)
        return threshold(n, op, r)
    if any(isinstance(m, Node) and m.op in ENDS for m in n.a): raise No("R25406", "`%s`: an end is taken of the whole, `(..).hi`" % n.text)
    if not any(z.band for z in nums) or op in ("and", "or", "not"): return quantities.rule(n, op, a, notes)
    if op == ".to": return whole.kept(into(a[0], a[1], a[2], op, n.a[0], notes, never=n.never), op, a)
    if any(z.how == "f32" for z in nums) or op in ("/_", "/^", "/~", "%", "&", "|", "^", "<<", ">>", "inv", "bits", "++", "+%", "-%", "sqrt"):
        for z in nums: held(z, op)
    r = quantities.rule(n, op, a, notes)
    if op == "if": nums = nums[1:]
    x, y = nums[0], nums[1] if len(nums) > 1 else None
    E = [most(z) for z in nums]
    v, c = next(((v, c) for v, c in ((x, y), (y, x)) if y is not None and c.how == "const" and v.how != "const" and v.band and not c.band), (None, None))      # a number with a bound, and a constant
    if r.how == BOOL or not any(z.band for z in nums): r.band = None
    elif op == "neg": r.band = (x.band[0], x.band[1], -x.band[2])
    elif op == "abs": r.band = (*flat(x), Q(0))
    elif op in ("+", "-") and v:
        (p, q, z), k = v.band, c.lo * c.unit
        r.band = (p, q, z + k) if op == "+" else (p, q, z - k) if c is y else (p, q, k - z)
    elif op in ("*", "/") and v and (op == "*" or c is y):
        k = c.lo * c.unit if op == "*" else 1 / (c.lo * c.unit)
        r.band = tuple(i * z for i, z in zip((abs(k), 1, k), v.band))
    elif op in ("+", "-", "+|", "-|"):                               # both on one side of the values from which they count: the distances add up too
        (a, b, z), (c, d, w), sign = x.band or NONE, y.band or NONE, 1 if op[0] == "+" else -1
        r.band = (a + c, max(b, d), z + sign * w) if any((a, b)) and any((c, d)) and side(x) and side(x) == sign * side(y) else (E[0] + E[1], Q(0), Q(0))
    elif op in ("*", "*|"):
        (a, b), (c, d) = flat(x), flat(y)
        r.band = (size(x) * c * (1 + b) + size(y) * a * (1 + d) + a * c, b + d + b * d, Q(0))
    elif op == "/":
        held(y, "/")
        r.band = (flat(x)[0] / (whole.gap(y) * y.unit), flat(x)[1], Q(0))
    elif op in ("min", "max", "clamp", "if", "catch"):               # one number with a bound beside exact ones keeps it: the ends of a number rise with it
        some = [z.band for z in nums if z.band and any(z.band)]
        r.band = some[0] if len(some) == 1 or some and op in ("if", "catch") and x.band == y.band else (max(E), Q(0), Q(0))
    else: raise No("R25401", "`%s`" % op)
    return r

def into(x, t, w, op, node=None, notes=None, held_=True, never=True):
    """a store or a .to: what is rounded joins the bound; a place without a bound takes no number that has one"""
    if not x.band and not t.band: return quantities.into(x, t, w, op, node, notes, held_, never)
    if x.band and t.how == "f32": held(x, op)
    if x.band and not t.band and op != ".to": held(x, op)
    if getattr(x, "raw", False) and not whole.words(w, op)[0] and op != ".to": w = [*w, ".round"]     # what `read()` gives has no type of its own
    r, s = whole.words(w, op)
    if s == ".wrap": held(x, ".wrap")
    n = quantities.into(x, t, w, op, node, notes, held_, never)
    band = x.band or NONE
    f = x.unit / t.unit if x.how != "const" else Q(1)
    lost = Q(0) if x.how != "over" and f.denominator == 1 else t.unit / 2 if r == ".round" else t.unit
    a, b, z = band
    n.band = (a + lost * (1 + b), b, z)
    if t.band and t.band != AUTO:                                    # the declared bound covers it at every number of the range
        for v in (n.lo * n.unit, n.hi * n.unit, z, t.band[2]):
            if n.lo * n.unit <= v <= n.hi * n.unit and bound(n.band, v) > bound(t.band, v):
                raise No("R25401", "`%s`: at %s the bound is %s, and the place takes %s" % (op, lines.show(v), lines.show(bound(n.band, v)), lines.show(bound(t.band, v))))
        n.band = t.band
    return n

def threshold(n, op, r):
    """an end of one name, with constant terms and factors, against a constant: one comparison of the count"""
    m, e = n.a[0], n.a[1]
    if m.op not in ENDS: m, e = e, m
    if op in ("in", "==", "!=") or m.op not in ENDS or e.num.how != "const": return r
    name, _, _ = whole.line(m.a[0])
    if name.op != "name": return r
    at = lambda k: bool(r.at({name.text: k}))
    lo, hi, first = name.num.lo, name.num.hi, at(name.num.lo)
    if at(hi) == first: return r
    while lo + 1 < hi:                                               # an end rises with its number: there is one place where the answer turns
        mid = (lo + hi) // 2
        lo, hi = (mid, hi) if at(mid) == first else (lo, mid)
    return truth(r.at, "%s %s %d" % (name.text, "<" if first else ">=", hi))

def spread(n, names):
    """a reading whose count 0 does not lie at 0 is a sum"""
    for k, x in enumerate(n.a):
        if isinstance(x, Node): spread(x, names)
    t = names.get(n.a[0]) if n.op == "name" else None
    if t is not None and t.type and getattr(t.type, "zero", None):
        n.op, n.a = "+", (Node(n.text, "name", n.a[0]), t.type.zero)
        n.raw = True

def law(n, names, notes):
    for x in names.values():
        if x.type and getattr(x.type, "raw", False):
            x.raw = True
            if x.type.zero and x.band and not getattr(x, "moved", False):       # the share counts from a value, and this is the number before the zero is added
                x.band, x.moved = (*x.band[:2], x.band[2] - x.type.zero.a[0].lo * x.type.zero.a[0].unit), True
    spread(n, names)
    r = whole.law(n, names, notes, rule)
    if getattr(n, "raw", False): r.raw = True
    return r

# ---- an answer ----

def band_text(n):
    if not n.band or n.kind == BOOL: return ""
    a, b, z = n.band
    return " +/- " + " and ".join([lines.show(a)] * bool(a or not b) + [lines.show(b * 100) + "%" + (" from " + lines.show(z) if z else "")] * bool(b))

def judge(text, ref):
    """as lines.judge, with the bound behind the answer and behind each value"""
    part = [x.strip() for x in text.split(";")]
    declared, body, inputs = part + [""] if len(part) == 2 else part if len(part) == 3 else ["", part[0], ""]
    try:
        import re
        names, notes = lines.names_of(declared, ref), []
        m = re.fullmatch(r"(let )?(\w+)(?:\s*:\s*(.*?))? (\+\||-\||\*\||\+%|-%|[-+*])?= (.*)", body)
        node = lines.Parser("%s %s (%s)" % m.group(2, 4, 5) if m and m.group(4) else m.group(5) if m else body).whole()
        n, out = law(node, names, notes), None
        if m and (m.group(3) or not m.group(1)):
            t = lines.read_type(m.group(3)) if m.group(1) else names[m.group(2)]
            n, out = into(n, t if m.group(1) else t.type, [".sat"] if t.sat else [], "=", node, notes), "ok"
        elif m and n.how != BOOL: operand(n, "let")
        out = ", ".join([(out or lines.describe(n, exact)) + band_text(n)] + notes)
        def value_at(env):
            try: v = n.at(env)
            except lines.Stop as stop: return str(stop)
            if n.how == BOOL: return str(bool(v)).lower()
            return exact(v, n) + (" +/- " + lines.show(bound(n.band, v * n.unit)) if n.band else "")
        return out + ("; " + " | ".join(value_at(lines.inputs_of(x, names, ref)) for x in inputs.split("|")) if inputs else ""), ""
    except No as no:
        return no.args

if __name__ == "__main__":
    run(sys.modules[__name__])
