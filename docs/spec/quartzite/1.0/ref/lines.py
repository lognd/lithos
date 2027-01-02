"""Reads the lines that the references of chapters 3 to 5 judge, and prints the answers. Python 3, standard library only.
A reference `ref` brings the laws: law(node, names, notes) gives the number of an expression, into(number, type, words, op, ..) the
number that is stored, operand(number, op) refuses what no operator takes, count(v, type) is a count that a name can have, least(type)
the count next to zero, exact(count, number) the text of a value."""
import re
import sys
from fractions import Fraction as Q
from functools import cache
from itertools import product as every

WORDS = [("i32", -2 ** 31, 2 ** 31 - 1), ("u32", 0, 2 ** 32 - 1), ("i64", -2 ** 63, 2 ** 63 - 1), ("u64", 0, 2 ** 64 - 1)]
PLAIN, BOOL = (0,) * 7, "bool"                                       # the kind of a number: the powers of m, kg, s, A, K, rad and rev
KIND = {"m": (1,), "kg": (0, 1), "s": (0, 0, 1), "A": (0, 0, 0, 1), "K": (0, 0, 0, 0, 1), "rad": (0,) * 5 + (1,), "rev": (0,) * 6 + (1,), "V": (2, 1, -3, -1), "W": (2, 1, -3),
        "ohm": (2, 1, -3, -2), "Hz": (0, 0, -1), "F": (-2, -1, 4, 2), "H": (2, 1, -2, -2), "C": (0, 0, 1, 1), "N": (1, 1, -2), "J": (2, 1, -2), "Pa": (-1, 1, -2)}
KIND = {s: k + (0,) * (7 - len(k)) for s, k in KIND.items()}
PREFIX = {"": Q(1), "p": Q(1, 10 ** 12), "n": Q(1, 10 ** 9), "u": Q(1, 10 ** 6), "m": Q(1, 1000), "k": Q(1000), "M": Q(10 ** 6), "G": Q(10 ** 9)}
UNIT = {p + s: (f * g, KIND[k]) for p, f in PREFIX.items() for s, g, k in [(s, Q(1), s) for s in KIND if s not in ("kg", "rev")]
        + [("g", Q(1, 1000), "kg"), ("bar", Q(10 ** 5), "Pa"), ("Ah", Q(3600), "C"), ("Wh", Q(3600), "J")]}
UNIT.update({"cm": (Q(1, 100), KIND["m"]), "hPa": (Q(100), KIND["Pa"]), "min": (Q(60), KIND["s"]), "h": (Q(3600), KIND["s"]), "d": (Q(86400), KIND["s"]), "%": (Q(1, 100), PLAIN),
             "ppm": (Q(1, 10 ** 6), PLAIN), "rev": (Q(1), KIND["rev"]), "deg": (Q(1, 360), KIND["rev"]), "rpm": (Q(1, 60), (0, 0, -1, 0, 0, 0, 1))})
UNIT["degC"] = Q(1), KIND["K"]                                       # a point of the scale; it stands alone
MORE, METHODS, ALIAS = {}, {}, {}                                    # what a reference adds: types by their first word; words behind a dot, with the number of their arguments or None; units of a program
class No(Exception): """a mistake: its code, and what it is about"""
class Stop(Exception): """a value that a word of .to turns away"""

class Num:
    """lo..=hi, counted in `unit`; at(v) is the count when the names have the values v. how: "step", whole numbers; "const", one number;
    "over", the quotient of the two numbers in `over`; "bool", a truth value. type: the type that the value has, if it has one.
    nz: the least count that is not zero, where a test has shown that the value is not zero. point: the scale on which it is a point."""
    def __init__(self, lo, hi, unit=Q(1), at=None, how="step", kind=PLAIN, **more):
        self.lo, self.hi, self.unit, self.at, self.how, self.kind = lo, hi, unit, at, how, kind
        self.out = self.sat = self.fix = self.point = self.late = False          # late: a panic can come on the way to it
        self.pct = self.near = 0                                     # the power of the sign %; how far a constant with a root can lie from the true one
        self.nz, self.over, self.type, self.say, self.band = 0, None, None, None, None
        self.__dict__.update(more)

    def word(self):
        return next((w for w, lo, hi in WORDS if lo <= self.lo and self.hi <= hi), None)

def const(v, kind=PLAIN, pct=0, near=0, type=None, point=False):
    c = (v > 0) - (v < 0)
    return Num(c, c, abs(v), lambda _: c, "const", kind, pct=pct, near=near, type=type, point=point)

