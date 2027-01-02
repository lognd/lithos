#!/usr/bin/env python3
"""Runs the sources in library_std/ as they stand, and compares them with library.txt. Python 3, standard library only.

usage: python3 -I library_run.py <file>...      the lines of library.txt; says for each function how many agree

Every expression is judged by the references of chapter 3, number_law.py and floats.py: they give its range, its step and its kind, or
the code with which a compiler refuses it. This file follows the statements, the calls and the tests (chapter 3a) round them. So a
source that runs here is well typed on each path that a line takes, and its numbers are those of the law, not of this file.
"""
import copy
import os
import re
import sys
from fractions import Fraction as Q

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(HERE)
import facts                                                                      # noqa: E402
import floats                                                                     # noqa: E402
import library as ref                                                             # noqa: E402
import lines                                                                      # noqa: E402
from lines import BOOL, No, Node, Num, Stop, const, truth                         # noqa: E402

class Bad(Exception): """the source is wrong"""
class Return(Exception): """a value on its way out of a function"""

class Rec:
    """a layout value; also `limits`, with lo and hi"""
    def __init__(self, name, args, f): self.name, self.args, self.f = name, args, f

class Arr:
    """what stands behind &[]T"""
    def __init__(self, v, item): self.v, self.item = v, item

class Other:
    """a type that is no number: layout, turn, unit (constants of a kind), range"""
    def __init__(self, how, name="", args=(), kind=lines.PLAIN): self.how, self.name, self.args, self.kind = how, name, list(args), kind

# ---- reading ----

TOKEN = re.compile(r"\s*(?://[^\n]*\n\s*)*(0x[0-9A-Fa-f]+|\d[\d_]*(?:\.\d+)?(?:e-?\d+)?|'.'|[A-Za-z_]\w*|\.\.=|\.\.|=>|->|<=|>=|==|!=|<<|>>|\+/-|\S)")
LEVELS = [("catch", "orelse"), ("or",), ("and",), ("==", "!=", "<=", ">=", "<", ">"), ("|", "^", "<<", ">>"), ("+", "-"), ("*", "/", "%")]

