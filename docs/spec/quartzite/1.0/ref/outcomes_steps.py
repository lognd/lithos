#!/usr/bin/env python3
"""Second program for page 6: a compiler that reads a body once, from left to right, and writes steps with jumps, and a small machine for them.
There is no tree. A cleanup is read again at every way out that runs it. Findings about ways come from walking every way through the steps
one by one, each with the cases of the values that lie on its stack; nothing is joined. Whether a `match` is complete is found by trying every value. It has its own reader and shares no line with
outcomes.py. usage: results(text) gives the lines that outcomes.py gives."""
import re

WAYS = ("return", "break", "continue", "panic")
WORDS = set(WAYS) | set("let var static retained if else match for in while loop orelse catch as within defer errdefer lock".split()) \
    | set("try await and or not none true false implies shared mut auto".split())
PLAIN = frozenset()


class Unread(Exception):
    pass


class Lost(tuple):
    """The type of `e catch v` with a `v` that calls nothing: where its value goes nowhere, the error is gone without a trace."""


class Program:
    def __init__(self, text):
        self.tok = []
        for n, line in enumerate(text.split("\n")):
            line = line.split("//")[0]
            for m in re.finditer(r"[A-Za-z_]\w*|\d\w*|\.\.=|[|!]>|[-=]>|[=!<>]=|\.\.|\S", line):
                self.tok.append((m.group(), n + 1, m.start() + 1))
        self.tok.append(("", 0, 0))
        self.sets, self.enums, self.fns, self.found, self.made, self.nums = {}, {}, {}, set(), {}, {0, 1}
        i = 0
        while self.tok[i][0]:
            i = self.top(i)
        for name in self.fns:
            self.make(name)
        self.stopped = {name for name, f in self.fns.items() if f["pub"]}
        while True:                                                     # who can be stopped: again and again, until nobody is added
            more = {g for b in self.made.values() if b for g, how in b.calls if how == 2 or (how == 1 and b.name in self.stopped)} - self.stopped
            if not more:
                break
            self.stopped |= more
        for b in self.made.values():
            if b:
                b.walk(b.name in self.stopped)

    def top(self, i):
        t = self.tok
        word = t[i][0]
        if word in ("error", "enum"):
            j = i
            while t[j][0] not in (";", "}", ""):
                j += 1
            text = " ".join(x[0] for x in t[i:j + 1])
            m = re.fullmatch(r"error ([A-Z]\w*) = ((?:[A-Z]\w* \| )*[A-Z]\w*) ;|enum ([A-Z]\w*) (?:: u8 )?\{ ((?:[a-z]\w* , )*[a-z]\w*) (?:, )?\}", text)
            if not m:
                raise Unread(t[i])
            if m.group(1):
                self.sets[m.group(1)] = [y for x in m.group(2).split(" | ") for y in self.sets.get(x, [x])]
            else:
                self.enums[m.group(3)] = m.group(4).split(" , ")
            return j + 1
        pub = word == "pub"
        i += pub
        f = {"task": t[i][0] == "task", "pub": pub, "name": t[i + 1][0], "params": [], "waits": False, "body": None, "gives": ("void", 0, PLAIN), "auto": None}
        if t[i][0] not in ("fn", "task")[:2 - pub] or not re.fullmatch("[a-z][a-z0-9_]*", f["name"]) or f["name"] in WORDS or t[i + 2][0] != "(":
            raise Unread(t[i])
        i += 3
        while t[i][0] != ")":
            name, at = t[i][0], t[i][1:]
            if not re.fullmatch("[a-z][a-z0-9_]*", name) or name in WORDS or t[i + 1][0] != ":":
                raise Unread(t[i])
            ty, _, i = self.type(i + 2)
            f["params"].append((name, at, ty))
            if t[i][0] not in (",", ")"):
                raise Unread(t[i])
            i += t[i][0] == ","
        i += 1
        if t[i][0] == "->" and not f["task"]:
            f["gives"], f["auto"], i = self.type(i + 1)
        if not f["task"] and [x[0] for x in t[i:i + 5]] == ["waits", "to", "its", "end", ";"]:
            i += 4
        if t[i][0] == "waits" and t[i + 1][0] == ";" and not f["task"]:
            f["waits"], i = True, i + 1
        if t[i][0] != "{" and (t[i][0] != ";" or f["task"]):
            raise Unread(t[i])
        if t[i][0] == "{":
            f["body"], depth = i, 0
            while True:
                depth += {"{": 1, "}": -1}.get(t[i][0], 0)
                if not depth or not t[i][0]:
                    break
                i += 1
        self.fns[f["name"]] = f
        return i + 1

    def type(self, i):
        t, none, errs, auto = self.tok, 0, [], None
        if t[i][0] == "?":
            none, i = 1, i + 1
        ok, i = t[i][0], i + 1
        if ok not in ("u8", "bool", "void") and not re.match("[A-Z]", ok):
            raise Unread(t[i - 1])
        if t[i][0] == "!":
            i += 1
            if t[i][0] == "auto":
                return (ok, none, PLAIN), t[i][1:], i + 1
            many = t[i][0] == "("
            i += many
            while True:
                if not re.match("[A-Z]", t[i][0]):
                    raise Unread(t[i])
                errs += self.sets.get(t[i][0], [t[i][0]])
                i += 1
                if t[i][0] != "|" or not many:
                    break
                many, i = 2, i + 1
            if many == 1 or many and t[i][0] != ")":
                raise Unread(t[i])
            i += many > 0
        return (ok, none, frozenset(errs)), auto, i

    def make(self, name):
        if name not in self.fns:
            raise Unread(name)
        if name not in self.made:
            self.made[name] = 0
            f = self.fns[name]
            self.made[name] = Body(self, f) if f["body"] is not None else None
        if self.made[name] == 0:
            raise Unread("calls itself")
        return self.made[name]

    def gives(self, name):
        b = self.make(name)
        return b.result() if b else self.fns[name]["gives"]

    def waits(self, name):
        b = self.make(name)
        return self.fns[name]["waits"] or bool(b and b.waits)


