#!/usr/bin/env python3
"""The reader of outcomes.py: a part of quartzite, text in, a tree out. Everything else is `cannot read` with its place.
What it reads is read by the grammar of chapter 2 too, but for blanks: it does not judge them."""
import re

TOKEN = re.compile(r"\s+|//[^\n]*|(\d+(?:us|ms|s)\b|\d+|\w+|\|>|!>|->|=>|==|!=|<=|>=|\.\.=|\.\.|[^\s\w])")
LEAVES = ("return", "break", "continue", "panic")
RESERVED = set("and as auto await break catch continue defer else errdefer false for if implies in let lock loop match mut none not or orelse "
               "panic retained return shared static true try var while within".split())
NOTHING = frozenset()


class NotRead(Exception):
    pass


class N:
    """A node of the tree: its kind, the place of its first token, and what it needs."""
    def __init__(self, kind, at, **d):
        self.kind, self.at = kind, at
        self.__dict__.update(d)


class T:
    """A type: a plain type, whether the value can be absent, and the errors in its place."""
    def __init__(self, ok, none=False, errs=NOTHING, auto=None):
        self.ok, self.none, self.errs, self.auto = ok, none, frozenset(errs), auto

    def plain(self):
        return not self.none and not self.errs

    def cases(self):
        """What a value of this type can be: `ok` with its value, `none`, an error by its name."""
        return ["ok"] * (self.ok is not None) + ["none"] * bool(self.none) + sorted(self.errs)