class Parser:
    """a small reader for the forms that the library uses; which texts are programs at all says 02_grammar.md"""
    def __init__(self, text):
        self.s, self.i = text + "\n", 0
        self.t = [(m[1], m.start(1), m.end(1)) for m in TOKEN.finditer(self.s) if not m[1].startswith("//")] + [("", len(self.s), len(self.s))]
    def at(self, *w): return self.t[self.i][0] in w
    def tight(self): return self.t[self.i][1] == self.t[self.i - 1][2]
    def take(self, *want):
        w = self.t[self.i][0]
        if not w or want and w not in want: raise Bad("%s expected at `%s`" % (want or "more", self.s[self.t[self.i][1]:][:40]))
        self.i += 1
        return w
    def maybe(self, w): return self.at(w) and bool(self.take())
    def close(self, end):
        """takes `end`; of a `>>` that closes two lists of types it takes one half"""
        w, a, b = self.t[self.i]
        if w != ">>" or end != ">": return self.maybe(end)
        self.t[self.i] = (">", a + 1, b)
        return True
    def many(self, end, one):
        out = []
        while not self.close(end):
            out.append(one())
            if not self.at(end, end + ">" if end == ">" else end): self.take(",")
        return out
    def opens(self): return self.at("<") and self.tight() and self.take()
    # a type is (word, arguments); the words "slice", "array", "unit", "opt" and "out" are ours
    def type(self):
        if self.maybe("?"): return ("opt", [self.type()])
        if self.maybe("&"):
            self.maybe("mut")
            if self.maybe("["): return ("slice", [self.take("]") and self.type()])
            return self.type()
        if self.maybe("["):
            if self.t[self.i + 1][0] == "]" and self.t[self.i][0].isdigit(): return ("array", [self.take() and self.take() and self.type()])
            u = self.unit()
            return ("unit", [u, self.many(">", self.targ)[0] if self.opens() else None])
        t = (self.take(), self.many(">", self.targ) if self.opens() else [])
        if self.maybe("+/-"): self.take("auto")
        return ("out", [t, self.take()]) if self.maybe("!") else t
    def targ(self):
        if self.at("frac"): return self.take() and self.take(":") and int(self.take())
        if not self.at("-") and not self.t[self.i][0][0].isdigit(): return self.type()
        lo = self.expr(len(LEVELS))
        return ("ends", [lo, self.take("..=") and self.expr(len(LEVELS))])
    def unit(self):
        out = ""
        while not self.maybe("]"): out += self.take()
        return out
    def items(self):
        out = {}
        while not self.at(""):
            self.maybe("pub")
            w, name = self.take("const", "layout", "error", "fn"), self.take()
            if name in out: raise Bad("R20203 duplicate_name: %s" % name)
            if w == "error":
                members = []
                while self.at("=", "|"): members.append(self.take() and self.take())
                out[name] = ("error", members)
                self.take(";")
                continue
            if w == "const":
                t = self.type() if self.maybe(":") else None
                out[name] = ("const", t, self.take("=") and self.expr())
                self.take(";")
                continue
            tp = self.many(">", self.take) if self.opens() else []
            if w == "layout": out[name] = ("layout", tp, self.many("}", lambda: (self.take(), self.take(":"), self.type())) if self.take("{") else [])
            else:
                p = self.many(")", self.param) if self.take("(") else []
                out[name] = ("fn", tp, p, self.type() if self.maybe("->") else None, self.block())
        return out
    def param(self):
        c, n = self.maybe("const"), self.take()
        return (n, self.type() if self.maybe(":") else None, c)
    def block(self):
        self.take("{")
        out = []
        while not self.maybe("}"): out.append(self.stmt())
        return out
    def stmt(self):
        if self.at("let", "var"): s = (self.take(), self.take(), self.type() if self.maybe(":") else None, self.take("=") and self.expr())
        elif self.maybe("return"): s = ("return", self.expr())
        elif self.maybe("require"): s = ("require", self.take(), self.take(":") and self.expr())
        elif self.maybe("for"): return ("for", self.take(), self.take("in") and self.expr(5), self.expr(5) if self.maybe("..") else None, self.block())
        elif self.maybe("if"):
            c, a = self.expr(), self.block()
            return ("if", c, a, ([self.stmt()] if self.at("if") else self.block()) if self.maybe("else") else [])
        else: s = ("set", self.expr(), self.take("=") and self.expr())
        self.take(";")
        return s
    def expr(self, k=0):
        if k == len(LEVELS): return ("un", self.take(), self.expr(k)) if self.at("-", "not") else self.postfix()
        a = self.expr(k + 1)
        while self.at(*LEVELS[k]):
            op = self.take()
            a = (op, a, self.maybe("return"), self.expr(1)) if k == 0 else ("bin", op, a, self.expr(k + 1))
        return a
    def postfix(self):
        w = self.take()
        if w == "(": a = self.expr(); self.take(")")
        elif w == "[": a = ("list", self.many("]", self.expr))
        elif w == ".": a = ("dot", self.take())
        elif w == "if":                                              # as a value: one expression in each branch
            c, x = self.expr(), self.take("{") and self.expr()
            self.take("}"), self.take("else")
            y = self.postfix() if self.at("if") else self.take("{") and self.expr()
            if not (y[0] == "if" and self.t[self.i - 1][0] == "}" and not self.at("}")) or self.at("}"): self.take("}")
            a = ("if", c, x, y)
        elif w[0] == "'": a = ("num", Q(ord(w[1])), "", w)
        elif w[0].isdigit():
            v, u = Q(int(w, 16)) if w[:2] == "0x" else Q(w.replace("_", "")), ""
            if self.tight() and self.maybe("["): u = self.unit()
            elif self.tight() and (self.at("%") or self.t[self.i][0][:1].isalpha()): u = self.take()
            a = ("num", v, u, w)
        else: a = ("name", w)
        while True:
            if self.maybe("."):
                m = self.take()
                if m != "to": a = ("field", a, m); continue
                t, words = self.take("(") and self.type(), []
                while self.maybe(","): words.append(self.take(".") + self.take())
                self.take(")")
                a = ("to", a, t, words)
            elif self.at("(") and self.tight(): self.take(); a = ("call", a, self.many(")", self.arg))
            elif self.at("[") and self.tight(): self.take(); a = ("index", a, self.expr()); self.take("]")
            else: return a
    def arg(self):
        if self.t[self.i + 1][0] == ":": return (self.take(), self.take(":") and self.expr())
        return (None, self.expr())

# ---- values: a Num of lines.py whose count is known ----

