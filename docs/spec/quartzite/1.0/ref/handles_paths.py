#!/usr/bin/env python3
"""The second opinion on handles.py: every way through every body by itself. Python 3, standard library only.

usage: python3 -I handles_paths.py <file.qz>                    one line `<line>:<column> <code>` for each finding
       python3 -I handles_paths.py --check <vectors>            the comparison that handles.py makes; an edit is carried out, and the
                                                                program with it has to be accepted
       python3 -I handles_paths.py --random <first> <last> [<feature>=0 ..]
                                                                compares both on the random programs of handles_programs.py with these
                                                                seeds: the same are accepted, and each place that is named here is named
                                                                there. Behind a refused use handles.py can name more places, for it does
                                                                not know which states of two handles belong together; these are counted.
                                                                A program that handles.py does not read is left out: here a form is
                                                                looked at only where a way comes to it. It stops after 100 seconds and
                                                                says at which seed

It shares nothing with handles.py, not the reader either. A body starts once for each state in which its handles can come, with a flash,
a channel or a piece of memory of its own in each name. All choices are followed: which arm, which way a call ends, where a limit
strikes, how often a loop runs. A name holds one thing in one state or nothing; no sets, nothing is joined. A way on which something is
refused ends there. What a function does to its callers (can it be stopped, does it lock, does it wait, does it lend memory to the
hardware) is looked up from the caller's side, down through the calls.
"""
import itertools
import os
import re
import sys
import time

WORD = re.compile(r'\s+|//[^\n]*|("(?:\\.|[^"\\])*"|[A-Za-z_]\w*|\d(?:\.\d|\w)*%?|->|=>|\.\.=|\.\.|\+\|=|\+\||==|!=|<=|>=|<<|>>|[-+*/]=|\S)')
KINDS = {"Flash": ("Locked", "Unlocked"), "Transfer": ("Running", "Done"), "Pin": ("Input", "Output"), "DmaChannel": ("",), "Usart": ("",),
         "Store": ("",)}