class Body:
    """The steps of one body. A place on the stack holds (0, value), (1, None) for none or (name of the error, None)."""
    def __init__(self, p, f):
        self.p, self.f, self.name, self.i = p, f, f["name"], f["body"]
        self.code, self.scopes, self.slots, self.depth, self.waits, self.calls = [], [], 0, 0, False, []
        self.notes, self.subjects = [], []                              # for each step: how many values lie on the stack, and which `match` are open
        self.none, self.errs = 0, PLAIN
        self.enter("fn")
        for name, at, ty in f["params"]:
            self.name_it(name, ty, at)
        self.next("{")
        while self.see() != "}":
            self.statement()
        if f["gives"][0] != "void":
            self.put("fell", "Q25833", self.at())
        else:
            self.put("push", (0, None))
        self.leave(1, False)
        self.put("ret")
        if f["pub"] and f["auto"]:
            self.bad("Q25811", f["auto"])

    # ---- small tools
    def see(self, k=0):
        return self.p.tok[min(self.i + k, len(self.p.tok) - 1)][0]

    def at(self):
        return self.p.tok[self.i][1:]

    def next(self, want=None):
        if want is not None and self.see() != want:
            raise Unread(self.p.tok[self.i])
        self.i += 1
        return self.p.tok[self.i - 1][0]

    def number(self, most=10 ** 9):
        if not self.see().isdigit() or int(self.see()) > most:
            raise Unread(self.p.tok[self.i])
        return int(self.next())

    def word(self, error=False):
        if not re.fullmatch("[A-Z][A-Za-z0-9]*" if error else "[a-z][a-z0-9_]*", self.see()) or self.see() in WORDS:
            raise Unread(self.p.tok[self.i])
        return self.next()

    def time(self):
        if not re.fullmatch("[0-9]+(us|ms|s)", self.see()):
            raise Unread(self.p.tok[self.i])
        self.next()

    def bad(self, code, at):
        self.p.found.add((at, code))

    def put(self, *step):
        self.code.append(list(step))
        self.notes.append((self.depth, tuple(self.subjects)))
        self.depth += {"push": 1, "load": 1, "store": -1, "pop": -1, "unless": -1, "same": -1}.get(step[0], 0)
        return len(self.code) - 1

    def here(self, *steps):
        for s in steps:
            self.code[s][-1] = len(self.code)

    def enter(self, kind, **more):
        self.scopes.append(dict(kind=kind, names={}, cleanups=[], mine=[], **more))
        return self.scopes[-1]

    def name_it(self, name, ty, at, kept=True):
        if any(name in s["names"] for s in self.scopes):
            raise Unread(name)
        self.slots += 1
        s = self.scopes[-1]
        s["names"][name] = (self.slots, ty)
        if kept and (ty[1] or ty[2]):
            s["mine"].append((self.slots, at))
            self.put("open", self.slots)
        return self.slots

    def shut(self):
        return any(s["kind"] == "cleanup" for s in self.scopes)

    def leave(self, count, error):
        """The way out of the inner `count` scopes: their cleanups are read again here."""
        scopes, i = self.scopes, self.i
        for k in range(1, count + 1):
            s = scopes[-k]
            self.scopes = scopes[:len(scopes) - k + 1]
            for word, start in reversed(s["cleanups"]):
                if word == "defer" or error:
                    self.cleanup(start)
            for slot, at in s["mine"]:
                self.put("ask", slot, at)
        self.scopes, self.i = scopes, i

    def cleanup(self, start):
        self.i = start
        self.enter("cleanup")
        if self.see() == "{":
            self.braces()
        else:
            if self.see() == "panic":
                self.way(1)
            else:
                self.drop(1)
            self.next(";")
        self.leave(1, False)
        self.scopes.pop()

    def braces(self):
        """The statements between two braces, in the scope that is open. Gives the place of the last brace."""
        self.next("{")
        while self.see() != "}":
            self.statement()
        at = self.at()
        self.next()
        return at

    def block(self, kind="block", **more):
        self.enter(kind, **more)
        at = self.braces()
        self.leave(1, False)
        self.scopes.pop()
        return at

    def result(self):
        g = self.f["gives"]
        return (g[0], g[1], self.errs) if self.f["auto"] else g

    # ---- ways out of the body
    def pass_on(self, ty, at, word):
        """The value on the stack is none or an error of ty: it leaves the body, if the header has it."""
        g, free = self.f["gives"], self.f["task"] or self.f["auto"]
        if free:
            self.errs |= ty[2]
            self.none |= ty[1]
        if word == "try" and not free and not g[1] and not g[2]:
            self.bad("Q25807", at)
        elif not free and ty[2] - g[2]:
            self.bad("Q25805", at)
        elif ty[1] and not g[1] and not self.f["task"]:
            self.bad("Q25806", at)

    def go(self, ty):
        """The outcome on the stack leaves the body, each case with the cleanups that it runs."""
        test = self.put("case", ty[0] is not None, ty[1], bool(ty[2]), None, None)
        self.leave(len(self.scopes), False)
        self.put("ret")
        self.code[test][4] = len(self.code)                             # none
        self.leave(len(self.scopes), False)
        self.put("ret")
        self.code[test][5] = len(self.code)                             # an error
        self.leave(len(self.scopes), True)
        self.put("ret")

    # ---- statements
    def statement(self):
        w, at = self.see(), self.at()
        if w == "let":
            self.next()
            name, ty = self.word(), None
            if self.see() == ":":
                ty, _, self.i = self.p.type(self.i + 1)
            self.next("=")
            at = self.at()
            got, _ = self.expression()
            if got[0] is None and not ty or ty and (got[1] > ty[1] or got[2] - ty[2]) or got == ("void", 0, PLAIN):
                raise Unread(at)
            if ty:
                self.fits(got[0], ty[0])
            self.next(";")
            slot = self.name_it(name, ty or got, at)
            self.put("store", slot)
        elif w == "if":
            self.next()
            self.plain("bool", 3)
            no = self.put("unless", None)
            self.block()
            if self.see() == "else":
                self.next()
                end = self.put("goto", None)
                self.here(no)
                if self.see() == "if":
                    self.statement()
                else:
                    self.block()
                no = end
            self.here(no)
        elif w in ("for", "while", "loop"):
            self.loop(w, at)
        elif w in ("defer", "errdefer"):
            self.next()
            start = self.i
            look = self.put("maybe", None)                              # read once where it stands, on a way that ends behind it
            depth = self.depth
            self.cleanup(start)
            self.put("never")
            self.here(look)
            self.depth = depth
            self.scopes[-1]["cleanups"].append((w, start))
        elif w == "within":
            self.next(), self.time()
            limit = {"lands": []}
            depth = self.depth
            self.block("within", limit=limit)
            end = self.put("goto", None)
            for step, k in limit["lands"]:
                step[k] = len(self.code)
            self.depth = depth
            if self.see() == "catch":
                if self.see(2) == "}":
                    self.bad("Q34123", self.at())
                self.next()
                self.block()
            else:
                self.bad("Q45801", at)
            self.here(end)
        elif w == "match":
            self.match(False)
        else:
            if w in WAYS:
                self.way(0)
            elif w == "_":
                self.next(), self.next("=")
                self.drop(0, True)
            else:
                self.drop(1)
            self.next(";")

    def drop(self, level, said=False):
        """A value that goes nowhere; `said`: `_ =` stands in front of it."""
        _, leaves = self.expression(level)
        for at, ty in leaves:
            if ty[1] or ty[2]:
                self.bad("Q45801", at)
            elif isinstance(ty, Lost):
                self.bad("Q34123", ty.word)
            elif ty[0] not in (None, "void") and not said:
                self.bad("Q20328", at)
        self.put("pop")

    def way(self, level):
        """return, break, continue or panic; no step behind it is reached. `level`: which values may stand behind `return`"""
        at, w = self.at(), self.next()
        depth = self.depth
        if w == "panic":
            self.next("("), self.next(".")
            self.put("die", self.word())
            self.next(")")
        elif w == "return":
            leaves, g = [], self.f["gives"]
            if self.see() in (";", ",", "}", ")"):
                self.put("push", (0, None))
                ty = ("void", 0, PLAIN)
            else:
                ty, leaves = self.expression(level)
            if self.shut():
                self.bad("R25816", at)
                self.put("never")
            else:
                for a, t in leaves:
                    self.fits(t[0], g[0])
                    if t[0] is not None and not g[1] and not g[2] and not self.f["auto"] and (t[1] or t[2]) and not self.f["task"]:
                        self.bad("Q25802", a)
                    elif t[1] or t[2]:
                        self.pass_on(t, a, "return")
                self.go(ty)
        else:
            k = next((k for k, s in enumerate(reversed(self.scopes)) if s["kind"] in ("loop", "cleanup")), None)
            if k is None or self.scopes[-k - 1]["kind"] == "cleanup":
                self.bad("Q34242" if k is None else "R25816", at)
                self.put("never")
            else:
                self.leave(k + 1, False)
                self.scopes[-k - 1][w].append(self.put("goto", None))
        self.depth = depth

    def loop(self, w, at):
        self.next()
        name = lo = hi = bound = test = None
        self.slots += 1
        count = self.slots
        if w == "for":
            name = self.next() if self.see() == "_" else self.word()
            self.next("in")
            lo, _, hi = self.number(), self.next(".."), self.number()
        self.put("push", (0, lo or 0))
        self.put("store", count)
        head = len(self.code)
        if w == "while":
            self.plain("bool", 3)
            test = self.put("unless", None)
        if self.see() == "bound" and w != "for":
            self.next()
            bound = self.number()
        full = self.put("round", count, hi if w == "for" else bound, None)      # to the end when the count is reached, else one more
        s = self.enter("loop", **{"break": [], "continue": []})
        if w == "for" and name != "_":
            slot = self.name_it(name, ("u8", 0, PLAIN), at)
            self.put("load", count), self.put("less"), self.put("store", slot)
        self.braces()
        self.leave(1, False)
        self.scopes.pop()
        self.here(*s["continue"])
        self.put("goto", head)
        self.here(full)
        rest = self.see() == "orelse" and bound is not None
        if w != "for":
            if bound is None:
                if self.f["task"] and len(self.scopes) == 1:
                    raise Unread("a loop without a bound directly in a task")
                self.bad("Q34203", at)
            elif not rest:
                self.bad("Q34245", at)
            if rest:
                self.next()
                self.block()
        self.here(*([test] if test is not None else []) + s["break"])

    # ---- expressions: each leaves one outcome on the stack and gives its type and the places that give it
    def fits(self, got, want):
        if got not in (None, want) and (got != "member" or want not in self.p.enums):
            raise Unread((got, want))

    def plain(self, want, level=0):
        ty, leaves = self.expression(level)
        self.fits(ty[0], want)
        for at, t in leaves:
            if t[1] or t[2]:
                self.bad("Q25802", at)
        return ty

    def expression(self, level=0):
        """0: any value; 1: no `if` and no `match`; 2: no `orelse` and no `catch` either; 3: what may stand as a condition"""
        if level == 0 and self.see() == "if":
            return self.either()
        if level == 0 and self.see() == "match":
            return self.match(True)
        if level == 3:
            return self.logic()
        at = self.at()
        tried = self.see() == "try"
        if tried:
            self.next()
        ty, leaves = self.limited()
        if self.see() in ("orelse", "catch") and level < 2:
            ty = self.handler(ty, at if tried else None)
            return ty, [(at, ty)]
        if tried:
            if self.shut():
                self.bad("R25816", at)
                self.put("good")
            elif not ty[1] and not ty[2]:
                self.bad("Q25815", at)
            else:
                self.pass_on(ty, at, "try")
                good = self.put("case", True, ty[1], bool(ty[2]), None, None)
                over = self.put("goto", None)
                self.code[good][4] = self.code[good][5] = len(self.code)
                self.go((None,) + ty[1:])
                self.here(over)
            return (ty[0], 0, PLAIN), [(at, (ty[0], 0, PLAIN))]
        return ty, leaves

    def handler(self, ty, tried):
        at, w = self.at(), self.next()
        void = ty[0] == "void"
        nones = self.see() == "return" and self.see(1) == "none" or self.see() == "{" and [self.see(k) for k in range(1, 5)] == ["return", "none", ";", "}"]
        if tried:
            self.bad("Q15801", tried)
        elif not ty[1] and not ty[2]:
            self.bad("Q25815", at)
        elif ty[1] and ty[2]:
            self.bad("Q25818", at)
        elif (w == "catch") == bool(ty[1]):
            self.bad("Q20324", at)
        elif w == "orelse" and nones and not self.shut() and (self.f["task"] or self.f["gives"][1]):
            self.bad("Q25829", at)
        elif w == "catch" and void and self.see() == "{" and self.see(1) == "}":
            self.bad("Q34123", at)
        test = self.put("case", True, True, True, None, None)
        over = self.put("goto", None)
        self.code[test][4] = self.code[test][5] = len(self.code)
        self.put("pop")
        gives = (ty[0], 0, PLAIN)
        if self.see() in WAYS:
            self.way(2)
            self.depth += 1
        elif self.see() == "{":
            end = self.block()
            if not void:
                self.put("fell", "Q25833", end)
            self.put("push", (0, None))
        else:
            n = len(self.calls)
            self.plain(ty[0], 2)
            if w == "catch" and not void and len(self.calls) == n:
                gives = Lost(gives)
                gives.word = at
        self.here(over)
        return gives

    def limited(self):
        """A chain. When a limit stands behind it, it is read a second time, because the calls inside have to know it."""
        lists = [self.code, self.notes, self.calls] + [x for s in self.scopes for x in (s.get("break"), s.get("continue"), s.get("limit", {}).get("lands")) if x is not None]
        was, i, base = [len(x) for x in lists], self.i, self.depth
        at = self.at()
        got = self.chain()
        if self.see() != "within":
            return got
        for x, n in zip(lists, was):
            del x[n:]
        self.i, self.depth, limit = i, base, {"lands": []}
        self.scopes.append(dict(kind="expr", names={}, cleanups=[], mine=[], limit=limit))
        ty, _ = self.chain()
        self.scopes.pop()
        self.next("within"), self.time()
        over = self.put("goto", None)
        for step, k in limit["lands"]:
            step[k] = len(self.code)
        self.put("cut", base)
        self.depth = base
        self.put("push", ("Timeout", None))
        self.here(over)
        ty = (ty[0], ty[1], ty[2] | {"Timeout"})
        return ty, [(at, ty)]

    def either(self):
        """if c { a } else { b }"""
        self.next("if")
        self.plain("bool", 3)
        no, tys, leaves = self.put("unless", None), [], []
        for last in (False, True):
            if last and self.see() == "if":
                ty, more = self.either()
                leaves += more
            else:
                self.next("{")
                if self.see() in WAYS:
                    panic = self.see() == "panic"
                    self.way(0)
                    self.depth += 1
                    if not panic:
                        self.next(";")
                    ty = (None, 0, PLAIN)
                else:
                    ty, more = self.expression()
                    leaves += more
                self.next("}")
            tys.append(ty)
            if not last:
                self.next("else")
                end = self.put("goto", None)
                self.here(no)
                self.depth -= 1
        self.here(end)
        return self.meet(tys), leaves

    def chain(self):
        at = self.at()
        ty, leaves = self.logic()
        by, first = [], True
        while self.see() in ("|>", "!>"):
            mark, m = self.at(), self.next()
            name = self.word()
            g = self.p.gives(name)
            fails = bool(g[1] or g[2])
            if first and (ty[1] or ty[2]):
                if m == "|>":
                    self.bad("Q25801", mark)
            elif fails and m == "|>":
                self.bad("Q25803", mark)
            elif not fails and m == "!>":
                self.bad("Q25804", mark)
            first = False
            self.slots += 1
            slot = self.slots
            if ty[1] or ty[2]:
                test = self.put("case", True, ty[1], bool(ty[2]), None, None)
                over = self.put("goto", None)
                self.code[test][4] = self.code[test][5] = len(self.code)
                by.append(self.put("goto", None))
                self.here(over)
            self.put("store", slot)
            self.call(name, slot, ty[0])
            ty = (g[0], ty[1] | g[1], ty[2] | g[2])
            leaves = [(at, ty)]
        self.here(*by)
        return ty, leaves

    def call(self, name, hole=None, kind=None):
        params, n = self.p.fns[name]["params"], 0
        if hole is not None and self.see() != "(":
            self.fits(kind, params[0][2][0] if params else "nothing")
            self.put("load", hole)
            n = 1
        else:
            self.next("(")
            seen = hole is None
            while self.see() != ")":
                if n >= len(params):
                    raise Unread(name)
                want = params[n][2]
                if self.see() == "$" and not seen:
                    self.next()
                    self.fits(kind, want[0])
                    self.put("load", hole)
                    seen = True
                elif want[1] or want[2]:
                    ty, _ = self.expression()
                    self.fits(ty[0], want[0])
                    if ty[1] > want[1] or ty[2] - want[2]:
                        raise Unread(name)
                else:
                    self.plain(want[0])
                n += 1
                if self.see() != ")":
                    self.next(",")
            self.next()
            if not seen:
                raise Unread(name)
        if n != len(params):
            raise Unread(name)
        self.p.make(name)
        waits = self.p.waits(name)
        self.waits |= waits
        # a call that waits can be stopped by each limit around it: it has one landing for each, from the inside, and one for a limit of the caller
        lands, how, left = [], 1, 0
        step = ["call", name, n, lands, None, None]
        self.code.append(step)
        self.notes.append((self.depth, tuple(self.subjects)))
        self.depth += 1 - n
        todo = []
        for s in reversed(self.scopes):
            left += 1
            if s["kind"] == "cleanup":
                how = how if how == 2 else 0
                break
            if "limit" in s:
                how = 2
                lands.append(None)
                todo.append((len(lands) - 1, left, s))
        self.calls.append((name, how))
        if not waits:
            del lands[:]
            return
        over = self.put("goto", None)
        depth = self.depth
        for k, count, s in todo:
            lands[k] = len(self.code)
            self.leave(count, True)
            self.put("goto", None)
            s["limit"]["lands"].append((self.code[-1], 1))
            self.depth = depth
        if not self.shut():
            step[4] = len(self.code)
            self.leave(len(self.scopes), True)
            self.put("stopped")
            self.depth = depth
        self.here(over)

    def logic(self):
        at, first = self.at(), self.condition()
        w, ends = self.see(), []
        leaves = first[1]
        kind = first[0][0]
        while w in ("and", "or") and self.see() == w:
            self.fits(kind, "bool")
            for a, t in leaves:
                if t[1] or t[2]:
                    self.bad("Q25802", a)
            self.next()
            ends.append(self.put("short", w == "or", None))
            self.depth -= 1
            (kind, _, _), leaves = self.condition()
            self.fits(kind, "bool")
        for a, t in leaves if ends else ():
            if t[1] or t[2]:
                self.bad("Q25802", a)
        self.here(*ends)
        return first if not ends else (("bool", 0, PLAIN), [(at, ("bool", 0, PLAIN))])

    def condition(self):
        at, yes = self.at(), ("bool", 0, PLAIN)
        if self.see() != "not":
            return self.compare()
        self.next()
        (kind, _, _), leaves = self.compare()
        self.fits(kind, "bool")
        for a, t in leaves:
            if t[1] or t[2]:
                self.bad("Q25802", a)
        self.put("not")
        return yes, [(at, yes)]

    def compare(self):
        at, yes = self.at(), ("bool", 0, PLAIN)
        n = self.see()
        ty, leaves = self.primary()
        op = self.see()
        if op not in ("==", "!=", "<", ">", "<=", ">="):
            return ty, leaves
        self.next()
        m = self.see()
        (kind, _, _), more = self.primary()
        self.fits(ty[0], "u8"), self.fits(kind, "u8")
        for a, t in leaves + more:
            if t[1] or t[2]:
                self.bad("Q25802", a)
        self.p.nums |= {int(x) for x in (n, m) if x.isdigit()}
        self.put("same", op)
        return yes, [(at, yes)]

    def primary(self):
        at, w = self.at(), self.see()
        one = lambda *ty: (ty, [(at, ty)])
        if w.isdigit():
            self.put("push", (0, self.number(255)))
            return one("u8", 0, PLAIN)
        if w in ("true", "false"):
            self.put("push", (0, self.next() == "true"))
            return one("bool", 0, PLAIN)
        if w == "none":
            self.next()
            self.put("push", (1, None))
            return one(None, 1, PLAIN)
        if w == ".":
            self.next()
            self.put("push", (0, "." + self.word()))
            return one("member", 0, PLAIN)
        if w == "(":
            self.next()
            ty, leaves = self.expression()
            self.next(")")
            return ty, leaves
        if w == "error" and self.see(1) == ".":
            self.next(), self.next()
            name = self.word(True)
            self.put("push", (name, None))
            return one(None, 0, frozenset({name}))
        name = self.word()
        if self.see() == "(":
            self.call(name)
            return one(*self.p.gives(name))
        for s in reversed(self.scopes):
            if name in s["names"]:
                slot, ty = s["names"][name]
                self.put("load", slot), self.put("took", slot), self.put("any", ty)
                return one(*ty)
        raise Unread(name)

    def meet(self, tys):
        oks = {t[0] for t in tys} - {None}
        if len(oks) > 1:
            raise Unread(oks)
        return (oks.pop() if oks else None, max(t[1] for t in tys), PLAIN.union(*(t[2] for t in tys)))

    def match(self, value):
        at = self.at()
        self.next("match")
        ty, given = self.logic()
        self.next("{")
        plain = not ty[1] and not ty[2]
        # every case is tried against every arm in front of it: this list loses what an arm takes
        j, seen = self.i, set()
        while True:                                                     # what kind of patterns are these?
            a = self.p.tok[j][0]
            seen.add(a if a in ("ok", "none", "error", "_") else "value")
            depth = 0
            while self.p.tok[j][0] and (depth or self.p.tok[j][0] not in (",", "}")):
                depth += {"(": 1, "{": 1, ")": -1, "}": -1}.get(self.p.tok[j][0], 0)
                j += 1
            j += self.p.tok[j][0] == ","
            if self.p.tok[j][0] in ("}", ""):
                break
        outcome = bool(seen & {"ok", "none", "error"}) or not plain and seen == {"_"}
        if outcome and plain:
            self.bad("Q25815", at)
        if not outcome and not plain:
            for a, _ in given:
                self.bad("Q25802", a)
        ask = outcome != plain
        if outcome:
            cases = [(0, None)] + [(1, None)] * ty[1] + [(x, None) for x in sorted(ty[2])]
        else:
            cases = [(0, v) for v in (range(256) if ty[0] == "u8" else (False, True) if ty[0] == "bool" else ["." + m for m in self.p.enums.get(ty[0], ())])]
        cases = {c: None for c in cases}
        self.slots += 1
        subject = self.slots
        self.put("store", subject)
        self.subjects.append(subject)
        ends, tys, leaves, back, arms = [], [], [], [], 0
        while self.see() != "}" or not arms:
            a, tests, names = self.at(), [], None
            while True:
                t = self.see()
                if t == "_":
                    self.next()
                    tests.append(("all",))
                elif t in ("ok", "none"):
                    self.next()
                    tests.append(("tag", int(t == "none")))
                    if t == "ok" and self.see() == "(":
                        self.next()
                        names = ("ok", self.word())
                        self.next(")")
                        if ty[0] == "void":
                            raise Unread(a)
                elif t == "error" and self.see(1) == ".":
                    self.next(), self.next()
                    tests.append(("tag", self.word(True)))
                elif t == "error":
                    self.next(), self.next("(")
                    names = ("error", self.word())
                    self.next(")")
                    tests.append(("errors",))
                elif t == ".":
                    self.next()
                    tests.append(("from", "." + self.word(), None))
                else:
                    lo = hi = self.number(255)
                    if self.see() == "..=":
                        self.next()
                        hi = self.number(255)
                    self.p.nums |= {lo, hi}
                    tests.append(("from", lo, hi))
                if self.see() != "|":
                    break
                self.next()
            self.next("=>")
            if any((t[0] == "from") == outcome and t[0] != "all" for t in tests):
                raise Unread(a)
            for t in tests:
                if t[0] == "from":
                    self.fits("member" if isinstance(t[1], str) else "u8", ty[0])
            takes = [c for c in cases if cases[c] is None and any(accepts(t, c) for t in tests)]
            for c in takes:
                cases[c] = arms
            arms += 1
            if not takes and ask:
                self.bad("Q25832", a)
            errors = frozenset(c[0] for c in takes if outcome and isinstance(c[0], str))
            miss = self.put("fits", subject, tests, outcome, None)
            self.enter("arm")
            if names:
                slot = self.name_it(names[1], (ty[0], 0, PLAIN) if names[0] == "ok" else (None, 0, errors or frozenset("?")), a, False)
                self.put("load", subject)
                self.put("store", slot)
            text = [self.see(k) for k in range(9)]
            back.append(self.same_back(tests, names, text))
            if not value and errors and text[:2] == ["{", "}"]:
                self.bad("Q34123", a)
            if self.see() in WAYS:
                self.way(2)
                self.depth += 1
                tys.append((None, 0, PLAIN))
            elif value:
                got, more = self.expression()
                tys.append(got)
                leaves += more
            else:
                if self.see() == "{":
                    self.block()
                else:
                    self.drop(0)
                self.put("push", (0, None))
            self.leave(1, False)
            self.scopes.pop()
            ends.append(self.put("goto", None))
            self.depth -= 1
            self.here(miss)
            if self.see() != "}":
                self.next(",")
        self.next("}")
        self.put("never")
        self.depth += 1
        self.subjects.pop()
        self.here(*ends)
        lost = [c for c in cases if cases[c] is None]
        if lost and ask:
            self.bad("Q25831", at)
        g, free = self.f["gives"], self.f["task"]
        if back.count("good") == 1 and back.count("back") == len(back) - 1 and len(back) > 1 and not lost and not self.shut() \
                and (free or (g[1] >= ty[1] and (self.f["auto"] or not ty[2] - g[2]))):
            self.bad("Q25829", at)
        if not value:
            self.put("pop")
            return None
        return self.meet(tys), leaves

    def same_back(self, tests, names, text):
        """good: the value as it is; back: the case as it came"""
        if len(tests) > 1:
            return "other"
        t = tests[0]
        if t == ("tag", 0):
            whole = text[0] == (names or (0, 0))[1] and text[1] in (",", "}") or text[:2] == ["{", "}"]
            return "good" if whole else "other"
        want = ["none"] if t == ("tag", 1) else ["error", ".", t[1]] if t[0] == "tag" else [names[1]] if names else ["?"]
        n, block = len(want), text[0] == "{"
        text = text[1:] if block else text
        return "back" if text[0] == "return" and text[1:n + 1] == want and (text[n + 1:n + 3] == [";", "}"] if block else text[n + 1] in (",", "}")) else "other"

    # ---- every way through the steps
    def walk(self, stopped):
        """A place on the stack of a way holds the case of its value: 0 it is there, 1 none, or the name of an error."""
        todo, seen = [(0, PLAIN, (), ())], set()
        while todo:
            pc, live, on, asked = todo.pop()
            if pc >= len(self.code):
                continue
            depth, subjects = self.notes[pc]                            # what a way out has left on the stack is of no use any more
            assert len(on) >= depth, (self.name, pc)
            on, asked = on[:depth], tuple(x for x in asked if x[0] in subjects)
            if (pc, live, on, asked) in seen:
                continue
            seen.add((pc, live, on, asked))
            s = self.code[pc]
            k, to = s[0], [(pc + 1, on)]
            if k == "open":
                live |= {s[1]}
            elif k == "took":
                live -= {s[1]}
            elif k == "ask" and s[1] in live:
                self.bad("Q45801", s[2])
                live -= {s[1]}
            elif k == "fell":
                self.bad(s[1], s[2])
            elif k in ("ret", "die", "never", "stopped"):
                to = []
            elif k == "goto":
                to = [(s[1], on)]
            elif k in ("maybe", "round"):
                to += [(s[-1], on)]
            elif k == "push":
                to = [(pc + 1, on + (s[1][0],))]
            elif k == "load":
                to = [(pc + 1, on + (dict(asked).get(s[1], 0),))]
            elif k == "any":
                to = [(pc + 1, on[:-1] + (c,)) for c in cases_of(s[1])]
            elif k == "good":
                to = [(pc + 1, on[:-1] + (0,))]
            elif k == "store":
                asked += ((s[1], on[-1]),)
                to = [(pc + 1, on[:-1])]
            elif k == "pop":
                to = [(pc + 1, on[:-1])]
            elif k == "cut":
                to = [(pc + 1, on[:s[1]])]
            elif k == "same":
                to = [(pc + 1, on[:-2] + (0,))]
            elif k == "unless":
                to = [(pc + 1, on[:-1]), (s[1], on[:-1])]
            elif k == "short":
                to = [(pc + 1, on[:-1]), (s[2], on)]
            elif k == "case":
                to = [(pc + 1 if on[-1] == 0 else s[4] if on[-1] == 1 else s[5], on)]
            elif k == "fits":
                hit = any(accepts(t, (dict(asked)[s[1]], None)) for t in s[2])
                to = [(pc + 1, on)] * (hit or not s[3]) + [(s[4], on)] * (not hit or not s[3])
            elif k == "call":
                rest = on[:len(on) - s[2]]
                to = [(pc + 1, rest + (c,)) for c in cases_of(self.p.gives(s[1]))]
                to += [(x, rest + (0,)) for x in s[3] + ([s[4]] if stopped and s[4] is not None else [])]
            todo += [(x, live, y, asked) for x, y in to]