def fixed(n, **more):
    """the same number, its count computed once"""
    m, c = copy.copy(n), n.at(None)
    m.at = lambda _: c
    m.__dict__.update(more)
    return m

def of_type(t, c, more=None):
    """a value with the count c in a place of the type t: it has the range of its type"""
    if t.kind == BOOL: return truth(lambda _: c)
    return Num(t.lo, t.hi, t.unit, lambda _: c, t.how, t.kind, pct=t.pct, type=t)

def same(a, b):
    if isinstance(a, Num) and isinstance(b, Num): return (a.lo, a.hi, a.unit, a.how, a.kind, a.pct) == (b.lo, b.hi, b.unit, b.how, b.kind, b.pct)
    return isinstance(a, Other) and isinstance(b, Other) and a.how == b.how and a.name == b.name and all(map(same, a.args, b.args))

class Frame(dict):
    """the names of one call, and what its type parameters stand for"""
    types = {}

class Machine:
    def __init__(self, folder, period):
        self.items, self.period, self.now = {}, period, "?"
        for f in sorted(os.listdir(folder)):
            for name, item in (Parser(open(os.path.join(folder, f), encoding="ascii").read()).items() if f.endswith(".qz") else {}).items():
                if name in self.items: raise Bad("R20203 duplicate_name: %s" % name)
                self.items[name] = item

    # -- types --
    def unit(self, text, env):
        """the size and the kind of a unit; a type parameter stands for the unit of its type"""
        size, kind = Q(1), lines.PLAIN
        for sign, inner, name, power in re.findall(r"([*/]?)(?:\(([^)]*)\)|([A-Za-z0-9%]+))(?:\^(-?\d+))?", text):
            f, k = self.unit(inner, env) if inner else (getattr(env.types[name], "one", Q(1)), env.types[name].kind) if name in env.types else lines.unit(name)
            n = int(power or 1) * (-1 if sign == "/" else 1)
            size, kind = size * f ** n, tuple(a + n * b for a, b in zip(kind, k))
        return size, kind

    def type(self, t, env):
        n, args = t
        if n in env.types: return env.types[n]
        if n in ("slice", "array"): return Other("slice", args=[self.type(args[0], env)])
        if n in ("opt", "out"): return self.type(args[0], env)
        if n == "bool": return truth(None)
        if n == "duration": return Other("unit", kind=lines.unit("s")[1])
        if n == "rot2": return Other("turn")
        if n == "Range": return Other("range", kind=self.type(args[0], env).kind)
        if n in self.items: return Other("layout", n, [self.type(a, env) for a in args])
        if n == "unit" and args[1] is None: return Other("unit", kind=self.unit(args[0], env)[1])
        if n == "unit" or n in lines.UNIT:
            (size, kind), t = self.unit(args[0] if n == "unit" else n, env), self.type(args[-1], env)
            return Num(t.lo, t.hi, t.unit * size, how=t.how, kind=kind, one=size)
        ends = lambda a: "%s..=%s" % tuple(lines.show(self.number(e, env).at(None) * self.number(e, env).unit) for e in a[1])
        text = n if not args else "%s<%s>" % (n, ", ".join("frac: %d" % a if isinstance(a, int) else ends(a) if a[0] == "ends" else a[0] for a in args))
        return lines.read_type(text)

    # -- stores --
    def store(self, x, t, what):
        if isinstance(t, Other):
            if t.how in ("unit", "range"):
                for z in [x] if t.how == "unit" else x.f.values():
                    if z.how != "const" or z.kind != t.kind: raise Bad("R25301: a constant of another kind for %s" % what)
            return x
        if not isinstance(x, Num): raise Bad("R25301 at %s" % what)
        try: n = floats.into(x, t, [], "=")
        except No as no: raise Bad("%s at %s in %s: %s" % (no.args[0], what, self.now, no.args[1]))
        return of_type(t, n.at(None) if n.how != "const" else n.at(None) * n.unit / t.unit)

    def zero(self, t):
        if isinstance(t, Num): return of_type(t, False if t.kind == BOOL else Q(0) if t.how == "f32" else 0)
        _, tp, fields = self.items[t.name]
        env = Frame(); env.types = dict(zip(tp, t.args))
        return Rec(t.name, t.args, {n: self.zero(self.type(ty, env)) for n, _, ty in fields})

    def infer(self, t, x, types, tp):
        """a type parameter stands for the type of an argument; a bare constant has none"""
        n, args = t
        if n in tp:
            got = x if isinstance(x, Other) else getattr(x, "type", None)
            if got is None: return
            if n in types and not same(types[n], got): raise Bad("R25301: %s stands for two types in %s" % (n, self.now))
            types[n] = got
        elif isinstance(x, Rec):
            for a, b in zip(args, x.args): types.setdefault(a[0], b) if a[0] in tp else None
            for a, b in zip(args, x.args):
                if a[0] in tp and not same(types[a[0]], b): raise Bad("R25301: %s stands for two types in %s" % (a[0], self.now))
        elif n == "slice": self.infer(args[0], of_type(x.item, 0), types, tp)

    # -- calls --
    def call(self, name, args):
        _, tp, params, result, body = self.items[name]
        if len(params) != len(args): raise Bad("Q20327 at %s" % name)
        env, before, self.now = Frame(), self.now, name
        env.types = {}
        for (p, t, _), x in zip(params, args):
            if t is None: env.types[p] = x                           # a type as an argument
            else: self.infer(t, x, env.types, tp)
        if set(tp) - set(env.types): raise Bad("%s has no type in a call of %s: a bare constant has none" % (set(tp) - set(env.types), name))
        for (p, t, c), x in zip(params, args):
            if t is None: continue
            if c and isinstance(x, Num) and x.how != "const": raise Bad("%s of %s wants a constant" % (p, name))
            env[p] = x if c and isinstance(x, Num) and isinstance(self.type(t, env), Num) else self.store(x, self.type(t, env), p)
        try: self.run(body, env)
        except Return as r:
            x = r.args[0]
            if x == "zero": x = self.zero(self.type(result, env))
            if isinstance(x, str) and (result[0] != "out" or x not in self.items[result[1][1]][1]): raise Bad("Q25805: %s in %s" % (x, name))
            out = x if x is None or isinstance(x, str) else self.store(x, self.type(result, env), "the result")
            self.now = before
            return out
        raise Bad("Q25833: %s has no value at its end" % name)

    def run(self, body, env):
        for s in body:
            k = s[0]
            if k in ("let", "var"):
                if s[1] in env or s[1] in self.items: raise Bad("R20203 duplicate_name: %s in %s" % (s[1], self.now))
                t = self.type(s[2], env) if s[2] else None
                x = self.ev(s[3], env, t)
                env[s[1]] = x if t is None else self.store(x, t, s[1])
            elif k == "set":
                old, x = self.ev(s[1], env), self.ev(s[2], env)
                x = self.store(x, truth(None) if old.kind == BOOL else old.type, "a store")
                if s[1][0] == "name": env[s[1][1]] = x
                else: self.ev(s[1][1], env).f[s[1][2]] = x
            elif k == "return": raise Return(self.ev(s[1], env))
            elif k == "require":
                if not self.ev(s[2], env).at(None): raise ref.Refused(s[1])
            elif k == "for":
                if s[3] is None: seq = self.ev(s[2], env).v
                else:
                    lo, hi = self.ev(s[2], env), self.ev(s[3], env)
                    a, b = (int(z.at(None) * z.unit) for z in (lo, hi))
                    seq = [Num(a, b - 1, at=lambda _, i=i: i) for i in range(a, b)]
                for x in seq:
                    inner = Frame({**env, s[1]: x}); inner.types = env.types
                    self.block(s[4], inner, env)
            else:                                                    # if
                c = self.ev(s[1], env)
                if c.kind != BOOL: raise Bad("Q25209 in %s" % self.now)
                holds = c.at(None)
                self.block(s[2] if holds else s[3], self.told(s[1], env, holds), env)
                if not holds and s[2] and s[2][-1][0] == "return": env.update(self.told(s[1], env, False))

    def block(self, body, inner, env):
        """runs a block; what it stored into names of the body outside stays"""
        old = dict(inner)
        self.run(body, inner)
        for n in env:
            if inner[n] is not old[n]: env[n] = inner[n]

    def told(self, c, env, holds):
        """the names with what the test `c` proves of them (chapter 3a)"""
        out = Frame(env); out.types = env.types
        if c[0] == "un" and c[1] == "not": return self.told(c[2], env, not holds)
        if c[0] == "bin" and c[1] in ("and", "or"): return self.told(c[3], self.told(c[2], env, holds), holds) if (c[1] == "and") == holds else out
        if c[0] != "bin" or c[2][0] != "name" or c[1] not in facts.NOT or not isinstance(env.get(c[2][1]), Num): return out
        x, y, op = env[c[2][1]], self.ev(c[3], env), c[1] if holds else facts.NOT[c[1]]
        if x.how not in ("step", "f32") or y.kind == BOOL or op in ("==", "!="): return out
        up = op in (">", ">=")
        end = facts.beside((y.lo if up else y.hi) * y.unit / x.unit, up, op in ("<", ">"), x)
        out[c[2][1]] = fixed(x, lo=max(x.lo, end) if up else x.lo, hi=x.hi if up else min(x.hi, end))
        return out

    # -- values --
    def number(self, n, env):
        return self.node(n, env).num

    def node(self, n, env, want=None):
        """the expression as a node of lines.py, judged by the law"""
        k = n[0]
        if k == "num":
            (size, kind) = self.unit(n[2], env) if n[2] and n[2] != "%" else (Q(1, 100) if n[2] else Q(1), lines.PLAIN)
            x = Node(n[3], "const", const(n[1] * size, kind, n[2] == "%"))
            x.num = x.a[0]
            return x
        if k in ("bin", "if", "to", "un") or k == "call" and n[1][0] == "name" and n[1][1] in ("min", "max", "abs", "sqrt"):
            if k == "un": op, parts = {"-": "neg"}.get(n[1], n[1]), [self.node(n[2], env)]
            elif k == "bin":
                a = self.node(n[2], env)
                op, parts = n[1], [a, self.node(n[3], self.told(n[2], env, n[1] == "and") if n[1] in ("and", "or") else env)]
            elif k == "if": op, parts = "if", [self.node(n[1], env), self.node(n[2], self.told(n[1], env, True)), self.node(n[3], self.told(n[1], env, False))]
            elif k == "to": op, parts = ".to", [self.node(n[1], env), self.type(n[2], env), n[3]]
            else: op, parts = n[1][1], [self.node(e, env) for _, e in n[2]]
            x = Node("(%s)" % op, op, *parts)
            try: x.num = fixed_or_late(floats.rule(x, op, [z.num if isinstance(z, Node) else z for z in parts], []))
            except No as no: raise Bad("%s in %s: %s" % (no.args[0], self.now, no.args[1]))
            return x
        x = Node(*((n[1], "name") if k == "name" else ("a value", "field")), n[1])
        x.num = self.ev(n, env, want)
        return x

    def ev(self, n, env, want=None):
        k = n[0]
        if k in ("catch", "orelse"):
            try:
                x = self.ev(n[1], env)
                if x is not None: return fixed(x, out=False) if isinstance(x, Num) else x
            except Stop: pass
            if n[2]: raise Return(self.ev(n[3], env))
            return self.ev(n[3], env)
        if k == "name":
            w = n[1]
            if w in env: return env[w]
            if w in ("true", "false"): return truth(lambda _: w == "true")
            if w == "none": return None
            if w == "error": return Rec("error", [], None)
            if w == "period": return const(self.period, lines.unit("s")[1])
            if w in env.types: return env.types[w]
            if self.items.get(w, ("",))[0] != "const": raise Bad("R20201: %s in %s" % (w, self.now))
            _, t, e = self.items[w]
            t = self.type(t, Frame()) if t else None
            x = self.ev(e, Frame(), t)
            if isinstance(x, Arr): return Arr([self.store(v, t.args[0], w) for v in x.v], t.args[0])
            return x if t is None or not isinstance(x, Num) else fixed(floats.into(x, t, [], "const"), type=t)
        if k == "dot":
            if n[1] != "zero": raise Bad(".%s" % n[1])
            return "zero" if want is None else self.zero(want)
        if k == "list": return Arr([self.ev(e, env) for e in n[1]], None)
        if k == "index":
            a, i = self.ev(n[1], env), self.ev(n[2], env)
            if i.lo < 0 or i.hi * i.unit >= len(a.v): raise Bad("Q45302 in %s: %s to %s" % (self.now, i.lo, i.hi))
            return a.v[int(i.at(None) * i.unit)]
        if k == "field":
            x, f = self.ev(n[1], env), n[2]
            if isinstance(x, Num) and n[1][0] == "name" and n[1][1] in env.types: return const(Q(x.unit * {"step": 1, "lo": x.lo, "hi": x.hi}[f]), x.kind, x.pct)
            if isinstance(x, Arr): return const(Q(len(x.v)))
            return x if f == "nominal" else f if x.name == "error" else x.f[f]
        if k == "call" and (n[1][0] == "field" or n[1][1] not in ("min", "max", "abs", "sqrt")): return self.invoke(n[1][2] if n[1][0] == "field" else n[1][1], n[2], env, want)
        return self.node(n, env).num

    def invoke(self, name, args, env, want):
        if name in ("sin", "cos") and args and isinstance(self.ev(args[0][1], env), int):
            return Num(-32768, 32768, Q(1, 32768), lambda _, c={"sin": ref.sin_turn, "cos": ref.cos_turn}[name](self.ev(args[0][1], env)): c)
        if self.items[name][0] != "layout": return self.call(name, [self.ev(e, env) for _, e in args])
        _, tp, fields = self.items[name]
        given, types = {a: self.ev(e, env) for a, e in args}, {}
        if [a for a, _ in args] != [f for f, _, _ in fields]: raise Bad("Q25522 at %s" % name)
        if isinstance(want, Other) and want.name == name: types = dict(zip(tp, want.args))
        else:
            for f, _, t in fields:
                x = given[f]
                if t[0] in tp and isinstance(x, Num) and x.type is None and x.how == "f32": x = fixed(x, type=Num(-floats.MAX, floats.MAX, x.unit, how="f32", kind=x.kind, one=x.unit))
                self.infer(t, x, types, tp)
        inner = Frame(); inner.types = types
        return Rec(name, [types[p] for p in tp], {f: self.store(given[f], self.type(t, inner), f) for f, _, t in fields})