SETS = {"FlashError": ["Protected", "Failed"], "DmaError": ["Bus"]}
SIGNS = ("+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "==", "!=", "<", "<=", ">", ">=", "+|")
RESERVED = set("""and as auto await break catch continue defer else errdefer false for if implies in let lock loop match mut none not or orelse
retained return shared static true try var while within""".split())
# operation: (the handle is taken or changed, the states it wants, {way: the state behind it}, how it waits)
OPS = {("Flash", "unlock"): ("&mut", ("Locked",), {"ok": "Unlocked"}, None), ("Flash", "lock"): ("&mut", ("Locked", "Unlocked"), {"ok": "Locked"}, None),
       ("Flash", "erase"): ("&mut", ("Unlocked",), {"ok": "Unlocked", "Protected": "Unlocked", "Failed": "Unlocked"}, "end"),
       ("Flash", "write"): ("&mut", ("Unlocked",), {"ok": "Unlocked", "Protected": "Unlocked", "Failed": "Unlocked"}, "end"),
       ("DmaChannel", "start"): ("own", ("",), {"ok": 0}, None), ("Transfer", "finish"): ("own", ("Done",), {"ok": 0}, None),
       ("Transfer", "cancel"): ("own", ("Running", "Done"), {"ok": 0}, "end"), ("Usart", "split"): ("own", ("",), {"ok": 0}, None),
       ("Transfer", "wait"): ("&mut", ("Running",), {"ok": "Done", "Bus": "Running", "cancelled": "Running"}, "stop"),
       ("Usart", "print"): ("&mut", ("",), {"ok": "", "cancelled": ""}, "stop"), ("Pin", "set"): ("&mut", ("Output",), {"ok": "Output"}, None),
       ("Store", "load"): ("&", ("",), {"ok": 0, "none": 0}, None), ("Store", "save"): ("&mut", ("",), {"ok": "", "Failed": ""}, "end"),
       ("Pin", "pressed"): ("&", ("Input",), {"ok": 0}, None), ("Pin", "asserted"): ("&", ("Input",), {"ok": 0}, None)}
SHARED = {"get": 0, "set": 1, "push": 1, "push_overwrite": 1, "pop": 0, "len": 0, "is_empty": 0, "is_full": 0}      # how much each takes


class Unread(Exception):
    pass


class Typed(Exception):
    """a mistake in a type: (code, place)"""


# ---- the text as nested tuples: (what, place, ..)
class Text:
    def __init__(self, text):
        self.w, self.at, self.i = [], [], 0
        for m in WORD.finditer(text):
            if m.group(1):
                self.w.append(m.group(1))
                self.at.append((text.count("\n", 0, m.start(1)) + 1, m.start(1) - text.rfind("\n", 0, m.start(1))))
        self.w += [""] * 3
        self.at += [(0, 0)] * 3
        self.sets = dict(SETS)

    def here(self):
        return self.at[self.i]

    def now(self, *xs):
        return self.w[self.i] in xs

    def take(self, x=None):
        w = self.w[self.i]
        if not w or x is not None and w != x:
            raise Unread("%s: %r, not %r" % (self.here(), w, x))
        self.i += 1
        return w

    def opt(self, *xs):
        return bool(self.w[self.i]) and self.now(*xs) and bool(self.take())

    def name(self):
        w = self.take()
        if not re.match(r"[A-Za-z]", w) or w in RESERVED:
            raise Unread("%s: %r is no name" % (self.at[self.i - 1], w))
        return w

    def many(self, close, one, open_=None):
        if open_:
            self.take(open_)
        out = []
        while not self.opt(close):
            out.append(one())
            if not self.now(close):
                self.take(",")
        return out

    # ---- expressions
    def expr(self):
        at = self.here()
        if self.opt("match"):
            return ("match", at, self.logic(), self.many("}", self.arm, "{"))
        if self.opt("if"):
            return self.pick(at)
        tries, waits = self.opt("try"), self.opt("await")
        e = self.logic()
        if waits:
            e = ("wait", at, [e], True)
        if self.opt("within"):
            e = ("within", at, e, self.logic())
        if tries:
            e = ("try", at, e)
        if self.opt("catch", "orelse"):
            e = ("else", at, e, self.behind())
        return e

    def pick(self, at):
        """`if c { a } else { b }` as a value"""
        def branch():
            self.take("{")
            e = self.jump() if self.now("return", "break", "continue") else self.expr()
            if e[0] == "jump":
                self.take(";")
            self.take("}")
            return e
        c, a, _ = self.logic(), branch(), self.take("else")
        here = self.here()
        return ("pick", at, c, a, self.pick(here) if self.opt("if") else branch())

    def behind(self):
        return self.block() if self.now("{") else self.jump() if self.now("return", "break", "continue") else self.logic()

    def logic(self):
        at, a, word = self.here(), self.sum(), self.w[self.i]
        while word in ("and", "or") and self.opt(word):
            a = ("and", at, a, self.sum())
        return a

    def sum(self):
        at, a = self.here(), self.term()
        while self.now(*SIGNS):
            self.take()
            a = ("data", at, [a, self.term()])
        return a

    def term(self):
        at, w = self.here(), self.w[self.i]
        if self.opt("-", "not"):
            return ("data", at, [self.term()])
        if self.opt("("):
            e = self.expr()
            self.take(")")
            return e
        if self.opt("["):
            return ("data", at, self.many("]", self.expr), "list")
        if w[:1] == '"':                                              # what `{x}` in a text names is a value
            holes = [("name", (at[0], at[1] + m.start(1)), m.group(1)) for m in re.finditer(r"(?<!\\)\{([a-z]\w*)", self.take())]
            return ("data", at, holes)
        if self.opt(".") or w[:1].isdigit() or w in ("true", "false", "none"):
            self.take()
            return ("data", at, [])
        x = self.name()
        if self.now("(") and x == "panic":
            return ("panic", at, [e for _, _, e, _ in self.args()])
        if self.now("("):
            return ("wait", at, [e for _, _, e, _ in self.args()], False) if x == "sleep" else ("call", at, x, self.args())
        if self.opt("["):
            low, parts = ("0", []) if self.now("..", "..=") else (self.w[self.i] * (self.w[self.i + 1] in ("..", "..=")), [self.logic()])
            dots, high = self.w[self.i], "end"
            if self.opt("..", "..=") and not self.now("]"):
                high = self.w[self.i] * (self.w[self.i + 1] == "]")
                parts.append(self.logic())
            self.take("]")
            return ("part", at, x, parts, (low, dots, high)) if dots != "]" else ("item", at, x, parts)
        path = []
        while self.opt("."):
            path.append(self.take())
            if self.now("("):
                args = self.args()
                if x == "board" and path[-1] == "claim":
                    split = self.opt(".") and bool(self.take("split")) and not self.args()
                    return ("claim", at, ".".join(path[:-1]), split, [e for _, _, e, _ in args])
                if len(path) == 1:
                    return ("op", at, x, path[0], args)
                raise Unread("%s: %s" % (at, path))
        return ("dot", at, x, path) if path else ("name", at, x)

    def args(self):
        """[(label, `&`, the argument, its place)]"""
        def one():
            label = self.take() if self.w[self.i + 1] == ":" else None
            if label:
                self.take(":")
            at = self.here()
            lent = ("&mut" if self.opt("mut") else "&") if self.opt("&") else ""
            return label, lent, self.logic() if lent else self.expr(), at
        return self.many(")", one, "(")

    def arm(self):
        who = [self.pattern()]
        while self.opt("|"):
            who.append(self.pattern())
        self.take("=>")
        at = self.here()
        return who, self.behind() if self.now("{", "return", "break", "continue") else self.expr(), at

    def pattern(self):
        if self.now("_", "none", "ok", "error"):
            w = self.take()
            if w == "error" and self.opt("."):
                return self.take()
            if self.opt("("):
                self.take()
                self.take(")")
            return w
        self.logic()
        if self.opt("..="):
            self.logic()
        return "value"

    # ---- statements
    def block(self):
        at, out = self.here(), []
        self.take("{")
        while not self.now("}"):
            out.append(self.statement())
        self.take()
        return ("block", at, out, self.at[self.i - 1])

    def one(self):
        """a statement as a block"""
        at, s = self.here(), self.statement()
        return ("block", at, [s], self.at[self.i - 1])

    def jump(self):
        at, w = self.here(), self.take()
        if w != "return" or self.now(";", ",", "}"):
            return ("jump", at, w, "ok", None)
        if self.opt("none"):
            return ("jump", at, w, "none", None)
        if self.opt("error"):
            self.take(".")
            return ("jump", at, w, self.take(), None)
        return ("jump", at, w, "ok", self.expr())

    def statement(self):
        at, w = self.here(), self.w[self.i]
        if self.opt("let", "var") or w == "_" and self.w[self.i + 1] == "=":
            def target():
                return self.here(), self.take()
            names = self.many(")", target, "(") if self.now("(") else [target()]
            if len(names) == 1 and names[0][1] in RESERVED | {"_"} and w != "_":
                raise Unread("%s: no name" % (at,))
            array = self.type() if self.opt(":") else None
            if array and (array["kind"] in KINDS or array["odd"]):
                raise Unread("%s: a written type of a handle" % (at,))
            array = array if array and array["kind"] == "memory" else None
            self.take("=")
            s = ("let", at, names, self.expr(), array, w)
        elif self.now("return", "break", "continue"):
            s = self.jump()
        elif self.opt("static", "retained"):
            x, t = self.stored()
            if t["kind"] in KINDS or t["odd"]:
                raise Typed("Q20001", t["at"])
            self.take("=")
            self.logic()
            while not self.now(";"):
                self.take()
            s = ("static", at, x, t, w)
        elif self.opt("if"):
            c, a = self.logic(), self.block()
            return ("if", at, c, a, (self.one() if self.now("if") else self.block()) if self.opt("else") else None)
        elif w == "match":
            return ("do", at, self.expr())
        elif self.opt("while", "loop"):
            c, bound = self.logic() if w == "while" else None, self.logic() if self.opt("bound") else None
            body = self.block()
            return ("loop", at, c, bound, self.take("orelse") and self.block() if bound else None, body)
        elif self.opt("for"):
            x = self.take() if self.now("_") else self.name()
            self.take("in")
            e = [self.logic()]
            if self.opt("..", "..="):
                e.append(self.logic())
            return ("for", at, x, e, self.block())
        elif self.opt("within"):
            self.logic()
            return ("limit", at, self.block(), self.block() if self.opt("catch") else None)
        elif self.opt("lock"):
            def named():
                return self.here(), self.name()
            names = self.many(")", named, "(") if self.now("(") else [named()]
            if self.opt("budget"):
                self.logic()
            return ("lock", at, names, self.block())
        elif self.opt("defer", "errdefer"):
            if not self.now("{") and self.now(*RESERVED - {"try", "await", "not", "true", "false", "none"}):
                raise Unread("%s: no action" % (self.here(),))
            return ("clean", at, w == "defer", self.block() if self.now("{") else self.one())
        else:
            e = self.expr()
            if self.opt("=", "+=", "-=", "*=", "/=", "+|="):
                if e[0] not in ("name", "item", "part"):
                    raise Unread("%s: a store" % (at,))
                s = ("store", at, e, self.expr())
            elif e[0] in ("name", "part"):
                raise Unread("%s: no statement" % (at,))
            else:
                s = ("do", at, e)
        self.take(";")
        return s

    # ---- types, headers and the file
    def set(self):
        s = [self.take()]
        while self.opt("|"):
            s.append(self.take())
        return s[0] if s[0] in ("_", "same") else tuple(s)

    def type(self):
        """a dictionary: how, kind, more (what else has to agree), and what the bracket of a handle says"""
        t = {"at": self.here(), "how": "shared" if self.opt("shared") else ("&mut" if self.opt("mut") else "&") if self.opt("&") else "own",
             "exits": [], "odd": False, "pre": None, "post": None, "more": None, "maybe": self.opt("?")}
        if self.opt("["):
            size = "" if self.now("]") else self.take()
            self.take("]")
            return dict(t, kind="memory", more=(size, self.name()), odd=self.w[self.i - 1] in KINDS)
        t["kind"] = kind = self.name()
        if self.opt("<"):
            if self.now("&"):
                m = self.type()
                t["more"] = m["how"], m["more"]
            else:
                inner = []
                while not self.now(">"):
                    inner.append(self.take())
                t["more"], t["odd"] = "".join(inner), kind not in KINDS and bool(set(inner) & set(KINDS))
            self.take(">")
        if kind in KINDS["Pin"] and not self.now("["):
            return dict(t, kind="Pin", pre=(kind,), odd=t["maybe"])
        if kind not in KINDS:
            if kind[0].isupper() or self.now("["):
                raise Unread("%s: the type %s" % (t["at"], kind))
            t["kind"] = kind if kind in ("event", "noreturn") else "data"
            return t
        if kind in ("Transfer", "Store") and not t["more"]:
            raise Unread("%s: a Transfer without its memory, or a Store without its record" % (t["at"],))
        t["odd"] = t["maybe"]
        if self.opt("["):
            t["pre"] = self.set()
            if self.opt("->"):
                t["post"] = self.set()
            while t["post"] and self.opt(","):
                self.take("on")
                who = [self.take()]
                while self.opt("|"):
                    who.append(self.take())
                self.take("->")
                t["exits"].append((who, self.set()))
            self.take("]")
        return t

    def header(self):
        f = {"pub": self.opt("pub"), "task": self.take() == "task", "at": self.here(), "name": self.name(), "errors": [], "none": False,
             "gives": None, "waits": None}

        def param():
            x = self.name()
            self.take(":")
            return dict(self.type(), name=x)
        f["params"] = self.many(")", param, "(")
        if self.opt("->"):
            g = self.type()
            f["gives"], f["none"] = g, g["maybe"]
            if self.opt("!"):
                names = [self.name()] if not self.opt("(") else []
                while not names or self.w[self.i - 1] == "|":
                    names.append(self.name())
                    if not self.opt("|"):
                        self.take(")")
                        break
                f["errors"] = list(dict.fromkeys(e for n in names for e in self.sets.get(n, [n])))
        f["inside"] = self.opt("inside") and bool(self.take("interrupt"))
        if self.opt("waits"):
            f["waits"] = "stop"
            if self.opt("to"):
                self.take("its")
                self.take("end")
                f["waits"] = "end"
        f["body"] = None if self.opt(";") else self.block()
        return f

    def field(self):
        self.name()
        self.take(":")
        return self.type()

    def stored(self):
        """name and type of a static or a shared object; what stands behind them belongs to other pages"""
        x = self.name()
        self.take(":")
        t = self.type()
        while not self.now("=", ";"):
            self.take()
        return x, t

    def file(self):
        """[an item]; error sets are read first, wherever they stand"""
        for k, w in enumerate(self.w):
            if w == "error" and self.w[k + 2] == "=" and (k == 0 or self.w[k - 1] in (";", "}")):
                e = k + 3
                while self.w[e] != ";":
                    e += 1
                self.sets[self.w[k + 1]] = [x for m in self.w[k + 3:e] if m != "|" for x in self.sets.get(m, [m])]
        items = []
        while self.w[self.i]:
            at, w = self.here(), self.w[self.i]
            if self.now("pub", "fn", "task"):
                items.append(("fn", at, self.header()))
            elif w == "let":
                items.append(self.statement())
            elif self.opt("error"):
                while not self.opt(";"):
                    self.take()
            elif self.opt("event"):
                items.append(("event", at, self.name()))
                self.take(";")
            elif w == "layout" and self.w[self.i + 2] == "{":
                self.take()
                items.append(("layout", at, self.name(), self.many("}", self.field, "{")))
            elif self.opt("const", "shared"):
                x, t = self.stored()
                items.append((w, at, x, t, self.expr() if self.opt("=") else None))
                self.take(";")
            else:
                task = self.opt("run")
                if not task:
                    self.name()
                    while self.opt("."):
                        self.take()
                    self.take("->")
                    task = self.opt("run")
                here, x = self.here(), self.name()
                items.append(("begin", here, x, self.args(), task))
                while not self.opt(";"):
                    if self.now("{"):
                        raise Unread("%s: a brace on a run line" % (self.here(),))
                    self.take()
        return items


def below(n, limit=False, clean=False):
    """every tuple in n that says what it is: (it, whether a limit is around it, whether a cleanup is)"""
    if isinstance(n, (list, tuple)):
        if n and isinstance(n[0], str) and len(n) > 1 and isinstance(n[1], tuple) and len(n[1]) == 2:
            clean = clean or n[0] == "clean"
            limit = limit and n[0] != "clean"
            yield n, limit, clean
        for k, x in enumerate(n):
            yield from below(x, limit or n[0] in ("within", "limit") and k == 2, clean)


# ---- one way at a time
GO = "ok"


def count(part, more):
    """the length of a part, a text; empty where no number says it"""
    low, dots, high = part[4]
    high = more[0] if high == "end" else high
    return str(int(high) - int(low) + (dots == "..=")) if low.isdecimal() and high.isdecimal() else ""


def same(ways):
    """without what is there twice; a state is (names, hand)"""
    out = {}
    for w in ways:
        out.setdefault((w[0], frozenset(w[1].items())) + (repr(w[2:]),), w)
    return list(out.values())


class Program:
    def __init__(self, text):
        self.found, self.names, self.fns, self.items = set(), {}, {}, []
        for n in Text(text).file():
            if n[0] == "fn":
                self.fns[n[2]["name"]] = n[2]
            elif n[0] in ("event", "const", "shared", "layout"):
                self.storage(n)
            if n[0] in ("let", "begin", "shared"):
                self.items.append(n)
        self.started = {n[2] for n in self.items if n[0] == "begin" and not n[4]}
        for f in self.fns.values():
            self.no_ring(f, ())

    def no_ring(self, f, above):
        if f["name"] in above:
            raise Unread("%s calls itself" % f["name"])
        for g, _, _ in self.calls(f) if f["body"] else ():
            self.no_ring(g, above + (f["name"],))

    def storage(self, n):
        if n[0] == "layout":
            for t in n[3]:
                if t.get("odd") or t["kind"] in KINDS or t["how"] != "own":
                    raise Typed("Q20001", t["at"])
            self.names[n[2]] = ("data",)
            return
        t = {"kind": "event", "how": "own", "more": None} if n[0] == "event" else n[3]
        if t.get("odd") or t["kind"] == "Transfer" or n[0] != "shared" and t["kind"] in KINDS:
            raise Typed("Q20001", t["at"])
        if n[0] == "const" and t["kind"] == "data":
            self.names[n[2]] = ("data",)
        elif n[0] == "shared":
            self.names[n[2]] = ("shared", t["kind"], t["more"], wanted(t))
        else:
            self.names[n[2]] = ("event",) if n[0] == "event" else ("array", t["more"], n[0])

    # ---- what a caller asks about a function
    def calls(self, f):
        return [(self.fns[n[2]], limit, clean) for n, limit, clean in below(f["body"]) if n[0] == "call" and n[2] in self.fns]

    def waits(self, f):
        if f["body"] is None:
            return bool(f["waits"])
        return any(n[0] == "wait" or n[0] == "op" and self.op_waits(n) for n, _, _ in below(f["body"])) or any(self.waits(g) for g, _, _ in self.calls(f))

    @staticmethod
    def op_waits(n, how=("stop", "end")):
        return (n[3] in ("erase", "cancel", "save") or n[3] == "write" and len(n[4]) == 2) and "end" in how or n[3] in ("wait", "print") and "stop" in how

    def locks(self, f):
        if f["body"] is None:
            return any(p["how"] == "shared" for p in f["params"])
        return any(n[0] == "lock" for n, _, _ in below(f["body"])) or any(self.locks(g) for g, _, _ in self.calls(f))

    def can_stop(self, f):
        if f["body"] is None:
            return f["waits"] == "stop"
        return any(not clean and (n[0] == "wait" or n[0] == "op" and self.op_waits(n, ("stop",))) for n, _, clean in below(f["body"])) \
            or any(not clean and self.can_stop(g) for g, _, clean in self.calls(f))

    def is_stopped(self, f):
        """from each limit down through the calls"""
        if not hasattr(self, "reach"):
            self.reach = set()
            bodies = [g for g in self.fns.values() if g["body"]]
            todo = [g for g in self.fns.values() if g["pub"] or g["body"] is None] + [h for g in bodies for h, limit, _ in self.calls(g) if limit]
            while todo:
                g = todo.pop()
                if g["name"] not in self.reach:
                    self.reach.add(g["name"])
                    todo += [h for h, _, clean in self.calls(g) if not clean] if g["body"] else []
        return f["name"] in self.reach and self.can_stop(f)

    def keeps(self, f):
        """whether it has its handles for the whole program"""
        return f["task"] or f["inside"] or f["name"] in self.started

    # ---- headers
    def heading(self, f):
        bad = self.found
        for p in f["params"] + ([dict(f["gives"], name="")] if f["gives"] else []):
            result, kind, at = p["name"] == "", p["kind"], p["at"]
            if p["odd"] or kind == "Transfer" and p["how"] in ("own", "shared") or result and p["how"] in ("&", "&mut"):
                bad.add(("Q20001", at))
            if self.keeps(f) and p["how"] in ("&", "&mut") and not result:
                bad.add(("Q20331", at))
            if kind not in KINDS:
                continue
            given = [s for s in [p["pre"], p["post"]] + [s for _, s in p["exits"]] if isinstance(s, tuple)]
            if any(q not in KINDS[kind] for s in given for q in s) and not (result and p["odd"]):
                bad.add(("R20201", at))
            if result:
                continue
            if self.keeps(f) and p["how"] in ("&", "&mut"):
                continue
            if p["post"] is not None and p["how"] != "&mut":
                bad.add(("Q20325", at))
            elif p["post"] is None and p["how"] == "&mut" and (p["pre"] == "_" or p["pre"] is not None and len(set(p["pre"])) > 1):
                bad.add(("Q20323", at))
            elif p["post"] is not None:
                said = [w for who, _ in p["exits"] for w in who]
                has = f["errors"] + ["error"] * bool(f["errors"]) + ["none"] * f["none"] + ["cancelled"] * self.can_stop(f)
                if [w for w in said if w not in has]:
                    bad.add(("R20201", at))
                if len(said) != len(set(said)):
                    bad.add(("R20203", at))
                must = [w for w in f["errors"] if "error" not in said] + ["none"] * f["none"] + ["cancelled"] * self.is_stopped(f)
                if [w for w in must if w not in said]:
                    bad.add(("Q43104", at))

    # ---- all
    def run(self):
        for f in self.fns.values():
            self.heading(f)
        for body in [f["body"] for f in self.fns.values() if f["body"]]:
            for n, _, _ in below(body):
                if n[0] == "clean":
                    self.stays(n[3], 0)
        self.lent = {}
        for f in self.fns.values():
            if f["body"]:
                self.lends(f)
        Top(self).run()
        return self.found

    def stays(self, n, loops):
        """what would leave a cleanup, in all of its text"""
        if not isinstance(n, (tuple, list)):
            return
        if n and n[0] == "try" or n and n[0] == "jump" and (n[2] == "return" or not loops):
            self.found.add(("R25816", n[1]))
        for k, x in enumerate(n):
            if not (n[0] == "clean" and k == 3):
                self.stays(x, loops + (n[0] in ("loop", "for") and k == len(n) - 1))

    def lends(self, f):
        """follows all ways of f; the parameters whose memory went to the hardware on one of them"""
        if f["name"] not in self.lent:
            self.lent[f["name"]] = set()
            if f["body"]:
                b = Body(self, f)
                b.run()
                self.lent[f["name"]] = b.lent
        return self.lent[f["name"]]


def wanted(t):
    return KINDS.get(t["kind"], ("",)) if t["pre"] in (None, "_") else t["pre"]


class Body:
    """A state: {name: what it is}: ("data",), ("event",), ("shared", kind, more, states), ("array", (size, of), where), or for
    what can be gone (how, kind, more, what it stands for, its state or None). A result: (GO or a way out, state, what came out)."""
    def __init__(self, program, f):
        self.p, self.f, self.bad, self.lent = program, f, program.found, set()

    def run(self):
        f, starts = self.f, [{x: v for x, v in self.p.names.items() if v[-1] == "const"}]
        limits = ("call",) if self.p.is_stopped(f) else ()
        for p in f["params"]:
            kind, how, x = p["kind"], p["how"], p["name"]
            if kind == "data" and how != "shared":
                each = [("data",)]
            elif kind == "event":
                each = [("event",)]
            elif how == "shared":
                each = [("shared", kind, p["more"], wanted(p))]
            elif kind == "memory" and how == "own":
                each = [("array", p["more"], "copy")]
            else:
                thing = (("channel of", x), ("memory of", x)) if kind == "Transfer" else x
                each = [(how, kind, p["more"], thing, q) for q in wanted(p)]
            starts = [{**s, x: e} for s in starts for e in each]
        for s in starts:
            for way, st in self.block(f["body"], s, limits):
                if way == GO:
                    way = "left", "ok", f["body"][3], "Q43007"
                self.left(("left", "cancelled", way[2], "Q43009") if way[0] == "stop" else way, st, s)

    def left(self, way, st, start):
        """the body is left"""
        _, how, at, code = way
        for p in self.f["params"]:
            x = p["name"]
            if len(start[x]) != 5:
                continue
            q = st[x][4]
            if p["how"] == "own" and not self.p.keeps(self.f):
                if q is not None:
                    self.bad.add((code, at))
                continue
            want = wanted(p) if p["how"] == "own" else promised(p, how, self.f["errors"], start[x][4])
            if q not in want:
                self.bad.add(("Q43103", at, q is None))

    # ---- blocks
    def block(self, b, st, limits, inner=None):
        """[(GO, state) or (how it is left, state)]; inner: the names that stand for what is shared"""
        live, done, outer = [({**st, **(inner or {})}, ())], [], set(st)
        for s in b[2]:
            on = []
            for e, clean in live:
                if s[0] == "clean":
                    on.append((e, clean + ((s[2], id(s), frozenset(e)),)))
                    self.keep = {**getattr(self, "keep", {}), id(s): s[3]}
                    continue
                for way, e2 in self.step(s, e, limits):
                    (on if way == GO else done).append((e2, clean) if way == GO else (way, e2, clean))
            live = [(e, c) for _, e, c in same([(GO, e, c) for e, c in on])]
        out = []
        for way, e, clean in done + [(GO, e, c) for e, c in live]:
            error = way != GO and (way[0] == "stop" or way[0] == "left" and way[1] not in ("ok", "none"))
            ends = [e]
            for always, body, seen in reversed(clean):
                if always or error:
                    ends = [y for x in ends for y in self.cleaned(self.keep[body], x, seen)]
            at, code = (b[3], "Q43007") if way == GO else (way[2], "Q43009" if way[0] == "stop" else way[3] if way[0] == "left" else "Q43007")
            for x in ends:
                stay = {n for n in set(x) - outer if len(x[n]) == 5 and x[n][3] == ("static", n)}      # it is there again when the block is left
                wrong = [n for n in inner or () if len(x[n]) == 5 and x[n][4] not in x["shared " + n][3]] + [n for n in stay if x[n][4] is None]
                over = [n for n in set(x) - outer - stay if len(x[n]) == 5 and x[n][4] is not None]
                self.bad |= {("Q43103", at, x[n][4] is None) for n in wrong} | {(code, at) for n in over}
                if wrong or over:
                    continue
                out.append((way, {n: st[n] if n in (inner or ()) else v for n, v in x.items() if n in outer}))
        return same(out)

    def cleaned(self, body, st, seen):
        """a cleanup sees the names that stood above it, and no limit from outside; a way that would leave it ends (R25816)"""
        hidden, self.cleaning, loops, self.loops = {n: v for n, v in st.items() if n not in seen}, self.cleaning + 1, self.loops, 0
        out = [{**e, **hidden} for way, e in self.block(body, {n: v for n, v in st.items() if n in seen}, ()) if way == GO]
        self.cleaning, self.loops = self.cleaning - 1, loops
        return out

    cleaning = loops = 0

    # ---- expressions: [(way, state, what came out)]; a way that is no word leaves
    def each(self, parts, st, limits):
        """one after the other; how each ends is not asked: (the states behind them, the ways that leave)"""
        live, out = [st], []
        for p in parts:
            on = []
            for e in live:
                for way, e2, got in self.value(p, e, limits):
                    if got:
                        raise Unread("%s: a handle or its memory where a value is due" % (p[1],))
                    (on if isinstance(way, str) else out).append((GO, e2) if isinstance(way, str) else (way, e2, None))
            live = [e for _, e in same(on)]
        return live, out

    def stops(self, st, at, limits):
        return [(("stop", x, at), st, None) for x in limits]

    def see(self, x, st, at):
        """the name x"""
        if x in st:
            return st[x]
        if self.p.names.get(x) == ("data",):
            return ("data",)
        raise Unread("%s: `%s` is no name of this body" % (at, x))

    def use(self, x, st, at, writes=False):
        """memory is read or written: whether the way goes on"""
        v = self.see(x, st, at)
        if len(v) == 5 and v[4] is None:
            self.bad.add(("Q43005", at))
            return False
        if len(v) == 5 and writes and (v[0] == "&"):
            self.bad.add(("Q43101", at))
            return False
        return True

    def memory(self, x, st, at):
        """(size, type of an element) of the memory or the array x, None for something else"""
        v = self.see(x, st, at)
        return v[1] if v[0] == "array" else v[2] if len(v) == 5 and v[1] == "memory" else None

    def array(self, n, st, limits):
        """a value that may be an array: it is read"""
        if n[0] == "name" and self.memory(n[2], st, n[1]):
            return [(GO, st, None)] if self.use(n[2], st, n[1]) else []
        return [(way, e, None if got and got[0] == "copy" else got) for way, e, got in self.value(n, st, limits)]

    def value(self, n, st, limits):
        what, at = n[0], n[1]
        if what == "data":
            live, out = self.each(n[2], st, limits)
            return out + [(GO, e, None) for e in live]
        if what == "array":
            return self.array(n[2], st, limits)
        if what == "name":
            v = self.see(n[2], st, at)
            return [(GO, st, ("name", n[2]))] if v[0] != "data" else [(way, st, None) for way in (GO,) + (v[2] if len(v) == 3 else ())]
        if what == "dot":
            if self.see(n[2], st, at)[0] != "data":
                raise Unread("%s: %s" % (at, n[3]))
            return [(GO, st, None)]
        if what == "there":
            return [(GO, st, None)] if self.use(n[2], st, at) else []
        if what in ("item", "part"):
            more = self.memory(n[2], st, at)
            if more is None and (what == "part" or self.see(n[2], st, at)[0] != "data"):
                raise Unread("%s: an index" % (at,))
            got = ("copy", (count(n, more), more[1])) if what == "part" else None
            if got and not got[1][0]:
                raise Unread("%s: a part whose length no number says" % (at,))
            live, out = self.each(n[3], st, limits)
            return out + [(GO, e, got) for e in live if more is None or self.use(n[2], e, at)]
        if what == "and":
            live, out = self.each([n[2]], st, limits)
            for e in live:
                on, more = self.each([n[3]], e, limits)
                out += more + [(GO, x, None) for x in [e] + on]
            return same(out)
        if what == "panic":
            return self.each(n[2], st, limits)[1]
        if what == "pick":
            live, out = self.each([n[2]], st, limits)
            for e in live:
                for by in n[3:]:
                    if by[0] == "name" and self.see(by[2], e, at)[0] != "data":
                        raise Typed("Q20001", by[1])
                    out += [(w, x, None) for w, x in self.behind(by, e, limits)]
            return same(out)
        if what == "wait":
            event = n[3] and n[2][0][0] == "name" and self.see(n[2][0][2], st, at) == ("event",)
            live, out = self.each(n[2], st, limits) if not event else ([st], [])
            for e in live:
                self.waits(at)
                out += [(GO, e, None)] + self.stops(e, at, limits)
            return out
        if what == "within":
            me = ("limit", id(n))
            return [("Timeout", e, None) if way[:2] == ("stop", me) else (way, e, got) for way, e, got in self.value(n[2], st, limits + (me,))]
        if what in ("try", "else") and not self.fails(n[2], st):
            raise Unread("%s: it cannot fail" % (at,))
        if what == "try":
            out = []
            for way, e, got in self.value(n[2], st, limits):
                if way == GO or not isinstance(way, str):
                    out.append((way, e, got))
                elif not self.cleaning and self.member(way, at):
                    out.append((("left", way, at, "Q43008"), e, None))
            return out
        if what == "else":
            out = []
            for way, e, got in self.value(n[2], st, limits):
                if way == GO or not isinstance(way, str):
                    out.append((way, e, got))
                    continue
                for w, e2 in self.behind(n[3], e, limits):
                    out.append((w, e2, ("nothing",)) if w == GO else (w, e2, None))
            return same(out)
        if what == "match":
            return self.match(n, st, limits)
        if what == "claim":
            live, out = self.each(n[4], st, limits)
            self.bad.add(("Q43021", at))
            return out + [(GO, e, claimed(n)) for e in live]
        return self.call(n, st, limits)

    def kept(self, n, st):
        """the ways out of a value that gets a name as it is"""
        if n[0] == "within":
            return self.kept(n[2], st) + ("Timeout",)
        if n[0] == "name":
            return st[n[2]][2] if len(st.get(n[2], ())) == 3 else ()
        if n[0] == "call":
            g = self.p.fns[n[2]]
            return tuple(g["errors"]) + ("none",) * g["none"]
        if n[0] == "op" and len(st[n[2]]) == 5:
            return tuple(w for w in OPS[st[n[2]][1], n[3]][2] if w not in (GO, "cancelled"))
        return ("none",) if n[0] == "op" and n[3] in ("get", "push", "pop") else ()

    def fails(self, n, st):
        """whether this can end in more ways than one"""
        g = self.p.fns.get(n[2]) if n[0] == "call" else None
        size = len(st.get(n[2], ())) if n[0] in ("name", "op") else 0
        return n[0] == "within" or n[0] == "name" and size == 3 or bool(g) and bool(g["errors"] or g["none"]) \
            or n[0] == "op" and (n[3] in ("erase", "wait", "push", "pop", "get", "load", "save") or n[3] == "write" and size == 5)

    def behind(self, n, st, limits):
        """a block, a jump or a value behind `catch` or an arrow: [(GO or how it leaves, state)]"""
        if n[0] == "block":
            return self.block(n, st, limits)
        if n[0] == "jump":
            return self.step(n, st, limits)
        live, out = self.each([n], st, limits)
        return [(GO, e) for e in live] + [(w, e) for w, e, _ in out]

    def match(self, n, st, limits):
        out, got = [], self.value(n[2], st, limits)
        inner = n[2]
        outcome = self.fails(inner, st) and not (inner[0] == "op" and inner[3] == "get" and any("value" in who for who, _, _ in n[3]))
        for way, e, what in got:
            if not isinstance(way, str):
                out.append((way, e, None))
                continue
            if what:
                raise Unread("%s: a handle for a match" % (n[1],))
            arms = [a for a in n[3] if not outcome or way in a[0] or "_" in a[0] or "error" in a[0] and way not in (GO, "none")]
            if not arms:
                raise Unread("%s: no arm for %s" % (n[1], way))
            for who, by, at in arms[:1] if outcome else arms:
                if by[0] == "name" and self.see(by[2], e, at)[0] != "data":
                    raise Typed("Q20001", at)
                out += [(w, x, None) for w, x in self.behind(by, e, limits)]
        return same(out)

    def member(self, way, at):
        f = self.f
        if not f["task"] and way not in f["errors"] + ["none"] * f["none"]:
            raise Unread("%s: no way out %s" % (at, way))
        return True

    def waits(self, at):
        if self.locked:
            self.bad.add(("Q34006", at))

    locked = False

    # ---- calls
    def call(self, n, st, limits):
        """a call or an operation: its arguments run, then it asks for all it gets at once"""
        # hands: (how, kind, states, name, place of the argument, parameter); loan: how `start` gets its memory
        what, at, parts, hands, loan = n[0], n[1], [], [], None
        if what == "op":
            x, op, args = n[2:]
            v = self.see(x, st, at)
            if v == ("event",) and op in ("signal", "clear"):
                live, out = self.each([e for _, _, e, _ in args], st, limits)
                return out + [(GO, e, None) for e in live]
            if v[:2] in (("shared", "data"), ("data", "open")) and SHARED.get(op) == len(args):
                live, out = self.each([e for _, _, e, _ in args], st, limits)
                return out + [(way, e, None) for e in live for way in [GO] + ["none"] * (op in ("push", "pop", "get"))]
            g = OPS.get((v[1], op)) if len(v) == 5 else None
            if not g or op == "print" and v[2] != "Tx" or op == "split" and v[2] != "Both":
                raise Unread("%s: the operation %s" % (at, op))
            f, how, ways = None, g[3], g[2]
            hands.append((g[0], v[1], g[1], x, at, None))
            if op == "start":
                self.ends(args, st, parts, hands)
                loan = self.loan
            else:
                parts = [e for _, _, e, _ in args]
        else:
            f = self.p.fns.get(n[2])
            if f is None or f["task"]:
                raise Unread("%s: %s has no header here" % (at, n[2]))
            op, ways = None, None
            self.match_up(f["params"], n[3], st, parts, hands, False)
        live, out = self.each(parts, st, limits)
        for e in live:
            out += self.called(n, f, op, ways, hands, e, limits, loan)
        return out

    def ends(self, args, st, parts, hands):
        """the two ends of `start`"""
        if sorted(a[0] or "" for a in args) != ["from", "to"]:
            raise Unread("start")
        for word, lent, e, here in args:
            port = {"to": ("txd", "Tx"), "from": ("rxd", "Rx")}[word]
            if e[0] == "dot" and e[3] == [port[0]] and self.see(e[2], st, here)[1:3] in (("Usart", port[1]), ("Usart", "Both")):
                parts.append(("there", here, e[2]))
                continue
            if e[0] not in ("name", "part") or not self.memory(e[2], st, here):
                raise Unread("%s: this end of start" % (here,))
            how = self.see(e[2], st, here)[0]                        # a place and a part are lent, a reference is passed on
            if bool(lent) != (e[0] == "part" or how not in ("&", "&mut")) or word == "to" and lent == "&":
                raise Unread("%s: this end of start" % (here,))
            self.loan = how if how in ("&", "&mut") else lent
            parts += e[3] if e[0] == "part" else []
            hands.append(("to" if lent == "&mut" else word, "memory", ("",), e[2], here, None))          # a `&mut` asks for what can be written
        if len(hands) != 2:
            raise Unread("start")

    def match_up(self, params, args, st, parts, hands, begin):
        """arguments and parameters"""
        todo = list(params)
        for label, lent, e, at in args:
            p = next((p for p in todo if label in (None, p["name"])), None)
            if p is None:
                raise Unread("%s: an argument too many" % (at,))
            todo.remove(p)
            kind, how = p["kind"], p["how"]
            if begin and e[0] == "dot" and e[2] == "board" and kind == "Pin":
                parts.append(("net", at, ".".join(e[3])))
                continue
            if lent and e[0] in ("item", "part"):                    # in a call an element or a part counts as the whole
                more, want = self.memory(e[2], st, at), p["more"]
                fits = more and lent == how and (kind == "data" if e[0] == "item" else kind == "memory" and want[1] == more[1] and
                                                 want[0] in ("", count(e, more) or "?"))
                if not fits:
                    raise Unread("%s: `%s` wants something else" % (at, p["name"]))
                parts += e[3]
                hands.append((how, "memory", ("",), e[2], at, p))
                continue
            if kind == "data" and how in ("&", "&mut"):              # the place of a value: one name of it in a call, as for all others
                mine = [q for q in self.f["params"] if q["name"] == e[2] and q["kind"] == "data" and q["how"] in ("&", "&mut")]
                if e[0] not in (("name", "dot") if lent else ("name",)) or lent not in ("", how) or not lent and not mine \
                        or self.see(e[2], st, at)[0] != "data":
                    raise Unread("%s: `%s` wants a place" % (at, p["name"]))
                hands.append((how, "data", ("",), e[2], at, p))
                continue
            if kind == "data" and how != "shared" or kind == "memory" and how == "own":
                if lent:
                    raise Unread("%s: `%s` wants no loan" % (at, p["name"]))
                if kind == "memory":
                    parts.append(("array", at, e))
                else:
                    parts.append(e)
                continue
            if e[0] != "name":
                raise Unread("%s: `%s` wants a name" % (at, p["name"]))
            v = self.see(e[2], st, at)
            reference = v[0] in ("&", "&mut", "shared", "event")
            have = ("memory", v[1]) if v[0] == "array" else v[1:3] if len(v) >= 3 else (v[0], None)
            right = have[0] == kind and lent == ("" if reference or how in ("own", "shared") else how) and (v[0] == "shared") == (how == "shared")
            if right and kind == "memory":
                right = have[1][1] == p["more"][1] and p["more"][0] in ("", have[1][0])
            elif right and kind == "Transfer" and have[1] != p["more"]:
                raise Typed("Q25205", at)
            elif right and kind != "event":
                right = have[1] == p["more"]
            if not right:
                raise Unread("%s: `%s` is not what `%s` wants" % (at, e[2], p["name"]))
            hands.append(("event", kind, ("",), e[2], at, p) if kind == "event" else (how, kind, wanted(p) if kind != "memory" else ("",), e[2], at, p))
        if todo:
            raise Unread("an argument is missing")

    def refused(self, n, f, op, hands, st):
        """asks for all that the call gets; whether the way ends here"""
        at = n[1]
        if f and self.locked and self.p.locks(f):
            self.bad.add(("Q34135", at))
        end = twice = False
        for how, kind, states, x, here, p in hands:                  # an array of the body itself
            if self.see(x, st, at)[0] == "array" and (how in ("to", "from") or f and p["name"] in self.p.lends(f)):
                self.bad.add(("Q43204", here))
                end = True
        for (h1, _, _, x, a1, _), (h2, _, _, y, a2, _) in itertools.combinations(hands, 2):
            if x == y:
                if (h1, h2) != ("&", "&"):
                    self.bad.add(("Q43006", a2))
                    twice = True
        if twice:
            return True
        for how, kind, states, x, here, p in hands:
            v = self.see(x, st, at)
            if how == "shared" and kind in KINDS and set(v[3]) != set(states):
                self.bad.add(("Q43101", at))
                end = True
            if len(v) != 5:
                continue
            if v[4] is None:
                self.bad.add(("Q43005", at))
                end = True
            elif v[0] == "&" and how not in ("&", "from") or v[4] not in states:
                self.bad.add(("Q43101", at))
                end = True
        return end

    def called(self, n, f, op, ways, hands, st, limits, loan):
        at = n[1]
        if f and self.p.keeps(f) and (f["inside"] or any(p["how"] == "own" and p["kind"] in KINDS for p in f["params"])):
            self.bad.add(("Q34030", at))
        if self.refused(n, f, op, hands, st):
            return []
        mine = [q["name"] for q in self.f["params"] if q["kind"] == "memory"]
        for how, kind, _, x, _, p in hands:                          # what goes on to the hardware
            if (how in ("to", "from") or f and p["name"] in self.p.lends(f)) and len(self.see(x, st, at)) == 5 and st[x][3] in mine:
                self.lent.add(st[x][3])
        if self.p.waits(f) if f else self.p.op_waits((0, 0, 0, op, "ab")):
            self.waits(at)
        gone = [st[x][3] for how, _, _, x, _, _ in hands if how in ("own", "to", "from")]
        got = None
        if op == "start":
            memory = st[hands[1][3]]
            got = ("hand", at, [("own", "Transfer", (loan, memory[2]), tuple(gone), "Running")])
        elif op in ("finish", "cancel"):
            m = st[hands[0][3]][2]
            got = ("hand", at, [("own", "DmaChannel", None, gone[0][0], ""), (m[0], "memory", m[1], gone[0][1], ""), None])
        elif op == "split":
            got = ("hand", at, [("own", "Usart", r, (r, gone[0]), "") for r in ("Tx", "Rx")])
        out = []
        never = f and f["gives"] and f["gives"]["kind"] == "noreturn"
        for way in ways if ways else [GO] * (not never) + f["errors"] + ["none"] * f["none"] + ["cancelled"] * self.p.can_stop(f):
            behind = [st]
            for how, kind, _, x, _, p in hands:
                v = self.see(x, st, at)
                if len(v) != 5 or how == "&":
                    continue
                to = [None] if how in ("own", "to", "from") else [ways[way]] if ways else [""] if kind == "memory" else promised(p, way, f["errors"], v[4])
                behind = [{**e, x: v[:4] + (q,)} for e in behind for q in to]
            for e in behind:
                if way == "cancelled":
                    out += self.stops(e, at, limits)
                elif way == GO and f and f["gives"] and f["gives"]["kind"] in KINDS:
                    g = f["gives"]
                    mine = [st[x][3] for how, _, _, x, _, p in hands if how == "own" and (p["kind"], p["more"]) == (g["kind"], g["more"])]
                    out += [(GO, e, ("hand", at, [("own", g["kind"], g["more"], mine[0] if len(mine) == 1 else ("made", at), q)])) for q in wanted(g)]
                else:
                    out.append((way, e, got if way == GO else None))
        return out

    # ---- statements: [(GO or how it leaves, state)]
    def step(self, s, st, limits):
        what, at = s[0], s[1]
        if what == "static":
            if not self.p.keeps(self.f):
                raise Unread("%s: a static in a function" % (at,))
            _, _, x, t, word = s                                     # a `retained` array has a second copy and check words: no memory for the hardware
            kept = ("own", "memory", t["more"], ("static", x), "") if word == "static" else ("array", t["more"], "frame")
            return [(GO, self.fresh(x, kept if t["kind"] == "memory" else ("data",), st))]
        if what == "let":
            return self.let(s, st, limits)
        if what == "do":
            return self.let(("let", at, [(at, "_")], s[2], None, "_"), st, limits)
        if what == "store":
            place = s[2]
            memory = self.memory(place[2], st, at)
            if not memory and (place[0] == "part" or self.see(place[2], st, at)[0] != "data"):
                raise Unread("%s: a store" % (at,))
            live, out = self.each([("array", at, s[3])] + (place[3] if place[0] != "name" else []), st, limits)
            return [(w, e) for w, e, _ in out] + [(GO, e) for e in live if not memory or self.use(place[2], e, at, True)]
        if what == "jump":
            return self.jump(s, st, limits)
        if what == "if":
            live, out = self.each([s[2]], st, limits)
            out = [(w, e) for w, e, _ in out]
            for e in live:
                out += self.block(s[3], e, limits) + (self.block(s[4], e, limits) if s[4] else [(GO, e)])
            return same(out)
        if what == "loop":
            return self.loop(st, limits, s[2], s[3] is not None, s[4], s[5])
        if what == "for":
            if s[3][0][0] == "name" and self.memory(s[3][0][2], st, at):
                return self.loop(st, limits, ("item", s[3][0][1], s[3][0][2], []), False, None, s[4], s[2])
            live, out = self.each(s[3] if s[3][1:] else [("array", at, s[3][0])], st, limits)
            return same([(w, e) for w, e, _ in out] + [r for e in live for r in self.loop(e, limits, ("data", at, []), False, None, s[4], s[2])])
        if what == "limit":
            me, out = ("limit", id(s)), []
            for way, e in self.block(s[2], st, limits + (me,)):
                if way[:2] == ("stop", me):
                    out += self.block(s[3], e, limits) if s[3] else [(GO, e)]
                else:
                    out.append((way, e))
            return same(out)
        assert what == "lock"
        return self.lock(s, st, limits)

    def lock(self, s, st, limits):
        at, names, was = s[1], [x for _, x in s[2]], self.locked
        if was:
            self.bad.add(("Q34135", at))
        for i, x in enumerate(names):
            if names.index(x) < i:
                self.bad.add(("Q43006", s[2][i][0]))
                return []
        starts = [{}]
        for x in names:
            v = st.get("shared " + x) or self.see(x, st, at)         # it can be open already
            if v[0] != "shared":
                raise Unread("%s: %s is not shared" % (at, x))
            each = [("&mut", v[1], v[2], ("shared", x), q) for q in v[3]]
            each = each if v[1] in KINDS else [("data", "open") if v[1] == "data" else ("array", v[2], "shared")]
            starts = [{**e, x: c, "shared " + x: v} for e in starts for c in each]
        self.locked = True
        out = same([r for e in starts for r in self.block(s[3], st, limits, e)])
        self.locked = was
        return out

    def loop(self, st, limits, head, bound, arm, body, var=None):
        """every state in which the head can be reached, one after the other"""
        out, todo, seen = [], [st], []
        while todo:
            h = todo.pop()
            if h in seen:
                continue
            seen.append(h)
            live, more = self.each([head], h, limits) if head else ([h], [])
            out += [(w, e) for w, e, _ in more] + [(GO, e) for e in live if head]
            for e in live:
                out += self.block(arm, e, limits) if bound else []   # the count is used up, and the condition is still true
                if var and var in e:
                    raise Unread("%s twice" % var)
                self.loops += 1
                ways = self.block(body, {**e, var: ("data",)} if var else e, limits)
                self.loops -= 1
                for way, e2 in ways:
                    e2 = {n: v for n, v in e2.items() if n != var}
                    if way == GO or way[0] == "jump" and way[1] == "continue":
                        todo.append(e2)
                    else:
                        out.append((GO, e2) if way[0] == "jump" else (way, e2))
        return same(out)

    def jump(self, s, st, limits):
        _, at, word, way, e = s
        if word != "return":
            return [(("jump", word, at), st)] if self.loops or not self.cleaning else []
        if e is None:
            return [(("left", way, at, "Q43007"), st)] if not self.cleaning and (way == GO or self.member(way, at)) else []
        g = self.f["gives"]
        if g and g["kind"] == "memory":                              # an array is a value like others
            got = self.array(e, st, limits)
        elif e[0] == "name" and self.see(e[2], st, at)[0] != "data":
            got = self.taken(e[2], st, at)
        else:
            got = self.value(e, st, limits)
        out = []
        for way, e2, what in got:
            if not isinstance(way, str):
                out.append((way, e2))
                continue
            if way == GO and what and what[0] == "hand":
                if g is None or len(what[2]) != 1 or what[2][0][1] == "memory":
                    raise Unread("%s: this result" % (at,))
                if what[2][0][4] not in wanted(g):
                    self.bad.add(("Q43103", at, False))
            elif what:
                raise Unread("%s: this result" % (at,))
            if not self.cleaning and (way == GO or self.member(way, at)):
                out.append((("left", way, at, "Q43007"), e2))
        return out

    def taken(self, x, st, at):
        """the handle of a name is given away"""
        v = st[x]
        if len(v) != 5:
            raise Unread("%s: %s" % (at, x))
        if v[4] is None or v[0] == "&":
            self.bad.add(("Q43005" if v[4] is None else "Q43101", at))
            return []
        return [(GO, {**st, x: v[:4] + (None,)}, ("hand", at, [(v[0] if v[1] == "memory" else "own",) + v[1:]]))]

    def let(self, s, st, limits):
        _, at, names, e, array, word = s
        seen = self.see(e[2], st, at) if e[0] == "name" else ("data",)
        if (seen[0] == "array" or seen[:2] == ("own", "memory")) and word != "_":                # an array is copied
            more = array["more"] if array else self.memory(e[2], st, at)
            return [(GO, self.fresh(names[0][1], ("array", more, "frame"), st))] if self.use(e[2], st, e[1]) else []
        if seen[0] != "data":
            got = self.taken(e[2], st, at)
        else:
            got = self.value(e, st, limits)
        out = []
        for way, e2, what in got:
            if not isinstance(way, str):
                out.append((way, e2))
                continue
            if word == "_" and what and what[0] in ("name", "copy"):
                what = None
            if (array or e[0] == "data" and len(e) > 3 or what and what[0] == "copy") and word != "_":
                more = array["more"] if array else what[1] if what else ("", "u8")
                out.append((GO, self.fresh(names[0][1], ("array", more, "frame"), e2)))
            elif what and what[0] == "hand":
                out += self.fill(names, what, e2, word)
            elif what == ("nothing",) and gives_handle(self, e):
                raise Unread("%s: a handler without a handle" % (at,))
            else:
                kept = self.kept(e, st)
                for _, x in names if word != "_" else ():
                    e2 = self.fresh(x, ("data", "outcome", kept) if kept else ("data",), e2) if x != "_" else e2
                out.append((GO, e2))
        return same(out)

    @staticmethod
    def fresh(x, v, st):
        if x in st:
            raise Unread("%s is there already" % x)
        return {**st, x: v}

    def fill(self, names, what, st, word):
        """each name gets what came out"""
        _, where, things = what
        if isinstance(self, Top):
            things = [None if x == "_" else v for (_, x), v in zip(names, things)] if len(names) == len(things) else things
        if word == "_":
            self.bad.add(("Q43007", where))
            return []
        if len(names) != len(things):
            raise Unread("%s: names" % (where,))
        end, new = False, dict(st)
        for (at, x), v in zip(names, things):
            if v is None:
                new = self.fresh(x, ("data",), new) if x != "_" else new
            elif x == "_":
                self.bad.add(("Q43007", where))
                end = True
            elif x not in st:
                new[x] = v
            else:
                old = st[x]
                if len(old) != 5:
                    raise Unread("%s: %s is there already" % (at, x))
                if old[4] is not None or old[3] != v[3]:
                    self.bad.add(("Q43007" if old[4] is not None else "Q43105", at))
                    end = True
                new[x] = old[:4] + (v[4],)
        return [] if end else [(GO, new)]


def gives_handle(b, e):
    while e[0] in ("try", "within", "else"):
        e = e[2]
    if e[0] == "call":
        g = b.p.fns[e[2]]["gives"]
        return bool(g) and g["kind"] in KINDS
    return e[0] == "op" and e[3] in ("start", "finish", "cancel", "split")


def promised(p, way, errors, came):
    """the states in which a header leaves a handle"""
    if p["how"] == "&" or p["kind"] == "memory" or p["post"] is None and (p["pre"] in (None, "_") or len(set(p["pre"])) > 1):
        return (came,)
    if p["post"] is None:
        return p["pre"]
    said = [x for who, x in p["exits"] if way in who] + [x for who, x in p["exits"] if "error" in who and way in errors] + ["_"]
    s = p["post"] if way == GO else said[0]
    return KINDS[p["kind"]] if s == "_" else (came,) if s == "same" else s


def claimed(n):
    """what a claim gives"""
    _, at, path, split, args = n
    if path == "store" and not split and [e[0] for e in args] == ["name"]:
        return "hand", at, [("own", "Store", args[0][2], path, "")]
    kind = "Flash" if path == "flash" else "DmaChannel" if re.fullmatch(r"dma\d\.ch\d", path) else "Usart" if re.fullmatch(r"(lpu|us|u)art\d", path) else None
    if kind is None or split and kind != "Usart":
        raise Unread("%s: board.%s" % (at, path))
    if split:
        return "hand", at, [("own", "Usart", r, (r, path), "") for r in ("Tx", "Rx")]
    return "hand", at, [("own", kind, "Both" if kind == "Usart" else None, path, "Locked" if kind == "Flash" else "")]


class Top(Body):
    """the top level: one way from top to bottom"""
    def __init__(self, program):
        super().__init__(program, {"task": False, "inside": False, "name": "", "params": [], "errors": [], "none": False, "gives": None})
        self.claims = {}

    def run(self):
        st = dict(self.p.names)
        for n in self.p.items:
            if n[0] == "let":
                st = self.first(n, st)
            elif n[0] == "shared" and n[3]["kind"] in KINDS:
                e = n[4] or ("none",)
                if e[0] != "claim" or claimed(e)[2][0][1:3] != (n[3]["kind"], n[3]["more"]) or len(claimed(e)[2]) != 1:
                    raise Unread("%s: a shared handle begins with its claim" % (n[1],))
                self.once(e[2], e[1])
                if claimed(e)[2][0][4] not in wanted(n[3]):
                    self.bad.add(("Q43101", e[1]))
            elif n[0] == "begin":
                st = self.begin(n, st)

    def once(self, path, at):
        path = "flash" if path == "store" else path                  # the store lies in the flash
        if path in self.claims:
            self.bad.add(("Q43001", at))
        self.claims[path] = at

    def first(self, n, st):
        """a `let` with a claim, a split or another name"""
        _, at, names, e, array, word = n
        if e[0] == "claim":
            self.once(e[2], e[1])
            _, where, things = claimed(e)
            got = [(GO, st, ("hand", where, [v[:3] + ((v[3], e[1]),) + v[4:] for v in things]))]
        elif e[0] == "name" and len(self.see(e[2], st, at)) == 5:
            got = self.taken(e[2], st, at)
        elif e[0] == "op" and e[3] == "split":
            got = self.value(e, st, ())
        elif e[0] == "data" and not e[2]:
            return self.fresh(names[0][1], ("data",), st)
        else:
            raise Unread("%s: at the top level" % (at,))
        for _, e2, what in got:
            for _, e3 in self.fill(names, what, e2, word):
                return e3
        return st

    def begin(self, n, st):
        _, at, x, args, task = n
        f = self.p.fns.get(x)
        if f is None or f["task"] != task:
            raise Unread("%s: %s" % (at, x))
        parts, hands = [], []
        self.match_up(f["params"], args, st, parts, hands, True)
        for p in parts:
            if p[0] == "net":
                self.once(p[2], p[1])
            elif p[0] != "data" or p[2]:
                raise Unread("%s: a value that is worked out" % (p[1],))
        self.refused(n, None, None, hands, st)
        return {**st, **{h[3]: st[h[3]][:4] + (None,) for h in hands if len(st[h[3]]) == 5}}


def judge(text):
    """[(place, code)]"""
    try:
        found = Program(text).run()
    except Typed as e:
        return [(e.args[1], e.args[0])]
    left = {f[1] for f in found if f[0] in ("Q43007", "Q43008", "Q43009")}
    return sorted({(f[1], f[0]) for f in found if not (f[0] == "Q43103" and f[2:] == (True,) and f[1] in left)})


def edited(text, edit):
    """the program with the edit `line:column statement`: the statement stands behind the one that begins at this place"""
    place, new = edit.split(" ", 1)
    t = Text(text)
    k = t.at.index(tuple(map(int, place.split(":"))))
    while t.w[k] != ";":
        k += 1
    line, column = t.at[k]
    lines = text.split("\n")
    lines[line - 1] = lines[line - 1][:column] + " " + new + lines[line - 1][column:]
    return "\n".join(lines)


def compare(first, last, features):
    import handles
    import handles_programs
    accepted = left_out = more = bad = 0
    end = time.time() + 100
    for seed in range(first, last):
        if time.time() > end:
            last = seed
            break
        text = handles_programs.program(seed, **features)
        try:
            one = {(at, code) for at, code, _ in handles.judge(text)}
        except handles.NotRead:
            left_out += 1
            continue
        try:
            two = set(judge(text))
        except Unread as e:
            two = {("not read", str(e))}
        accepted += not one
        more += one > two
        if one != two and not (two and one > two):
            bad += 1
            print("seed %d: handles.py alone %s, here alone %s" % (seed, sorted(one - two), sorted(two - one)))
    print("%d programs, up to seed %d (%d more are left out): %d accepted, %d with more places named by handles.py, %d differ" %
          (last - first - left_out, last, left_out, accepted, more, bad))
    sys.exit(1 if bad else 0)


def main():
    a = [x for x in sys.argv[1:] if x[:2] != "--"]
    if "--random" in sys.argv and len(a) > 1:
        sys.path.append(os.path.dirname(os.path.abspath(__file__)))
        compare(int(a[0]), int(a[1]), {k: int(v) for k, v in (x.split("=") for x in a[2:])})
    if len(a) != 1:
        sys.exit(__doc__)
    text = open(a[0], encoding="utf-8").read()
    if "--check" not in sys.argv:
        for at, code in judge(text):
            print("%d:%d %s" % (at + (code,)))
        return
    bad = n = 0
    for piece in ("\n" + text).split("\n== ")[1:]:
        head, *lines = piece.split("\n")
        want, edits = [x[3:].split(" + ")[0] for x in lines if x[:3] == "-- "], [x.split(" + ")[1] for x in lines if x[:3] == "-- " and " + " in x]
        text = "\n".join(x for x in lines if x[:3] != "-- ") + "\n"
        n += 1
        try:
            got = ["%d:%d %s" % (at + (code,)) for at, code in judge(text)]
            got += ["not accepted with " + x for x in edits if judge(edited(text, x))]
        except Unread as e:
            got = ["not read: %s" % e]
        if got != want and not (got[0:1] and got[0].startswith("not read") and want and " not read" in want[0]):
            bad += 1
            print("program %s: %s, expected %s" % (head, got, want))
    print("%d programs, %d differ" % (n, bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