def truth(at, say=None):
    return Num(0, 1, at=at, how=BOOL, kind=BOOL, say=say)

def fits(n, op):
    if not n.word(): raise No("R25101", "`%s` counts %s to %s" % (op, n.lo, n.hi))
    return n

def in_order(a, b):
    """a range that is written has its lesser end first, wherever it stands"""
    if a.how == b.how == "const" and a.kind == b.kind and a.lo * a.unit > b.lo * b.unit: raise No("Q25514", "a range with its greater end in front")

def unit(text):
    f, d = Q(1), PLAIN
    if re.search(r"\s", text): raise No("R25313", "`[%s]`: no blank stands in a unit" % text)      # 0.2[V / A] looks like an index
    text = re.sub(r"/\((.*?)\)", lambda m: "/" + m.group(1).replace("*", "/"), text)
    for sign, sym, power in re.findall(r"([*/]?)([A-Za-z]+|1|%)(?:\^(-?\d+))?", text):
        if sym != "1" and sym not in UNIT and sym not in ALIAS: raise No("R25313", sym)
        if sym == "degC" != text: raise No("R25303", "`[%s]`: in a compound unit a difference of temperature is K" % text)
        n, (g, e) = int(power or 1) * (-1 if sign == "/" else 1), UNIT.get(sym) or ALIAS.get(sym, (Q(1), PLAIN))
        f, d = f * g ** n, tuple(x + n * y for x, y in zip(d, e))
    return f, d

def signs(text):
    """the power of the sign % in a unit"""
    text = re.sub(r"/\((.*?)\)", lambda m: "/" + m.group(1).replace("*", "/"), text)
    return sum(int(power or 1) * (-1 if sign == "/" else 1) for sign, sym, power in re.findall(r"([*/]?)([A-Za-z]+|1|%)(?:\^(-?\d+))?", text) if sym in ("%", "ppm"))

def value(text):
    """a number as a type or an input writes it: a literal, one with a sign, a fraction of two"""
    def of(n):
        if n.op not in ("const", "neg", "/"): raise SyntaxError("%r is no number" % text)
        return n.a[0].lo * n.a[0].unit if n.op == "const" else -of(n.a[0]) if n.op == "neg" else of(n.a[0]) / of(n.a[1])
    return of(Parser(text).whole())

def split(text):
    """at the commas outside ( ) and the < > of a type"""
    out, round_, type_ = [""], 0, 0
    for before, c in zip(" " + (text or ""), text or ""):
        round_ += (c == "(") - (c == ")")
        type_ += (c == "<" and before not in " <") - (c == ">" and type_ > 0)
        if c == "," and not round_ and not type_: out.append("")
        else: out[-1] += c
    return out if text else []

def read_type(text):
    if "+/-" in text:                                                # a type with a bound, for a reference that knows bounds
        t, bound = (z.strip() for z in text.split("+/-"))
        t = read_type(t)
        t.band = MORE["+/-"](bound, t)
        return t
    head, args = re.fullmatch(r"\s*(\w+|\[[^\]]*\])\s*(?:<(.*)>)?\s*", text).groups()
    args, m = split(args), re.fullmatch(r"([ui])(\d+)", head)
    if head == "bool": return truth(None)
    if head in MORE: return MORE[head](args)
    if m:
        w = int(m.group(2))
        if not 1 <= w <= 64: raise No("R25223", "`%s`: an integer has 1 to 64 bits" % head)
        return Num(0, 2 ** w - 1) if m.group(1) == "u" else Num(-2 ** (w - 1), 2 ** (w - 1) - 1)
    if head == "Duty": head, args = "pct", ["u16", "0%..=100%"]
    if head == "pct" and args[0] not in ("u8", "u16"): raise No("Q25511", text)
    if head == "int": args = [""] + args
    if not args: return Num(0, 0, unit(head.strip("[]"))[0], how="any", kind=unit(head.strip("[]"))[1], pct=signs(head))      # a unit alone: the type of an exact constant
    t = read_type(args[0]) if args[0] else Num(-2 ** 99, 2 ** 99)
    if head == "fixed" and (t.how != "step" or t.kind != PLAIN or t.pct or t.unit != 1): raise No("R25223", "`%s`: a `fixed` counts in an integer" % text)
    if head == "fixed": return Num(t.lo, t.hi, Q(1, 2 ** int(args[1].split(":")[1])))
    if head in ("int", "pct"):
        s = Q(1) if head == "int" else Q(1, 100 if args[0] == "u8" else 10000)
        lo, hi = [value(v) / s for v in args[1].split("..=")] if args[1:] else (t.lo, t.hi)
        if not t.lo <= lo <= hi <= t.hi or lo % 1 or hi % 1 or not Num(lo, hi).word(): raise No("Q25514", text)
        return Num(int(lo), int(hi), s, pct=int(head == "pct"), width=head == "pct" and (8 if args[0] == "u8" else 16))
    f, d = unit(head.strip("[]"))
    if t.how in (BOOL, "any") or t.kind != PLAIN or t.pct: raise No("R20102", "`%s`: behind the unit stands a type of plain numbers" % text)
    return Num(t.lo, t.hi, t.unit * f, how=t.how, kind=d, pct=signs(head), point=head == "degC" and head, head=head.strip("[]"))