class Reader:
    def __init__(self, text):
        self.toks, self.k, self.sets, self.enums, self.fns, self.order, self.numbers = [], 0, {}, {}, {}, [], {0, 1}
        for n, line in enumerate(text.splitlines(), 1):
            self.toks += [(m.group(1), (n, m.start(1) + 1)) for m in TOKEN.finditer(line) if m.group(1)]
        self.toks += [("", (n + 1, 1))]
        while self.see():
            self.item()

    # ---- small tools
    def see(self, k=0):
        return self.toks[min(self.k + k, len(self.toks) - 1)][0]

    def at(self):
        return self.toks[self.k][1]

    def no(self):
        raise NotRead("cannot read `%s` at %d:%d" % ((self.see(),) + self.at()))

    def take(self, *words):
        if self.see() in words:
            self.k += 1
            return self.toks[self.k - 1][0]

    def want(self, *words):
        return self.take(*words) or self.no()

    def shape(self, pattern):
        """The next word, if it has this shape and is not reserved."""
        return self.want(self.see()) if re.fullmatch(pattern, self.see()) and self.see() not in RESERVED else self.no()

    def name(self):
        return self.shape("[a-z][a-z0-9_]*")

    def kind(self):
        return self.shape("[A-Z][A-Za-z0-9]*")

    def number(self, most=10 ** 9):
        return int(self.want(self.see())) if self.see().isdigit() and int(self.see()) <= most else self.no()

    def names(self, one, end):
        """Entries with a comma between them, and perhaps one behind the last."""
        out = []
        while not self.take(end):
            out.append(one())
            if self.see() != end:
                self.want(",")
        return out

    def alternatives(self, least):
        """The errors of a set that is written out, `A | B`; a name of a set stands for its members."""
        out, n = [], 0
        while not n or self.take("|"):
            m, n = self.kind(), n + 1
            out += self.sets.get(m, [m])
        return out if n >= least else self.no()

    # ---- items
    def item(self):
        if self.take("error"):
            name = self.kind()
            self.want("=")
            self.sets[name] = self.alternatives(1)
            self.want(";")
        elif self.take("enum"):
            name = self.kind()
            if self.take(":"):
                self.want("u8")
            self.want("{")
            self.enums[name] = self.names(self.name, "}") or self.no()
        else:
            pub = self.take("pub")
            at, word = self.at(), self.want("fn", "task") if not pub else self.want("fn")
            name = self.name()
            self.want("(")
            params = self.names(self.param, ")")
            gives = self.type() if word == "fn" and self.take("->") else T("void")
            waits = word == "fn" and bool(self.take("waits"))
            body = None if word == "fn" and (waits or self.see() == ";") else self.block()
            if waits and self.take("to"):                               # `waits to its end`: no limit stops it, so it is no way out
                self.want("its"), self.want("end")
                waits = False
            if body is None:
                self.want(";")
            self.fns[name] = N(word, at, name=name, params=params, gives=gives, waits=waits, body=body, pub=pub)
            self.order.append(name)

    def param(self):
        at, name = self.at(), self.name()
        self.want(":")
        return name, self.type(), at

    def type(self):
        none, errs, auto = bool(self.take("?")), [], None
        ok = self.take("u8", "bool", "void") or self.kind()
        if self.take("!"):
            at = self.at()
            if self.take("auto"):
                auto = at
            elif self.take("("):
                errs = self.alternatives(2)
                self.want(")")
            else:
                m = self.kind()
                errs = self.sets.get(m, [m])
        return T(ok, none, errs, auto)

    # ---- statements
    def block(self):
        at, body = self.at(), []
        self.want("{")
        while self.see() != "}":
            body.append(self.statement())
        end = self.at()
        self.want("}")
        return N("block", at, body=body, end=end)

    def statement(self):
        at, w = self.at(), self.see()
        if self.take("let"):
            name = self.name()
            typed = self.type() if self.take(":") else None
            self.want("=")
            s = N("let", at, name=name, typed=typed, e=self.expr())
        elif self.take("if"):
            c, a, b = self.logic(), self.block(), None
            if self.take("else"):
                b = self.statement() if self.see() == "if" else self.block()
            return N("if", at, c=c, a=a, b=b)
        elif w == "match":
            return self.match(False)
        elif self.take("for"):
            name = self.take("_") or self.name()
            self.want("in")
            lo, _, hi = self.number(), self.want(".."), self.number()
            return N("for", at, name=name, lo=lo, hi=hi, body=self.block())
        elif self.take("while", "loop"):
            c = self.logic() if w == "while" else None
            n = self.number() if self.take("bound") else None
            body = self.block()
            return N("loop", at, c=c, n=n, body=body, rest=self.block() if n is not None and self.take("orelse") else None)
        elif self.take("defer", "errdefer"):
            if self.see() == "{":
                return N("cleanup", at, word=w, body=self.block())
            a = self.at()
            one = self.leave(None, "panic") or N("expr", a, e=self.handled(), drop=False)
            s = N("cleanup", at, word=w, body=N("block", a, body=[one], end=a))
        elif self.take("within"):
            self.time()
            body, word = self.block(), self.at()
            return N("within", at, body=body, word=word, h=self.block() if self.take("catch") else None)
        elif self.take("_"):
            self.want("=")
            s = N("expr", at, e=self.expr(), drop=True)
        else:
            s = self.leave(self.expr) or N("expr", at, e=self.handled(), drop=False)
        self.want(";")
        return s

    def time(self):
        return self.want(self.see()) if re.fullmatch(r"\d+(us|ms|s)", self.see()) else self.no()

    def leave(self, value, *words):
        """return, break, continue, panic, or None; `value` reads what `return` gives."""
        at, w = self.at(), self.take(*(words or LEAVES))
        if w == "panic":
            self.want("("), self.want(".")
            s = N(w, at, name=self.name())
            self.want(")")
            return s
        return w and N(w, at, e=value() if w == "return" and self.see() not in (";", ",", "}", ")") else None)

    # ---- values, the loosest level first
    def expr(self):
        return self.either() if self.see() == "if" else self.match(True) if self.see() == "match" else self.handled()

    def either(self):
        at = self.at()
        self.want("if")
        c, a = self.logic(), self.branch()
        self.want("else")
        return N("either", at, c=c, a=a, b=self.either() if self.see() == "if" else self.branch())

    def branch(self):
        self.want("{")
        x = self.leave(self.expr)
        if x and x.kind != "panic":
            self.want(";")
        x = x or self.expr()
        self.want("}")
        return x

    def match(self, value):
        at, arms = self.at(), []
        self.want("match")
        e = self.logic()
        self.want("{")
        arms = self.names(lambda: self.arm(value), "}") or self.no()
        return N("match", at, e=e, arms=arms)

    def arm(self, value):
        at, pats = self.at(), [self.pattern()]
        while self.take("|"):
            pats.append(self.pattern())
        self.want("=>")
        return N("arm", at, pats=pats, way=self.block() if self.see() == "{" and not value else self.leave(self.attempt) or self.expr())

    def pattern(self):
        if self.take("_"):
            return ("rest",)
        if self.take("none"):
            return ("none",)
        w = self.take("ok", "error")
        if w == "error" and self.take("."):
            return ("error", self.kind())
        if w == "ok" and self.see() != "(":
            return ("ok", None)
        if w:
            self.want("(")
            v = self.name()
            self.want(")")
            return ("ok" if w == "ok" else "errors", v)
        if self.take("."):
            return ("in", {"." + self.name()})
        lo = self.number(255)
        hi = self.number(255) if self.take("..=") else lo
        self.numbers |= {lo, hi}
        return ("in", set(range(lo, hi + 1)))

    def handled(self):
        at, e = self.at(), self.attempt()
        if self.see() in ("orelse", "catch"):
            word, w = self.at(), self.want("orelse", "catch")
            e = N("handle", at, e=e, word=word, w=w, h=self.block() if self.see() == "{" else self.leave(self.attempt) or self.attempt())
        return e

    def attempt(self):
        at = self.at()
        return N("try", at, e=self.limited()) if self.take("try") else self.limited()

    def limited(self):
        at, e = self.at(), self.logic()
        first = True
        while self.see() in ("|>", "!>"):                               # x !> f(a, $) is: x, if it is there call it %, then f(a, %)
            mark, m, a = self.at(), self.want("|>", "!>"), self.at()
            hole = N("name", a, name="%")
            name, args = self.name(), self.args(hole) if self.see() == "(" else [hole]
            if hole not in args:
                raise NotRead("cannot read the step at %d:%d: no `$` in it" % a)
            e = N("bind", at, e=e, then=N("call", a, name=name, args=args), mark=mark, m=m, first=first)
            first = False
        return N("limit", at, e=e) if self.take("within") and self.time() else e

    def logic(self):
        at, e, w = self.at(), self.condition(), self.see()
        while w in ("and", "or") and self.take(w):
            e = N(w, at, a=e, b=self.condition())
        return e

    def condition(self):
        at = self.at()
        return N("not", at, e=self.compare()) if self.take("not") else self.compare()

    def compare(self):
        at, e = self.at(), self.primary()
        op = self.take("==", "!=", "<", ">", "<=", ">=")
        if op:
            e = N("compare", at, op=op, a=e, b=self.primary())
            self.numbers |= {x.v for x in (e.a, e.b) if x.kind == "value" and x.lit == "u8"}
        return e

    def args(self, hole=None):
        """The arguments of a call. In a step of a chain one of them, and only one, is `$`."""
        given = []

        def one():
            given.append(hole if hole and hole not in given and self.take("$") else self.expr())
            return given[-1]
        self.want("(")
        return self.names(one, ")")

    def primary(self):
        at, w = self.at(), self.see()
        if w.isdigit():
            return N("value", at, v=self.number(255), lit="u8")
        if self.take("true", "false"):
            return N("value", at, v=w == "true", lit="bool")
        if self.take("none"):
            return N("none", at)
        if self.take("("):
            e = self.expr()
            self.want(")")
            return e
        if self.take("."):
            return N("value", at, v="." + self.name(), lit="member")
        if w == "error" and self.see(1) == ".":
            self.k += 2
            return N("error", at, name=self.kind())
        name = self.name()
        return N("call", at, name=name, args=self.args()) if self.see() == "(" else N("name", at, name=name)
