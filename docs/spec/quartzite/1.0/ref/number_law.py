#!/usr/bin/env python3
"""Reference for chapter 3: what a number can be, what an operator makes of it, what enters a place. Python 3, standard library only.
This file has the law of exact numbers; floats.py adds `f32` and reads the same lines, lines.py reads and prints them.

usage: python3 -I number_law.py <file>            judges every line of the file
       python3 -I number_law.py --check <file>    compares each answer with the one that stands behind `=>`
       python3 -I number_law.py -e '<line>'       judges one line, and says why it is refused

A line is   <names> ; <expression or store> ; <inputs> => <answer>       `#` starts a comment; names and inputs may be missing.
  names     a: u16, x: fixed<i16, frac: 11>, n: u8 sat, const k = 1/3, const m: u8 = 0x0F
            behind a type stands what a test has proved: b: i8 != 0, c: u8 in 1..=9
  store     a = e     a += e     let y: T = e     let y = e              inputs    a=5 x=-1.25 | a=6 x=0
  answer    a number: its range, its step, its kind, the word that holds its count           -3..=7 step 1/2 V i32
            a constant: `const` and its value          a quotient: `quotient`, its range          a truth value: `bool`
            a comparison with a constant: what is computed, one comparison of a count        bool: raw < 1242
            a store: `ok`          a mistake: its code
            then each count that is multiplied though the program has no factor there: `, x * 512`
            then `;` and the value for each set of inputs: a number, true, false, panic or error.RangeError
"""
import operator
import os
import sys
from fractions import Fraction as Q
from functools import reduce
from itertools import combinations, product as every
from math import ceil, floor, gcd, isqrt

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
from lines import BOOL, PLAIN, No, Node, Num, Stop, const, exact, fits, in_order, run, truth      # noqa: E402, F401

ROUND = {".round": lambda v: floor(v + Q(1, 2)) if v >= 0 else -floor(Q(1, 2) - v), ".floor": floor, ".ceil": ceil,
         ".trunc": lambda v: floor(v) if v >= 0 else ceil(v)}
RANGE = (".sat", ".wrap", ".trap", ".check")
WHOLE = {"/_": floor, "/^": ceil, "/~": ROUND[".round"]}
TRUTH = {"<": operator.lt, "<=": operator.le, ">": operator.gt, ">=": operator.ge, "==": operator.eq, "!=": operator.ne}
FLIP = {"<": ">", "<=": ">=", ">": "<", ">=": "<=", "==": "==", "!=": "!="}
DO = {"+": operator.add, "-": operator.sub, "*": operator.mul, "min": min, "max": max, "clamp": lambda x, lo, hi: max(min(x, hi), lo),
      "&": operator.and_, "|": operator.or_, "^": operator.xor, "<<": lambda a, b: a << min(b, 99), ">>": lambda a, b: a >> min(b, 99)}

def count(v, t):
    if v.denominator != 1: raise ValueError("no whole number of steps of %s" % t.unit)
    return int(v)

def least(t):
    return 1