def same(x, t):
    """one type: whoever gets the place of another reads and writes it as its own type says. An array is a slice of its elements too"""
    if "array" in (x.how, t.how): return x.how == t.how and t.hi in (0, x.hi) and same(x.type, t.type)
    x = x.type or x
    return all(getattr(x, k) == getattr(t, k) for k in ("lo", "hi", "unit", "how", "kind", "point")) and (x.pct > 0) == (t.pct > 0)

class Node:
    def __init__(self, text, op, *a):
        self.op, self.a, self.text, self.num, self.open, self.never = op, a, text, None, False, True

TOKEN = re.compile(r"\s*(0x[0-9A-Fa-f_]+|0b[01_]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?(?:%|[A-Za-z]\w*|\[[^\]]*\])?|[a-z_]\w*|\.[a-z]\w*"
                   r"|\.\.=|<<|>>|[-+*]\||[-+]%|/[_^~]|[=!<>]=|\+\+|\S)")
LEVELS = [("catch",), ("and", "or"), ("==", "!=", "<=", ">=", "<", ">", "in"), ("&", "|", "^", "<<", ">>"), ("++",), ("+", "-", "+|", "-|", "+%", "-%"),
          ("*", "/", "%", "/_", "/^", "/~", "*|")]

class Parser:
    def __init__(self, text):
        self.s, self.i = text, 0
        self.t = [(m.group(1), m.start(1), m.end(1)) for m in TOKEN.finditer(text)] + [("", len(text), len(text))]

    def whole(self):
        n = self.expr()
        if self.i < len(self.t) - 1: raise SyntaxError("%r is left over in %r" % (self.s[self.t[self.i][1]:], self.s))
        return n

    def at(self, *w):
        return self.t[self.i][0] in w

    def take(self, *want):
        w = self.t[self.i][0]
        if not w or want and w not in want: raise SyntaxError("%s expected at %r in %r" % (want or "more", w, self.s))
        self.i += 1
        return w

    def node(self, start, *a):
        return Node(self.s[start:self.t[self.i - 1][2]], *a)

    def expr(self, level=0):
        start = self.t[self.i][1]
        if level == len(LEVELS):
            sign = {"-": "neg", "~": "inv", "not": "not"}.get(self.t[self.i][0])
            return self.node(start, sign, self.expr(level)) if sign and self.take() else self.postfix(start)
        n = self.expr(level + 1)
        while self.at(*LEVELS[level]):
            op, b = self.take(), [self.expr(level + 1)]
            if op == "in" and self.take("..="): b.append(self.expr(level + 1))
            for x in (n, *b):                                        # as the grammar has it: these want parentheses
                if x.open and (level == 3 or x.op in LEVELS[3] or level < 3 and x.op in LEVELS[level]) and (x.op != op or level in (0, 2)):
                    raise SyntaxError("`%s` beside `%s` wants parentheses in %r" % (x.op, op, self.s))
            n = self.node(start, op, n, *b)
            n.open = True
        return n

    def upto(self):
        """the text of a type, to the comma or bracket behind it"""
        start, deep = self.t[self.i][1], 0
        while deep or not self.at(",", ")"): deep += sum((c in "<([") - (c in ">)]") for c in self.take())
        return self.s[start:self.t[self.i][1]]

    def rest(self, read):
        """what `read` reads, again behind each comma, up to `)`"""
        out = []
        while self.take(",", ")") == ",": out.append(read())
        return out

    def postfix(self, start):
        w = self.take()
        if w == "(":
            n = self.expr()
            n.open = not self.take(")")
        elif w == "if":
            c = [self.expr()] + [self.expr() for mark in "{}" if self.take(mark) and (mark == "{" or self.take("else") and self.take("{"))]
            n = self.take("}") and self.node(start, "if", *c)
        elif w[0].isdigit():
            v, u = re.fullmatch(r"(0x\w+|0b\w+|[\d_]+(?:\.\d+)?(?:[eE][+-]?\d+)?)(.*)", w).groups()
            v = Q(int(v.replace("_", ""), 0)) if v[:2] in ("0x", "0b") else Q(v.replace("_", ""))
            f, d = unit(u.strip("[]"))
            n = self.node(start, "const", const(v * f, d, signs(u), point=u == "degC" and u))
        elif self.at("(") and self.take(): n = self.node(start, w, self.expr(), *self.rest(self.expr))
        else: n = self.node(start, "name", w)
        while self.at(".to", "[", *METHODS):
            w = self.take()
            if w == ".to": n = self.take("(") and self.node(start, w, n, read_type(self.upto()), self.rest(self.take))
            elif w != "[":
                h = [self.expr()] if METHODS[w] is not None and self.take("(") and METHODS[w] else []
                n = (METHODS[w] is None or self.take(")")) and self.node(start, w, n, *h)
            else:
                h = [self.expr()] + ([self.expr()] if self.at(":") and self.take() else [])
                n = self.take("]") and self.node(start, "bits", n, *h)
        return n

