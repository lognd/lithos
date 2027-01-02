#!/usr/bin/env python3
"""Reference for chapter 4b: `debounce` and `hyst`, what they store and when. Python 3, standard library only. Numbers and bounds are those of bounds.py.

usage: python3 -I stored_modes.py <file> | --check <file> | -e '<line>'
  debounce  static p: bool debounce(20ms) = false ; every 5ms, bounce 10ms ; 0 1 1 1 1 0 => 4 stores, 20ms at the latest, nothing shorter than 15ms ; 0 0 0 0 1 1
            the stored values as 0 and 1; `no period` where the task has none; `bounce` is the fact of the switch, `bounce ?` where nobody states it
  hyst      static low: bool hyst(on: hi < 3100mV, off: lo > 3500mV, trip_within: 300mV) = false ; v: mV<u16> +/- (24mV, 1.3%) ; 3600mV 3000mV 3200mV
            => on: v < 3036, off: v >= 3572 ; on for sure below 2.9725, off for sure above 3.6415 ; 0 1 1
            the numbers that are fed; the two comparisons of the count, the true values from which on each of them is certain, and the stored value after each feed
"""
import os
import re
import sys
from fractions import Fraction as Q
from math import ceil, floor

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import bounds                                                                     # noqa: E402
import lines                                                                      # noqa: E402
from lines import No, Parser, run                                                 # noqa: E402

# ---- debounce ----

def stores(d, period, word):
    """how many stores in a row bring a new value in"""
    n = d / period
    if n.denominator != 1 and word: n = Q((ceil if word == ".ceil" else floor)(n))
    if n.denominator != 1 or n < 2: raise No("Q27206", "%s is %s stores" % (lines.show(d), n))
    return int(n)

def debounce(n, first, values):
    """a value counts when it has come n times in a row"""
    s, c, out = first, 0, []
    for v in values:
        c = c + 1 if v != s else 0
        if c == n: s, c = v, 0
        out.append(s)
    return out

# ---- hyst ----

def edge(text):
    """`hi < x` or `lo > x`: only these are certain"""
    m = re.fullmatch(r"(hi|lo) (<|>) (.*)", text.strip())
    if not m or (m[1], m[2]) not in (("hi", "<"), ("lo", ">")): raise No("Q25612", "`%s`: write `hi < x` or `lo > x`" % text.strip())
    c = Parser(m[3]).whole()
    c = c.a[0] if c.op == "const" else lines.const(-c.a[0].a[0].lo * c.a[0].a[0].unit, c.a[0].a[0].kind, point=c.a[0].a[0].point)
    return m[1], c

def turn(x, side, limit):
    """the last count for which `hi < limit` holds, or the first one for which `lo > limit` does; None where none does"""
    t = limit.lo * limit.unit
    holds = (lambda k: bounds.end(x, True).at(k) * x.unit < t) if side == "hi" else (lambda k: bounds.end(x, False).at(k) * x.unit > t)
    x.at = lambda k: k
    lo, hi = x.lo, x.hi
    if side == "hi":
        if not holds(lo): return None
        while lo < hi: mid = (lo + hi + 1) // 2; lo, hi = (mid, hi) if holds(mid) else (lo, mid - 1)
    else:
        if not holds(hi): return None
        while lo < hi: mid = (lo + hi) // 2; lo, hi = (lo, mid) if holds(mid) else (mid + 1, hi)
    return lo

def certain(x, side, k):
    """the true value from which on every number that can be read lies on this side of the edge; None where all of them do"""
    k += 1 if side == "hi" else -1
    if not x.lo <= k <= x.hi: return None
    v = k * x.unit
    return v - bounds.bound(x.band, v) if side == "hi" else v + bounds.bound(x.band, v)