def cases_of(ty):
    return [0] * (ty[0] is not None) + [1] * bool(ty[1]) + sorted(ty[2])


def accepts(t, c):
    """Whether one alternative of an arm takes the case c = (tag, value)."""
    if t[0] == "tag":
        return c[0] == t[1]
    if t[0] == "errors":
        return isinstance(c[0], str)
    if t[0] == "from":
        return c[1] is not None and (c[1] == t[1] if t[2] is None else not isinstance(c[1], str) and t[1] <= c[1] <= t[2])
    return True


def text_of(v):
    if isinstance(v[0], str):
        return "error." + v[0]
    return "none" if v[0] else "ok" if v[1] is None else {True: "true", False: "false"}[v[1]] if isinstance(v[1], bool) else str(v[1])


def machine(p, name, args, script, log, sizes):
    """Carries out the steps for one list of answers. Gives what comes out."""
    frames = [[p.made[name], 0, {k + 1: a for k, a in enumerate(args)}, [], 0]]
    while True:
        f = frames[-1]
        body, pc, slot, stack, _ = f
        s = body.code[pc]
        f[1] = pc + 1
        k = s[0]
        if k == "push":
            stack.append(s[1])
        elif k == "load":
            stack.append(slot[s[1]])
        elif k == "store":
            slot[s[1]] = stack.pop()
        elif k == "pop":
            stack.pop()
        elif k == "cut":
            del stack[s[1]:]
        elif k == "goto":
            f[1] = s[1]
        elif k == "maybe":
            f[1] = s[1]
        elif k == "unless":
            if not stack.pop()[1]:
                f[1] = s[1]
        elif k == "short":
            if stack[-1][1] == s[1]:
                f[1] = s[2]
            else:
                stack.pop()
        elif k == "not":
            stack.append((0, not stack.pop()[1]))
        elif k == "same":
            b, a = stack.pop()[1], stack.pop()[1]
            stack.append((0, {"==": lambda: a == b, "!=": lambda: a != b, "<": lambda: a < b, ">": lambda: a > b, "<=": lambda: a <= b, ">=": lambda: a >= b}[s[1]]()))
        elif k == "round":
            n = slot[s[1]][1]
            if n == s[2]:
                f[1] = s[3]
            else:
                slot[s[1]] = (0, n + 1)
        elif k == "less":
            stack.append((0, stack.pop()[1] - 1))
        elif k == "case":
            tag = stack[-1][0]
            if tag:
                f[1] = s[5] if isinstance(tag, str) else s[4]
        elif k == "fits":
            if not any(accepts(t, slot[s[1]]) for t in s[2]):
                f[1] = s[4]
        elif k == "die":
            return "panic." + s[1]
        elif k in ("ret", "stopped"):
            v = stack.pop() if k == "ret" else None
            frames.pop()
            if not frames:
                return text_of(v)
            if k == "ret":
                frames[-1][3].append(v)
            else:
                stop(frames, f[4])
        elif k == "call":
            n = s[2]
            given = [stack.pop() for _ in range(n)][::-1]
            s_ = p.fns[s[1]]
            if s_["body"] is not None:
                frames.append([p.made[s[1]], 0, {q + 1: a for q, a in enumerate(given)}, [], 0])
                continue
            ok, none, errs = s_["gives"]
            can = [(0, v) for v in ([None] if ok == "void" else sorted(p.nums) if ok == "u8" else [False, True] if ok == "bool" else ["." + m for m in p.enums[ok]])]
            can += [(1, None)] * none + [(x, None) for x in sorted(errs)]
            if s_["waits"]:
                live = 0
                for g in reversed(frames):                              # the limits that stand around this call, from the inside
                    c = g[0].code[g[1] - 1]
                    live += len(c[3])
                    if c[4] is None:
                        break
                can += [k + 1 for k in range(live)]
            line = "%s(%s)" % (s[1], ", ".join(map(text_of, given)))
            v = can[0]
            if len(can) > 1:
                v = can[script[len(sizes)] if len(sizes) < len(script) else 0]
                sizes.append(len(can))
                line += "=" + (text_of(v) if isinstance(v, tuple) else "stopped" + (".%d" % v if v > 1 else ""))
            log.append(line)
            if isinstance(v, tuple):
                stack.append(v)
            else:
                stop(frames, v)