def common(p, q):
    """the coarsest step that holds both"""
    return Q(gcd(p.numerator, q.numerator), p.denominator * q.denominator // gcd(p.denominator, q.denominator)) if p and q else p or q

def root(v):
    """the root of v, to 400 bits where it is no fraction"""
    unit, r = Q(2) ** ((v.numerator.bit_length() - v.denominator.bit_length()) // 2 - 400), Q(isqrt(v.numerator), isqrt(v.denominator))
    return r if r * r == v else isqrt(floor(v / unit ** 2)) * unit

def sides(n):
    """the least and the greatest value that a constant can have: a root is known to 400 bits"""
    v = n.lo * n.unit
    return v - n.near, v + n.near

def told(f, n, op):
    """f of a constant, if its digits decide it"""
    a, b = (f(v) for v in sides(n))
    if a != b: raise No("R25009", "`%s`: a root is no fraction, and its digits do not decide this" % op)
    return a

# ---- what an operator takes ----

def operand(n, op):
    """no truth value, no outcome, no quotient"""
    if n.kind == BOOL: raise No("R25301", "`%s` of a truth value" % op)
    if n.out or n.how == "over": raise No("Q25802" if n.out else "Q25304", "`%s`" % op)
    return n

def one_kind(x, y, op):
    bare = [n.how == "const" and n.kind == PLAIN and n.pct < 1 for n in (x, y)]
    if x.kind != y.kind: raise No("R25201" if any(bare) and BOOL not in (x.kind, y.kind) else "R25301", "`%s`" % op)
    if x.kind == PLAIN and (x.pct > 0) != (y.pct > 0):               # 5 is no 5%
        raise No("Q25512", "`%s`: one has the sign %%, the other has not; `n * 1%%` or `r * 100%%` puts it on, `d / 1%%` or `d / 100%%` takes it off" % op)

def percent(op, xs):
    """the power of the sign %: above zero a number has it. A sum has it when all its parts have it, a root when its number has it"""
    p = [int(x.pct) for x in xs if isinstance(x, Num)]
    if op in ("*", "*|", "/"): return p[0] + p[1] if op != "/" else p[0] - p[1]
    if op == "sqrt": return max((p[0] + 1) // 2, 0)
    return min(p[op == "if":]) if op in ("neg", "abs", "+", "-", "+|", "-|", "+%", "-%", "min", "max", "clamp", "if", "catch", "%") else 0

def apart(x, y, op):
    """a root meets nothing but constants"""
    if (x.near or y.near) and "step" in (x.how, y.how): raise No("R25009", "`%s`: a root is no whole number of steps" % op)

def meet(xs, op, nodes, notes):
    """the operands, counted in the coarsest step that holds them all"""
    for x in xs: operand(x, op)
    for x, y in combinations(xs, 2): one_kind(x, y, op), apart(x, y, op)
    u, out = reduce(common, (x.unit for x in xs)), []
    for x, node in zip(xs, nodes):
        f = x.unit / u if x.unit else Q(1)
        scaled(x, f, node, notes)
        out.append(Num(x.lo * f, x.hi * f, u, lambda v, x=x, f=f: x.at(v) * f, x.how, x.kind, near=x.near, nz=x.nz * f))
        if any(z.how == "step" for z in xs): fits(out[-1], node.text)
    return out

def scaled(n, f, node, notes):
    """a note where a count is multiplied and the program has no factor there"""
    while node.op == "neg": node = node.a[0]
    if n.how == "step" and f != 1 and not (node.op in ("*", "/") and any(x.num.how == "const" for x in node.a)):
        notes.append("%s * %s" % ("(%s)" % node.text if node.op in DO and node.op not in ("min", "max", "clamp") else node.text, f))

def own(x, op):
    """the type that x has: a name, a field, an element, a call or a .to(T) has one"""
    if not operand(x, op).type: raise No("R25414", "`%s` wants a value that has a type: write .to(T)" % op)
    return x.type

def width(x, op):
    """how many bits x has: its type is a uN"""
    if x.kind == BOOL: raise No("Q25208", "`%s`" % op)
    t = own(x, op)
    if t.kind != PLAIN or t.pct or t.unit != 1 or t.lo or t.hi & (t.hi + 1): raise No("R25414", "`%s` wants a uN" % op)
    return t.hi.bit_length()

def whole(x, op, least=None):
    """a whole number without a kind, not below `least`; counted in ones"""
    if x.kind == BOOL: raise No("Q25208", "`%s`" % op)
    f = int(operand(x, op).unit)
    r = Num(int(x.lo * f), int(x.hi * f), at=lambda v: int(x.at(v) * f), how=x.how)
    if x.kind != PLAIN or x.pct > 0 or x.near or x.unit != f or least is not None and r.lo < least:
        raise No("R25414", "`%s` wants whole numbers%s" % (op, "" if least is None else " from %d" % least))
    return fits(r, op)

# ---- what an operator makes ----

def ends(op, xs, u, held=True, **more):
    """op of some numbers: its range goes from the least to the greatest of the values at the ends"""
    f = DO[op]
    c = [f(*e) for e in every(*((x.lo, x.hi) for x in xs))]
    if all(x.how == "const" for x in xs):
        far = [f(*(v / x.unit if x.unit else v for v, x in zip(e, xs))) for e in every(*(sides(x) for x in xs))] if any(x.near for x in xs) else c
        return const(c[0] * u, near=max(abs(v - c[0]) for v in far) * u, **more)
    r = Num(min(c), max(c), u, lambda v: f(*(x.at(v) for x in xs)), **more)
    return fits(r, op) if held else r

def gap(x):
    """the least count that x can have beside zero; 0 where x may be zero"""
    return x.nz if x.lo <= 0 <= x.hi else min(abs(x.lo), abs(x.hi))

def cuts(x, y, f=Q):
    """the ends of f(x / y): f is monotone between the ends of x and those of y below and above zero"""
    if not gap(y): raise No("Q45301", "the divisor may be zero")
    c = [f(Q(a) / b) for a in (x.lo, x.hi) for b in {y.lo, y.hi, -gap(y), gap(y)} if y.lo <= b <= y.hi]
    return min(c), max(c)

def product(x, y, op):
    for p, q in ((x, y), (y, x)):                                    # a quotient goes on: n / d * q is (n * q) / d
        if p.how == "over": return divide(product(p.over[0], q, op), p.over[1], op)
    k = tuple(a + b for a, b in zip(operand(x, op).kind, operand(y, op).kind))
    apart(x, y, op)
    if not x.unit or not y.unit: return const(Q(0), k)
    r = ends("*", [x, y], x.unit * y.unit, kind=k)
    r.nz = gap(x) * gap(y)                                           # no factor is zero
    return r

def twice(n):
    """a name, a field or an element times itself"""
    return n.op == "*" and n.a[0].op in ("name", "bits") and n.a[0].text == n.a[1].text

def square(x, op):
    """the range of x * x: never negative"""
    if operand(x, op).how == "const": return product(x, x, op)
    c = [x.lo ** 2, x.hi ** 2] + [x.nz ** 2] * (x.lo <= 0 <= x.hi)
    return fits(Num(min(c), max(c), x.unit ** 2, lambda v: x.at(v) ** 2, kind=tuple(2 * k for k in x.kind), nz=gap(x) ** 2), op)

def divide(x, y, op):
    if x.how == "over": return divide(x.over[0], product(x.over[1], y, op), op)
    if y.how == "over": return divide(product(x, y.over[1], op), y.over[0], op)
    if y.how == "const": told(lambda z: (z > 0) - (z < 0), operand(y, op), op)                 # the digits of a root have to tell it from zero
    (lo, hi), k = cuts(operand(x, op), operand(y, op)), tuple(a - b for a, b in zip(x.kind, y.kind))
    apart(x, y, op)
    if y.how != "const": return Num(lo, hi, x.unit / y.unit, lambda v: Q(x.at(v)) / y.at(v), "over", k, over=(x, y))
    v, (p, q) = y.lo * y.unit, sides(y)
    return product(x, const(1 / v, tuple(-b for b in y.kind), near=max(abs(1 / p - 1 / v), abs(1 / q - 1 / v))), op)

def words(w, op):
    """the rounding word and the range word of a .to, at most one each"""
    r, s = ["".join(z for z in w if z in some) for some in (ROUND, RANGE)]
    if r.count(".") > 1 or s.count(".") > 1 or len(r + s) != len("".join(w)): raise No("Q20327", "`%s`" % " ".join(w))
    return r, s

def divided(x, t, op):
    """the count that a .to divides, and the count that divides"""
    a, b = x.over or (x, const(Q(1)))
    f = a.unit / b.unit / t.unit
    for z, m in ((a, f.numerator), (b, f.denominator)): fits(Num(z.lo * m, z.hi * m), "%s, times %d" % (op, m))

def into(x, t, w, op, node=None, notes=None, held=True, never=True):
    """x in a place or type t; the words w name what may be lost; never: by their types no value fits"""
    if x.out or op != ".to" and x.how == "over": raise No("Q25802" if x.out else "Q25304", "`%s`" % op)
    one_kind(x, t, op)
    if t.kind == BOOL: return x
    (r, w), s = words(w, op), x.unit / t.unit
    turn = ROUND.get(r, lambda v: v)
    if x.near and r: told(lambda v: turn(v / t.unit), x, op)
    if node: scaled(x, s, node, notes)
    if not r and (x.how == "over" or x.near or s.denominator != 1 and (x.lo != x.hi or (x.lo * s).denominator != 1)):
        raise No("R25009", "`%s`: not every value is a whole number of steps of %s" % (op, t.unit))
    if held and x.how != "const": divided(x, t, op)
    def one(v):
        k = turn(v * s)
        if t.lo <= k <= t.hi: return k
        if w in (".sat", ".wrap"): return min(max(k, t.lo), t.hi) if w == ".sat" else t.lo + (k - t.lo) % (t.hi - t.lo + 1)
        raise Stop("panic" if w == ".trap" else "error.RangeError")
    lo, hi = turn(x.lo * s), turn(x.hi * s)
    if lo < t.lo or hi > t.hi:
        if not w or w in (".trap", ".check") and never and (hi < t.lo or lo > t.hi):
            raise No("Q25102" if x.how == "const" and not w else "R25001", "`%s`: %s to %s, outside %s to %s" % (op, lo, hi, t.lo, t.hi))
        if w == ".wrap": lo, hi = (one(x.lo),) * 2 if x.how == "const" else (t.lo, t.hi)
        else: lo, hi = min(max(lo, t.lo), t.hi), max(min(hi, t.hi), t.lo)
    n = const(lo * t.unit, t.kind, t.pct, type=t) if x.how == "const" else Num(lo, hi, t.unit, lambda v: one(x.at(v)), kind=t.kind, pct=t.pct, type=t)
    n.out = w == ".check"
    return kept(n, "=", [x])

def line(n):
    """the one name in n, and p and d such that n is p * name + d; or n itself"""
    hows = [z.num.how for z in n.a] if n.op in ("neg", "+", "-", "*", "/") else []
    if hows == ["step"] or sorted(hows) == ["const", "step"]:
        name, p, d = line(n.a[hows.index("step")])
        c = Q(-1) if n.op == "neg" else (lambda z: z.lo * z.unit)(n.a[hows.index("const")].num)
        if n.op in ("neg", "*"): return name, p * c, d * c
        if n.op == "/": return name, p / c, d / c
        return (name, -p, c - d) if n.op == "-" and hows[0] == "const" else (name, p, d + c if n.op == "+" else d - c)
    return n, Q(1), Q(0)

def compare(op, m, n, notes):
    """the truth of m op n; what is computed; the answer where the ranges already give it"""
    x, y, say = m.num, n.num, None
    if x.kind == y.kind == BOOL and op in ("==", "!="): return lambda v: TRUTH[op](x.at(v), y.at(v)), None, None
    if (x.near or y.near) and x.how == y.how == "const": told(lambda v: (v > 0) - (v < 0), rule(Node(op, "-", m, n), "-", [x, y], []), op)
    if sorted((x.how, y.how)) == ["const", "step"]:
        one_kind(operand(x, op), operand(y, op), op)
        if x.how == "const": op, m, y = FLIP[op], n, x
        name, p, d = line(m)
        if y.near: told(lambda v: floor((v - d) / p / name.num.unit), y, op), told(lambda v: ceil((v - d) / p / name.num.unit), y, op)
        x, t, op = name.num, (y.lo * y.unit - d) / p / name.num.unit, FLIP[op] if p < 0 else op
        step, k = t.denominator == 1, ceil(t) if op in ("<", ">=") else floor(t)
        if op in ("==", "!=") and not step: return lambda v: op == "!=", None, op == "!="
        y, say = Num(k, k, at=lambda _: k), "%s %s %d" % (name.text if name.op not in "&|^<<>>" else "(%s)" % name.text, op, k)
    else: x, y = meet([x, y], op, (m, n), notes)
    got = {TRUTH[op](a, b) for a in (x.lo, x.hi) for b in (y.lo, y.hi)}
    known = got.pop() if len(got) == 1 else None
    if op in ("==", "!=") and (x.hi < y.lo or y.hi < x.lo or x.nz and y.lo == y.hi == 0): known = op == "!="
    elif op in ("==", "!=") and not x.lo == x.hi == y.lo == y.hi: known = None
    return lambda v: TRUTH[op](x.at(v), y.at(v)), say, None if x.how == y.how == "const" else known

def join(c, xs, op, nodes, notes):
    """one of two values: the first where c holds"""
    if xs[0].kind == xs[1].kind == BOOL: return truth(lambda v: xs[0 if c(v) else 1].at(v))
    p, q = meet(xs, op, nodes, notes)
    if p.near or q.near: raise No("R25009", "`%s`: a root is no whole number of steps" % op)
    if p.how == q.how == "const" and p.lo == q.lo:
        r = const(p.lo * p.unit, p.kind)
        r.at = lambda v, k=r.lo: k if v is None else [(p if c(v) else q).at(v)] and k
        return r
    return fits(Num(min(p.lo, q.lo), max(p.hi, q.hi), p.unit, lambda v: (p if c(v) else q).at(v), kind=p.kind), op)

def bits(n, op, a):
    """<< >> & | ^ ~ x[k] x[h:l] a ++ b"""
    x, y = a[0], a[1] if len(a) > 1 else None
    if op in ("<<", ">>"):
        p, q = whole(x, op), whole(y, op, 0)
        if op == "<<" and q.hi > 64 and (p.lo or p.hi): raise No("R25101", "`%s` by up to %d" % (op, q.hi))
        return ends(op, [p, q], Q(1))
    if op in ("&", "|", "^"):
        p, q = whole(x, op, 0), whole(y, op, 0)
        top, w = 2 ** max(p.hi, q.hi).bit_length() - 1, []
        for z in a:                                                  # of two uN the result is the wider uN; a constant is as wide as it is long
            try: w.append(width(z, op) if z.type or z.how != "const" else (z.hi and int(z.unit)).bit_length())
            except No: break
        t = Num(0, 2 ** max(w) - 1) if len(w) == 2 and (x.type or y.type) else None
        if p.how == q.how == "const": return const(Q(DO[op](p.lo, q.lo)), type=t)
        lo, hi = {"&": (0, min(p.hi, q.hi)), "|": (max(p.lo, q.lo), top), "^": (0, top)}[op]
        return Num(lo, hi, at=lambda v: DO[op](p.at(v), q.at(v)), type=t)
    w, p = width(x, op), whole(x, op)
    if op == "inv": lo, hi, f, t = 2 ** w - 1 - p.hi, 2 ** w - 1 - p.lo, lambda v: 2 ** w - 1 - p.at(v), x.type
    elif op == "++":
        low, q = width(y, op), whole(y, op)
        if w + low > 64: raise No("R25101", "`%s` has %d bits" % (op, w + low))
        lo, hi, f, t = p.lo * 2 ** low + q.lo, p.hi * 2 ** low + q.hi, lambda v: p.at(v) * 2 ** low + q.at(v), Num(0, 2 ** (w + low) - 1)
    else:
        h, l = (whole(z, op, 0) for z in (y, a[-1]))
        if h.hi >= w: raise No("Q45302", "`%s`: a bit from 0 to %d" % (n.text, w - 1))
        if len(a) < 3: return truth(lambda v: p.at(v) >> h.at(v) & 1)
        if h.how != "const" or l.how != "const" or h.hi < l.hi: raise No("Q25707", "`%s`: two constants, the high end first" % n.text)
        t, f = Num(0, 2 ** (h.hi - l.hi + 1) - 1), lambda v: (p.at(v) >> l.hi) % 2 ** (h.hi - l.hi + 1)
        lo, hi = (f(None),) * 2 if x.how == "const" else (0, t.hi)
    return const(Q(lo), type=t) if x.how == "const" and (op != "++" or y.how == "const") else Num(lo, hi, at=f, type=t)

def panics(stop):
    """nobody catches a panic; an error is an answer"""
    if str(stop) == "panic": raise stop
    return True

def rule(n, op, a, notes):
    r = kept(law_of(n, op, a, notes), op, a)
    if op != ".to" and r.kind != BOOL and op in DO or op in ("/", "neg", "abs", "if", "catch", "%", "sqrt", *WHOLE): r.pct = percent(op, a)
    return r

def kept(r, op, a):
    """a panic on the way to an operand still comes, also where nothing is left of it, as in 0 * x"""
    late = [x for x in a if isinstance(x, Num) and x.late]
    r.late = bool(late) or op == ".to" and ".trap" in a[2] and a[0].how != "const"
    if late and op not in ("if", "catch", "and", "or"): r.at = lambda v, at=r.at: at(v) if v is None else [x.at(v) for x in late] and at(v)
    return r

def named(n):
    """a constant with a name stands in it: that can be another one tomorrow"""
    return n.op == "name" and (n.num.how == "const" or n.num.fix) or any(named(x) for x in n.a if isinstance(x, Node))

def law_of(n, op, a, notes):
    """the law of one operator; `a` are its operands"""
    x, y = a[0], a[1] if len(a) > 1 else None
    if op in ("and", "or", "not"):
        if any(z.kind != BOOL for z in a): raise No("Q25207", "`%s`" % op)
        return truth({"and": lambda v: x.at(v) and y.at(v), "or": lambda v: x.at(v) or y.at(v), "not": lambda v: not x.at(v)}[op])
    if op in TRUTH or op == "in":
        if op == "in": in_order(*a[1:])
        c = [compare(o, n.a[0], m, notes) for o, m in ([(op, n.a[1])] if op != "in" else [(">=", n.a[1]), ("<=", n.a[2])])]
        known = [k for _, _, k in c]
        if n.never and not named(n) and (False in known or all(known)): raise No("Q29901", "`%s` is always %s" % (n.text, False not in known))
        return truth(lambda v: all(t(v) for t, _, _ in c), " and ".join(s for _, s, k in c if s and k is None and False not in known))
    if op == "if":
        if x.kind != BOOL: raise No("Q25209", "`%s`" % n.a[0].text)
        return join(x.at, a[1:], op, n.a[1:], notes)
    if op == "catch":
        if not x.out: raise SyntaxError("`catch` behind a value that is no outcome (chapter 14)")
        def fails(v):
            try: x.at(v)
            except Stop as stop: return panics(stop)
        return join(lambda v: not fails(v), [Num(x.lo, x.hi, x.unit, x.at, x.how, x.kind, pct=x.pct), y], op, n.a, notes)
    if op == ".to": return into(x, a[1], a[2], op, never=n.never)
    if op == "neg": return product(x, const(Q(-1)), op)
    if op in ("*", "/"): return square(x, op) if twice(n) else (product if op == "*" else divide)(x, y, op)
    if op in ("+", "-", "min", "max", "clamp"):
        c = meet(a, op, n.a, notes)
        if op == "clamp" and c[1].hi > c[2].lo: raise No("Q25409", "`%s`" % n.text)
        return ends(op, c, c[0].unit, kind=x.kind)
    if op in ("+|", "-|", "*|", "+%", "-%"):                         # the exact result, brought into the type of the left side
        t = own(x, op)
        p, q = (x, y) if op == "*|" else meet([x, y], op, n.a, notes)
        r = product(x, y, op) if op == "*|" else ends(op[0], [p, q], p.unit, False, kind=p.kind)
        r.pct = percent(op, a)
        return into(r, t, [".sat" if op[1] == "|" else ".wrap"], op, held=op == "*|")
    if op in WHOLE or op == "%":
        p, q = meet([x, y], op, n.a, notes)
        (lo, hi), f, u, k = cuts(p, q, WHOLE.get(op, floor)), lambda v: WHOLE[op](Q(p.at(v)) / q.at(v)), Q(1), PLAIN
        if op == "%":
            if q.lo < 0: raise No("R25414", "`%s` wants a divisor above zero" % op)
            lo, hi, f, u, k = 0, min(q.hi - 1, p.hi if p.lo >= 0 else q.hi - 1), lambda v: p.at(v) % q.at(v), p.unit, p.kind
        return const(f(None) * u, k) if p.how == q.how == "const" else fits(Num(lo, hi, u, f, kind=k), op)
    if op == "abs":
        least, most = sorted(abs(z) for z in (operand(x, op).lo, x.hi))
        if x.how == "const": return const(most * x.unit, x.kind, near=x.near)
        return fits(Num(x.nz if x.lo <= 0 <= x.hi else least, most, x.unit, lambda v: abs(x.at(v)), kind=x.kind), op)
    if op == "sqrt":
        if x.how != "const": raise No("Q25502", "`sqrt` takes a constant or an f32")
        if x.lo < 0 or any(k % 2 for k in x.kind): raise No("R25414", "`%s`" % n.text)
        r = root(x.lo * x.unit) if x.lo else Q(0)
        return const(r, tuple(k // 2 for k in x.kind), near=0 if r * r == x.lo * x.unit and not x.near else root(sides(x)[1]) - root(sides(x)[0]) + r / 2 ** 398)
    if op in ("<<", ">>", "&", "|", "^", "inv", "bits", "++"): return bits(n, op, a)
    raise No("R20201", op)

def number(n, names, notes, rule):
    """the number of one node, from those of its parts"""
    if n.op == "const": return n.a[0]
    if n.text in ("true", "false"): return truth(lambda _: n.text == "true")
    if n.op != "name": return rule(n, n.op, [x.num if isinstance(x, Node) else x for x in n.a], notes)
    if n.a[0] in names: return names[n.a[0]]
    raise No("R20201", n.text)

def by_types(n, names, rule):
    """marks what never holds or never fits when each name has the whole range of its type; the number is None where that is refused"""
    for x in n.a: isinstance(x, Node) and by_types(x, names, rule)
    if any(isinstance(x, Node) and not x.num for x in n.a): n.num, n.never = None, False
    else:
        try: n.num, n.never = number(n, names, [], rule), False
        except No as no: n.num, n.never = None, no.args[0] == ("R25001" if n.op == ".to" else "Q29901")

def walk(n, names, notes, rule):
    for x in n.a: isinstance(x, Node) and walk(x, names, notes, rule)
    n.num = number(n, names, notes, rule)
    return n.num

def law(n, names, notes, rule=rule):
    """the number that n stands for. What a test has proved never makes a line refused, so the first walk uses the types alone"""
    by_types(n, {k: Num(x.type.lo, x.type.hi, x.unit, x.at, x.how, x.kind, pct=x.pct, type=x.type, point=x.point, band=x.band) if x.type and x.how != "const" and not x.fix else x for k, x in names.items()}, rule)
    return walk(n, names, notes, rule)

if __name__ == "__main__":
    run(sys.modules[__name__])