def fixed_or_late(n):
    """a number with its count, or, where a `.check` can fail, as it is"""
    return n if n.out else fixed(n) if n.how != "over" else n

# ---- from a line of the file to a call ----

def typed(num, unit=""):
    """i16/2048 of the reference, with a unit of our choice"""
    return Num(num.lo, num.hi, num.step, kind=lines.unit(unit)[1] if unit else lines.PLAIN, one=Q(1))

def real(unit="", top=None):
    top = floats.MAX if top is None else floats.near(Q(top))
    return Num(-top, top, how="f32", kind=lines.unit(unit)[1] if unit else lines.PLAIN, one=Q(1))

def show(x):
    """as the reference prints it"""
    if x is None: return "none"
    if isinstance(x, Rec): return ",".join(show(v) for v in x.f.values())
    return "%.9g" % float(x.at(None)) if x.how == "f32" else str(x.at(None))

def play(line, folder):
    head, calls = line.split(" : ", 1) if " : " in line else (line, "")
    name, *words = head.split()
    if name in ("sqrt", "sin_turn", "cos_turn"): return None         # operations of the language, no functions of the library
    nums = [ref.Num(w) for w in words if re.fullmatch(r"[iu]\d+/\d+", w)]
    c = dict(ref.setting(w) for w in words if "=" in w)
    ts = next((ref.time(w) for w in words if re.fullmatch(r"[\d.]+(s|ms|us)", w)), Q(1))
    m, k = Machine(folder, ts), lambda v, unit: const(v, lines.unit(unit)[1])
    q = typed(nums[0], "A") if nums else None
    u = typed(nums[1], "V") if len(nums) > 1 else None
    byte = lines.read_type("u8")
    try:
        if name == "number": return show_or(m, name, [Arr([of_type(byte, b) for b in calls.strip()[1:-1].encode()], byte), typed(nums[0], "m")])
        if name.startswith("crc"):
            more = [of_type(byte, c[z]) for z in ("poly", "init")] if name == "crc8" else []
            return ("0x%02X" if more else "0x%04X") % int(m.call(name, [Arr([of_type(byte, b) for b in bytes.fromhex(calls)], byte), *more]).at(None))
        out, st = [], None
        for call in calls.split():
            if call == "zero": st = None
            elif "=" in call: c.update([ref.setting(call)])
            elif name in ("pid", "pid_within"):
                lo, hi = (k(v, "V") for v in c["limits"])
                cfg = Rec("PidCfg", [q, u], {"kp": k(c["kp"], "V/A"), "ki": k(c["ki"], "V/A/s"), "kd": k(c["kd"], "V*s/A"), "d_filter": k(c["d_filter"], "s"), "limits": Rec("Range", [], {"lo": lo, "hi": hi})})
                st = st or m.zero(Other("layout", "PidState", [u]))
                r, y, *room = ref.ints(call)
                x = m.call(name, [of_type(q, r), of_type(q, y), cfg, st] + [of_type(u, n) for n in room])
                out.append("%s:%d:%s" % (show(x), st.f["i"].at(None), "%d" % st.f["f"].at(None) if st.f["on"].at(None) else "-"))
            elif name in ("lowpass", "rate_limit"):
                low = name == "lowpass"
                cfg = Rec("LowpassCfg", [], {"tau": k(c["tau"], "s")}) if low else Rec("RateCfg", [q], {z: k(c[z], "A/s") for z in ("up", "down")})
                st = st or m.zero(Other("layout", "LowpassState" if low else "RateState", [q]))
                out.append("%s:%d" % (show(m.call(name, [of_type(q, int(call)), cfg, st])), st.f["f"].at(None)))
            else: out.append(show_or(m, name, arguments(name, call, q, c, ts, k)))
        return " ".join(out)
    except ref.Refused as e:
        return "refused: %s" % e