def stop(frames, k):
    """The k-th limit from the inside ends the wait at which the last frame stands."""
    f = frames[-1]
    c = f[0].code[f[1] - 1]
    if k <= len(c[3]):
        f[1] = c[3][k - 1]
    else:
        f[1], f[4] = c[4], k - len(c[3])


def results(text):
    p = Program(text)
    if p.found:
        return ["%s %d:%d" % (code, at[0], at[1]) for at, code in sorted(p.found)]
    out = []
    for name, f in p.fns.items():
        if f["auto"]:
            ok, none, errs = p.gives(name)
            out.append("auto %s %s%s%s" % (name, "?" * none, ok, ("!" + " | ".join(sorted(errs)) if len(errs) == 1 else "!(" + " | ".join(sorted(errs)) + ")") if errs else ""))
    for name, f in p.fns.items():
        if f["task"]:
            out.append("leaves %s %s" % (name, " | ".join(["none"] * bool(p.made[name].none) + sorted(p.made[name].errs)) or "nothing"))
    name = [n for n, f in p.fns.items() if f["body"] is not None][-1]
    ways = [[]]
    for _, _, (ok, none, errs) in p.fns[name]["params"]:
        vals = [(0, v) for v in (sorted(p.nums) if ok == "u8" else [False, True] if ok == "bool" else ["." + m for m in p.enums[ok]])]
        ways = [w + [v] for w in ways for v in vals + [(1, None)] * none + [(x, None) for x in sorted(errs)]]
    n = 0
    for args in ways:
        script = [0] * 0
        while True:
            log, sizes = [], []
            end = machine(p, name, args, script, log, sizes)
            out.append("%s(%s): %s-> %s" % (name, ", ".join(map(text_of, args)), "".join(x + " " for x in log), end))
            n += 1
            if n > 400:
                raise Unread("runs")
            script = script + [0] * (len(sizes) - len(script))
            while script and script[-1] + 1 == sizes[len(script) - 1]:
                script.pop()
            if not script:
                break
            script[-1] += 1
    return out