# ---- an answer ----

def show(v):
    k = next((k for k in range(40) if v.denominator and (10 ** k) % v.denominator == 0), None)
    if k is None: return str(v)
    s = str(abs(v.numerator) * 10 ** k // v.denominator).rjust(k + 1, "0")
    return "-" * (v < 0) + (s[:-k] + "." + s[-k:] if k else s)

SHORT = {"V": 2, "A": 2, "s": 2, "m": 2, "K": 2, "rad": 2, "rev": 2, "W": 2.4, "ohm": 2.4, "kg": 2.6, "N": 2.8, "J": 3, "Pa": 3, "F": 3.2, "H": 3.2, "C": 3.4}

@cache
def compounds():
    """the shortest name of each kind that up to three units make"""
    best, one = {}, [(s, p) for s in SHORT for p in (1, 2, 3, -1, -2, -3)]
    for terms in [(a,) for a in one] + [(a, b) for a in one for b in one if a[0] < b[0]] + [(a, b, c) for a, b, c in every(one, one, one) if a[0] < b[0] < c[0] and abs(c[1]) == 1 >= abs(b[1])]:
        k, cost = tuple(sum(p * KIND[s][i] for s, p in terms) for i in range(7)), sum(SHORT[s] + abs(p) for s, p in terms)
        if cost >= best.get(k, (99,))[0]: continue
        up, down = (["%s^%d" % (s, abs(p)) if abs(p) > 1 else s for s, p in sorted(terms, key=lambda t: list(SHORT).index(t[0])) if p * sign > 0] for sign in (1, -1))
        best[k] = cost, " [%s%s]" % ("*".join(up) or "1", "/" + ("(%s)" if down[1:] else "%s") % "*".join(down) if down else "")
    return best

def kind_name(k):
    if k == PLAIN: return ""
    if k in KIND.values(): return " " + next(s for s in KIND if KIND[s] == k)
    return compounds().get(k, (0, " [%s]" % "*".join("%s^%d" % z for z in zip(KIND, k) if z[1])))[1]

def exact(v, n):
    return show(Q(v) * n.unit)

def describe(n, print_=exact):
    if n.how == BOOL: return "bool" + (": " + n.say if n.say else "")
    kind = " " + n.point if n.point else kind_name(n.kind)
    if n.how == "const": return "const " + ("near %.12g" % float(n.lo * n.unit) if n.near else show(n.lo * n.unit)) + kind
    ends = "%s..=%s" % (print_(n.lo, n), print_(n.hi, n))
    if n.how in ("over", "f32"): return ("quotient " if n.how == "over" else "") + ends + (" f32" if n.how == "f32" else "") + kind + (" or error.RangeError" if n.out else "")
    return "%s step %s%s%s %s" % (ends, n.unit, kind, " or error.RangeError" if n.out else "", n.word())

def names_of(text, ref):
    """the names of a line, each with its type, what is proved about it, and whether its place saturates"""
    names = {}
    ALIAS.clear()
    for d in split(text):
        m, a = re.fullmatch(r"const (\w+)\s*(?::(.*?))? = (.*)", d.strip()), re.fullmatch(r"unit (\w+) = (.*)", d.strip())
        if a:
            if a[1] in UNIT or a[1] in ALIAS or a[1] in ("bits", "cycles"): raise No("R25315", a[1])
            c = Parser(a[2]).whole().a[0] if a[2][0].isdigit() else None
            ALIAS[a[1]] = (c.lo * c.unit, c.kind) if c else unit(a[2])
        elif m:
            c = ref.law(Parser(m.group(3)).whole(), names, [])
            names[m.group(1)] = ref.into(c, read_type(m.group(2)), [], "const") if m.group(2) else c
        else:
            k, t, sat, among, nz = re.fullmatch(r"\s*(\w+):\s*(.*?)(\s+sat)?(?:\s+in (.*)|\s*(!= 0))?\s*", d).groups()
            t = read_type(t)
            if t.how == "any": raise No("R20102", "`%s` alone says no number: write `%s<..>`" % (d.split(":")[1].strip(), d.split(":")[1].strip()))
            lo, hi = [ref.count(value(z) / t.unit, t) for z in among.split("..=")] if among else (t.lo, t.hi)
            if lo > hi: raise No("Q25514", d.strip())
            nz = ref.least(t) if nz else 0
            names[k] = Num(lo or nz, hi or -nz, t.unit, lambda v, k=k: v[k], t.how, t.kind, pct=t.pct, type=t, sat=bool(sat), nz=nz, point=t.point, band=t.band)      # a zero at an end leaves the range
    return names

def inputs_of(text, names, ref):
    env = {}
    for k, z in (w.split("=", 1) for w in text.split()):
        n = names[k]
        env[k] = z == "true" if n.how == BOOL else ref.count(value(z) / n.unit, n)
        if n.how != BOOL and not n.lo <= env[k] <= n.hi or n.nz and not env[k]: raise ValueError("%s=%s is no value of %s" % (k, z, k))
    return env

def judge(text, ref):
    """the answer to one line, and the reason of a refusal"""
    part = [x.strip() for x in text.split(";")]
    declared, body, inputs = part + [""] if len(part) == 2 else part if len(part) == 3 else ["", part[0], ""]
    try:
        names, notes = names_of(declared, ref), []
        m = re.fullmatch(r"(let )?(\w+)(?:\s*:\s*(.*?))? (\+\||-\||\*\||\+%|-%|[-+*])?= (.*)", body)
        node = Parser("%s %s (%s)" % m.group(2, 4, 5) if m and m.group(4) else m.group(5) if m else body).whole()
        n, out = ref.law(node, names, notes), None
        if m and (m.group(3) or not m.group(1)):
            t = read_type(m.group(3)) if m.group(1) else names[m.group(2)]
            n, out = ref.into(n, t if m.group(1) else t.type, [".sat"] if t.sat else [], "=", node, notes), "ok"
        elif m and n.how != BOOL: ref.operand(n, "let")
        out = ", ".join([out or describe(n, ref.exact)] + notes)
        def value_at(env):
            try: v = n.at(env)
            except Stop as stop: return str(stop)
            return str(bool(v)).lower() if n.how == BOOL else ref.exact(v, n)
        return out + ("; " + " | ".join(value_at(inputs_of(x, names, ref)) for x in inputs.split("|")) if inputs else ""), ""
    except No as no:
        return no.args

def run(ref):
    a, judge = sys.argv[1:], getattr(ref, "judge", globals()["judge"])
    if len(a) == 2 and a[0] == "-e": return print("    # ".join(filter(None, judge(a[1], ref))))
    if not a or a[-1].startswith("-"): sys.exit(ref.__doc__)
    lines, bad = [x.split("#")[0].strip() for x in open(a[-1])], 0
    for i, x in enumerate(lines, 1):
        text, _, want = (z.strip() for z in x.partition("=>"))
        try: got = judge(text, ref)[0] if x else want
        except Exception as e: got = "cannot be read: %s" % e
        if x and "--check" not in a: print(text, "=>", got)
        elif got != want: bad += print("line %d: %s => %s, expected %s" % (i, text, got, want)) or 1
    if "--check" in a:
        print("%d lines, %d differ" % (sum(map(bool, lines)), bad))
        sys.exit(bad > 0)