def hyst(x, on, off, within):
    if x.how != "step": raise No("Q25502", "`hyst` of an f32")
    if x.band is None: x.band = bounds.NONE
    (s1, c1), (s2, c2) = on, off
    if s1 == s2: raise No("Q25612", "both edges look to one side")
    for c in (c1, c2): bounds.quantities.meet(x, c, "hyst")
    if (c1.lo * c1.unit < c2.lo * c2.unit) != (s1 == "hi") or c1.lo * c1.unit == c2.lo * c2.unit: raise No("Q25604", "the two edges are crossed")
    k = [turn(x, *e) for e in (on, off)]
    if None in k: raise No("Q25605", "no number of this type gets past `%s`" % ("on" if k[0] is None else "off"))
    sure = [certain(x, e[0], i) for e, i in zip((on, off), k)]
    if any(x.band):
        if within is None: raise No("Q27211", "say how far from its edge the certain point may lie: `trip_within: ..`")
        for (side, c), p in zip((on, off), sure):
            if p is not None and abs(p - c.lo * c.unit) > within: raise No("Q25611", "certain only at %s, %s from the edge" % (lines.show(p), lines.show(abs(p - c.lo * c.unit))))
    return k, sure

def about(p, up):
    """a true value with four digits behind the point, rounded to the side that is safe"""
    return lines.show(Q(ceil(p * 10 ** 4) if up else floor(p * 10 ** 4), 10 ** 4))

def judge(text, ref):
    decl, context, *values = [z.strip() for z in text.split(";")]
    try:
        m = re.fullmatch(r"(static|var) (\w+): (\w+) (debounce|hyst)\((.*)\) = (true|false)", decl)
        if m[1] == "var": raise No("R25610", "what is remembered from release to release needs a `static`")
        if m[3] != "bool": raise No("R25301", "`%s` keeps a truth value" % m[4])
        first, args = m[6] == "true", lines.split(m[5])
        if m[4] == "debounce":
            if context == "no period": raise No("Q25609", "the task has no period")
            c = re.fullmatch(r"every (\S+?)(?:, bounce (\S+))?", context)
            d, period = lines.value(args[0]), lines.value(c[1])
            if c[2] == "?": raise No("Q07203", "nobody says how long the contact bounces")
            n = stores(d, period, args[1].strip() if args[1:] else None)
            if c[2] and n * period < lines.value(c[2]): raise No("Q25608", "the contact bounces for %s" % c[2])
            out = "%d stores, %sms at the latest, nothing shorter than %sms" % (n, lines.show(n * period * 1000), lines.show((n - 1) * period * 1000))
            return out + (" ; " + " ".join("%d" % s for s in debounce(n, first, [z == "1" for z in values[0].split()])) if values else ""), ""
        names = lines.names_of(context, ref)
        name, x = next(iter(names.items()))
        part = {k.strip(): v for k, v in (a.split(":", 1) for a in args)}
        w = part.get("trip_within")
        (on, off), sure = hyst(x, edge(part["on"]), edge(part["off"]), None if w is None else lines.value(w))
        low = edge(part["on"])[0] == "hi"
        say = ["%s: %s %s %d" % (word, name, "<" if side else ">=", k + 1 if side else k) for word, k, side in (("on", on, low), ("off", off, not low))]
        tell = ["%s for sure %s" % (word, "everywhere" if p is None else ("below " if side else "above ") + about(p, not side)) for word, p, side in (("on", sure[0], low), ("off", sure[1], not low))]
        s, out = first, []
        for z in values[0].split() if values else []:
            v = bounds.count(lines.value(z) / x.unit, x)
            if not x.lo <= v <= x.hi: raise ValueError(z)
            s = True if (v <= on if low else v >= on) else False if (v >= off if low else v <= off) else s
            out.append("%d" % s)
        return ", ".join(say) + " ; " + ", ".join(tell) + (" ; " + " ".join(out) if out else ""), ""
    except No as no:
        return no.args

law, into, operand, least, exact, count = bounds.law, bounds.into, bounds.operand, bounds.least, bounds.exact, bounds.count

if __name__ == "__main__":
    run(sys.modules[__name__])