def show_or(m, name, args):
    x = m.call(name, args)
    return x if isinstance(x, str) else show(x)

def arguments(name, call, q, c, ts, k):
    if name == "isqrt": return [of_type(lines.read_type("u32"), int(call))]
    if name == "circle_rest": return [of_type(typed(ref.Num("i16/2048"), "V"), n) for n in ref.ints(call)]
    if name == "clarke_park": return [of_type(q, ref.ints(call)[0]), of_type(q, ref.ints(call)[1]), ref.ints(call)[2]]
    if name == "inv_park": return [Rec("Dq", [q], {z: of_type(q, n) for z, n in zip("dq", ref.ints(call))}), ref.ints(call)[2]]
    if name == "svm": return [Rec("AlphaBeta", [q], {z: of_type(q, n) for z, n in zip(("alpha", "beta"), ref.ints(call))}), k(c["bus"], "A")]
    if name == "interp":
        x, y = typed(ref.Num("i32/1"), "A"), typed(ref.Num("i16/1"), "V")
        return [Arr([of_type(x, n) for n in c["xs"]], x), Arr([of_type(y, n) for n in c["ys"]], y), of_type(x, int(call))]
    f = lambda t, x: of_type(t, x.v)
    vec = lambda t, p: Rec("Vec3", [t], dict(zip("xyz", (f(t, x) for x in p))))
    quat = lambda p: Rec("Quat", [], dict(zip("wxyz", (f(plain, x) for x in p))))
    p, plain, ranged = ref.reals(call), real(top=1), real("m", 1000)
    if name in ("sin", "cos"): return [f(real("rad", 100), p[0][0])]
    if name == "atan2": return [f(real("m"), x) for x in p[0]]
    if name == "add": return [vec(ranged, v) for v in p]
    if name in ("dot", "cross"): return [vec(ranged, p[0]), vec(plain, p[1])]
    if name == "scale": return [vec(plain, p[0]), f(ranged, p[1][0])]
    if name == "length": return [vec(ranged, p[0])]
    if name == "direction": return [vec(ranged, p[0]), f(ranged, p[1][0])]
    if name in ("join", "inverse", "angles"): return [quat(v) for v in p]
    if name == "rotate": return [quat(p[0]), vec(ranged, p[1])]
    return [quat(p[0]), vec(real("rad/s", Q(1, 2) / ts), p[1])]      # turn

def main(files):
    folder = os.path.join(HERE, "library_std")
    good, bad = {}, 0
    for file in files:
        for raw in open(file, encoding="ascii"):
            text, _, want = (s.strip() for s in raw.split("#")[0].partition("=>"))
            if not text: continue
            try: got = play(text, folder)
            except (Bad, No) as e:                                   # two rules of the library are rules of numbers
                e = " ".join(map(str, e.args))
                got = "refused: 64 bits" if "R25101" in e else "refused: 16 bits" if "R25001 in count" in e else "NOT WELL TYPED: %s" % e
            if got is None: continue
            if got == want: good[text.split()[0]] = good.get(text.split()[0], 0) + 1
            else:
                bad += 1
                if bad < 12: print("DIFFERENT  %s\n  file    %s\n  source  %s" % (text, want, got))
    print("%d lines agree (%s), %d differ" % (sum(good.values()), ", ".join("%s %d" % p for p in sorted(good.items())), bad))
    return bad > 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
