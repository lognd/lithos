#!/usr/bin/env python3
"""Reference for chapter 4a: the text that `print` makes of a value. Python 3, standard library only. Names, types and bounds are those of bounds.py.

usage: python3 -I printed.py <file> | --check <file> | -e '<line>'
  a line    v: mV<u16> +/- (24mV, 1.3%) ; "batt {v}\\n" ; v=3812mV | v=0mV => batt 3812 +/- 74 mV\\n | batt 0 +/- 24 mV\\n ; at most 25
  a hole    {v}   {v:V}   {v:.2}   {v:.2V}   {v:[V/A]}   {v.nominal}   {v.hi}
  answer    the text for each set of inputs, then the greatest number of bytes that it can have; or the code of a mistake
"""
import os
import re
import sys
from fractions import Fraction as Q
from math import ceil, floor

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import bounds                                                                     # noqa: E402
import lines                                                                      # noqa: E402
import number_law as whole                                                        # noqa: E402
from bounds import count, exact, into, law, least, operand                       # noqa: E402, F401
from lines import BOOL, KIND, No, Node, run                                       # noqa: E402

HOLE = re.compile(r"\{([a-z_]\w*(?:\.\w+)*)(?::(\.\d+)?(\[[^\]]*\]|%|[A-Za-z]\w*)?)?\}")

def round_(v):
    return whole.ROUND[".round"](v)

def digits(p, d):
    """the whole number p of units of the d-th digit behind the point; before the point for a negative d"""
    s = "%0*d" % (max(d, 0) + 1, abs(p))
    s = s + "0" * -d if d < 0 and p else s
    return "-" * (p < 0) + (s[:-d] + "." + s[-d:] if d > 0 else s)

def not_printable(name, what):
    raise No("Q25530", "`{%s}`: %s" % (name, what))

class Hole:
    """one pair of braces: its value, its unit and its digits"""
    def __init__(self, name, places, unit, names):
        parts = name.split(".")
        n = Node(parts[0], "name", parts[0])
        for w in parts[1:]:
            if "." + w not in lines.METHODS: raise No("R20204", "`%s`" % name)
            n = Node(name, "." + w, n)
        x = self.x = bounds.law(n, names, [])
        self.k = None
        if x.out or x.how in ("over", "any"): raise No("Q25802", name)
        if x.point == "rot2": not_printable(name, "an angle that goes round; print `a.signed()`")
        if x.how == BOOL:
            if places or unit: not_printable(name, "a truth value is `true` or `false`, without digits or a unit")
            return
        self.unit = (unit or "").strip("[]") or getattr(names[parts[0]].type, "head", "") or ("degC" if x.point == "degC" else "s" if x.point else "%" if x.pct > 0 and x.kind == lines.PLAIN else lines.kind_name(x.kind).strip(" []"))
        size, kind = lines.unit(self.unit) if self.unit else (Q(1), lines.PLAIN)
        if kind != x.kind: raise No("R25314" if kind[:5] == x.kind[:5] and self.unit else "R25301", "`{%s:%s}`" % (name, unit))
        if (self.unit == "degC") != (x.point == "degC"): raise No("R25303", "`{%s:%s}`" % (name, unit))
        self.size, self.band, self.free = size, x.band if x.band and any(x.band) else None, not places
        step, self.k = x.unit / size, int(places[1:]) if places else None
        if self.k is not None and self.k > 9: not_printable(name, "at most nine digits behind the point")
        if self.k is None:
            if x.how == "f32": not_printable(name, "an `f32` has no step; say how many digits, `{%s:.2}`" % name)
            fine = (lambda k: (step * x.lo * 10 ** k).denominator == 1) if x.how == "const" else lambda k: Q(1, 10 ** k) <= step
            self.k = next((k for k in range(4) if fine(k)), 4)
        if x.how == "step":                                          # the count is multiplied and divided as by a `.to` with this digit as its step
            f = x.unit / size * Q(10) ** self.k
            whole.fits(lines.Num(x.lo * f.numerator, x.hi * f.numerator), "print")

    def text(self, count):
        if self.k is None: return "true" if count else "false"
        v, k = count * self.x.unit / self.size, self.k
        e = bounds.bound(self.band, v * self.size) / self.size if self.band else Q(0)
        while True:
            ten = Q(10) ** k
            p = round_(v * ten)
            q = ceil(e * ten + abs(v * ten - p))                     # from the number that is printed the bound reaches to both ends
            if not self.band or q < 100 or not self.free: break
            k -= 1                                                   # the bound has two digits at most, and the value ends at the same digit
        return digits(p, k) + (" +/- " + digits(q, k) if self.band else "") + (" " + self.unit if self.unit else "")

    def longest(self):
        """no text of a value is longer: for each digit at which a text can end, the longest number and the longest bound with it"""
        if self.k is None: return 5
        x, k, long, behind = self.x, self.k, 0, 1 + len(self.unit) if self.unit else 0
        number = lambda k: max(len(digits(round_(z * x.unit / self.size * Q(10) ** k), k)) for z in (x.lo, x.hi))
        if not self.band: return number(k) + behind
        least, most = (bounds.bound(self.band, v) / self.size for v in (min(max(self.band[2], x.lo * x.unit), x.hi * x.unit), max((x.lo * x.unit, x.hi * x.unit), key=lambda v: bounds.bound(self.band, v))))
        q = lambda k: ceil(most * Q(10) ** k + (Q(1, 2) if (x.unit / self.size * Q(10) ** k).denominator > 1 else 0))      # what rounding the number adds
        if not self.free: return number(k) + 5 + len(digits(q(k), k)) + behind
        while ceil(least * Q(10) ** k) > 99: k -= 1
        while True:                                                  # one digit less can make a number longer: 7.5 +/- 99 is printed as 10 +/- 110
            long = max(long, number(k) + 5 + len(digits(min(q(k), 99), k)) + behind)
            if q(k) <= 99: return long
            k -= 1

def judge(text, ref):
    declared, body, *inputs = [z.strip() for z in re.split(r"\s;\s(?=\"|[a-z]\w*=)|^;\s*|(?<=\")\s*;\s*", text) if z is not None and z.strip()] if text[0] != ";" else ["", *[z.strip() for z in text[1:].split(";")]]
    try:
        names = lines.names_of(declared, ref)
        body = body.strip()[1:-1]
        holes, rest = [], HOLE.sub("", body)
        if "{" in rest.replace("\\{", ""): raise SyntaxError("a brace that is no hole in %r" % body)
        for m in HOLE.finditer(body): holes.append(Hole(m[1], m[2], m[3], names))
        size = sum(h.longest() for h in holes) + len(re.sub(r"\\x..|\\.", "x", rest))
        out = []
        for z in inputs[0].split("|") if inputs else []:
            env, it = lines.inputs_of(z, names, ref), iter(holes)
            out.append(HOLE.sub(lambda m: (lambda h: h.text(h.x.at(env)))(next(it)), body))
        return (" | ".join(out) + " ; " if out else "") + "at most %d" % size, ""
    except No as no:
        return no.args

if __name__ == "__main__":
    run(sys.modules[__name__])
