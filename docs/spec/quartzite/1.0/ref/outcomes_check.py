#!/usr/bin/env python3
"""The findings of outcomes.py: types, the ways out of each body, and the outcomes that nobody takes on one of them."""
from outcomes_read import LEAVES, N, NOTHING, NotRead, T


def join(a, b):
    """What is open where two ways meet; None is a place that no way reaches."""
    return b if a is None else a if b is None else a | b


def joined(ways):
    """What is open where all these ways meet."""
    flow = None
    for f in ways:
        flow = join(flow, f)
    return flow


def spots(e):
    """The expressions that give the value of e: itself, or those in its branches."""
    if e.kind == "either":
        return [x for side in (e.a, e.b) if side.kind not in LEAVES for x in spots(side)]
    if e.kind == "match":
        return [x for arm in e.arms if arm.way.kind not in LEAVES + ("block",) for x in spots(arm.way)]
    return [e]


def calls(x, how="free"):
    """Every call in a tree, and whether a limit that stands around it can stop it: `limited`; `free`, if one around the body can; `shut`, not."""
    if isinstance(x, (list, tuple)):
        for y in x:
            yield from calls(y, how)
    elif isinstance(x, N):
        if x.kind == "call":
            yield x.name, how
        for key, y in x.__dict__.items():
            yield from calls(y, "limited" if x.kind == "limit" or (x.kind == "within" and key == "body") else "shut" if x.kind == "cleanup" else how)


class Block:
    def __init__(self, kind, rec=None):
        self.kind, self.rec, self.names, self.cleanups, self.mine = kind, rec, {}, [], []


class Check:
    """All bodies of a program: its findings, and what each function gives."""
    def __init__(self, p):
        self.p, self.found, self.gave, self.left = p, set(), {}, {}
        where = {f: list(calls(p.fns[f].body)) for f in p.order}
        self.waits = {f for f in p.order if p.fns[f].waits}
        for _ in p.order:
            self.waits |= {f for f in p.order if any(g in self.waits for g, _ in where[f])}
        # A limit can stop a body when a call of it stands under one, itself or through other bodies. A `pub` function has callers that nobody knows.
        self.stopped = {g for f in p.order for g, how in where[f] if how == "limited"} | {f for f in p.order if p.fns[f].pub}
        for _ in p.order:
            self.stopped |= {g for f in self.stopped & set(p.order) for g, how in where[f] if how == "free"}
        for f in p.order:
            self.gives(f, None)

    def gives(self, name, at):
        f = self.p.fns.get(name)
        if not f:
            raise NotRead("cannot read `%s` at %d:%d" % ((name,) + at))
        if name not in self.gave:
            self.gave[name] = None                                      # a body that calls itself comes back to this
            t = Walk(self, f).run() if f.body else f.gives
            self.gave[name] = t
        if self.gave[name] is None:
            raise NotRead("cannot read `%s` at %d:%d: it calls itself" % ((name,) + at))
        return self.gave[name]


class Walk:
    """One body. `flow` holds the outcomes that have a name and that nobody has taken yet, each as the place where it came from.
    Behind an expression e it stands in `e.ways` for each case that e can have, and what takes one case begins with that."""
    def __init__(self, c, f):
        self.c, self.f, self.blocks, self.flow, self.none, self.errs = c, f, [], NOTHING, False, set()
        self.task = f.kind == "task"

    def find(self, code, at):
        self.c.found.add((at, code))

    def inside(self, kind):
        return any(B.kind == kind for B in self.blocks)

    def run(self):
        f, B = self.f, Block("fn")
        self.blocks.append(B)
        for name, t, at in f.params:
            self.fill(B, name, t, at)
        for s in f.body.body:
            self.stmt(s)
        if f.gives.ok != "void" and self.flow is not None:
            self.find("Q25833", f.body.end)
        self.flow = self.out([B])
        if f.gives.auto and f.pub:
            self.find("Q25811", f.gives.auto)
        self.c.left[f.name] = (self.none, self.errs)
        return T(f.gives.ok, f.gives.none, self.errs if f.gives.auto else f.gives.errs)

    def fill(self, B, name, t, at, kept=True):
        if any(name in b.names for b in self.blocks if name != "%"):
            raise NotRead("cannot read the second `%s` at %d:%d" % ((name,) + at))
        open_ = kept and not t.plain()
        B.names[name] = (t, at if open_ else None)
        if open_:
            B.mine.append(at)
            self.flow = None if self.flow is None else self.flow | {at}

    def out(self, left, error=False):
        """A way out of the blocks `left`, the inner first: their cleanups run, then nothing of theirs may be open. Gives the flow behind them."""
        if self.flow is None:
            return None
        flow, blocks = self.flow, self.blocks
        for B in left:
            for s in reversed(B.cleanups):
                if s.word == "defer" or error:
                    self.blocks = blocks[:blocks.index(B) + 1]
                    self.block(s.body, Block("cleanup"))
            for at in B.mine:
                if self.flow is not None and at in self.flow:
                    self.find("Q45801", at)
                    self.flow -= {at}
        behind, self.flow, self.blocks = self.flow, flow, blocks
        return behind

    def block(self, b, B=None):
        B = B or Block("block")
        self.blocks = self.blocks + [B]
        for s in b.body:
            self.stmt(s)
        self.flow = self.out([B])
        self.blocks = self.blocks[:-1]

    def may_stop(self):
        """Here a wait may end by a limit: by each `within` block around it, and by one around the call of this body."""
        left = []
        for B in reversed(self.blocks):
            left.append(B)
            if B.kind == "cleanup":
                return
            if B.kind == "within":
                B.rec.stops = join(B.rec.stops, self.out(left, True))
        if self.f.name in self.c.stopped:
            self.out(left, True)

    def leaves(self, t, at, tried=False):
        """The cases of t beside its value leave the body: has its header room for them?"""
        g = self.f.gives
        if self.task or g.auto:
            self.errs |= t.errs
            self.none |= t.none
            if not self.task and t.none and not g.none:
                self.find("Q25806", at)
        elif tried and g.plain():
            self.find("Q25807", at)
        elif t.errs - g.errs:
            self.find("Q25805", at)
        elif t.none and not g.none:
            self.find("Q25806", at)

    def go(self, ways):
        """Ways out of the body: each case with what is open in it."""
        for case, self.flow in ways.items():
            self.out(self.blocks[::-1], case not in ("ok", "none"))
        self.flow = None

    # ---- statements
    def stmt(self, s):
        k = s.kind
        if k == "let":
            t = self.ty(s.e)
            if s.typed:
                self.fit(t, s.typed.ok, s.e.at)
                if t.errs - s.typed.errs or t.none and not s.typed.none:
                    raise NotRead("cannot read the type at %d:%d: the value does not fit" % s.at)
                t = s.typed
            if t.ok is None or t.ok == "void" and t.plain():
                raise NotRead("cannot read the `let` at %d:%d: there is no value" % s.at)
            self.fill(self.blocks[-1], s.name, t, s.e.at)
        elif k == "expr":
            self.effect(s.e, s.drop)
        elif k == "match":
            self.match(s, True)
        elif k == "return":
            self.gone(s)
        elif k == "panic":
            self.flow = None
        elif k in ("break", "continue"):
            left = []
            for B in reversed(self.blocks):
                left.append(B)
                if B.kind in ("loop", "cleanup"):
                    break
            if left[-1].kind == "loop":
                setattr(left[-1].rec, k, join(getattr(left[-1].rec, k), self.out(left)))
            else:
                self.find("R25816" if left[-1].kind == "cleanup" else "Q34242", s.at)
            self.flow = None
        elif k == "if":
            self.plain(s.c, "bool")
            start = self.flow
            self.block(s.a)
            a, self.flow = self.flow, start
            if s.b:
                self.block(s.b) if s.b.kind == "block" else self.stmt(s.b)
            self.flow = join(a, self.flow)
        elif k in ("for", "loop"):
            self.loop(s)
        elif k == "cleanup":
            flow = self.flow
            self.block(s.body, Block("cleanup"))                        # read where it stands, also when no way comes to it
            self.flow = flow
            self.blocks[-1].cleanups.append(s)
        elif k == "within":
            rec = N("rec", s.at, stops=None)
            self.block(s.body, Block("within", rec))
            end, self.flow = self.flow, rec.stops                    # no wait in it, no way to its `catch`
            if s.h is None:
                self.find("Q45801", s.at)
            else:
                if not s.h.body:
                    self.find("Q34123", s.word)
                self.block(s.h)
            self.flow = join(end, self.flow)

    def gone(self, s):
        """return"""
        g, ts, ways = self.f.gives, [], {"ok": self.flow}
        if s.e:
            self.ty(s.e)
            ts, ways = [(x, x.t) for x in spots(s.e)], s.e.ways
        if self.inside("cleanup"):
            self.find("R25816", s.at)
        else:
            for x, t in ts:
                self.fit(t, g.ok, x.at)
                if t.ok is not None and g.plain() and not g.auto and not t.plain():
                    self.find("Q25802", x.at)
                elif not t.plain():
                    self.leaves(t, x.at)
            self.go(ways)
        self.flow = None

    def loop(self, s):
        if s.kind == "loop" and s.n is None:
            if self.task and len(self.blocks) == 1:
                raise NotRead("cannot read the loop at %d:%d: whether it needs a bound stands on the run line of the task" % s.at)
            self.find("Q34203", s.at)
        elif s.kind == "loop" and s.rest is None:
            self.find("Q34245", s.at)
        # Read once: a round can take an outcome from outside and never bring one back, so nothing grows. It may also run no round at all.
        if s.kind == "loop" and s.c:
            self.plain(s.c, "bool")
        asked, rec = self.flow, N("rec", s.at)
        setattr(rec, "break", None), setattr(rec, "continue", None)
        B = Block("loop", rec)
        if s.kind == "for" and s.name != "_":
            self.fill(B, s.name, T("u8"), s.at)
        self.block(s.body, B)
        self.flow = asked
        if s.kind == "loop" and s.rest:
            self.block(s.rest)
        if s.kind == "for" or s.c or not s.rest:
            self.flow = join(self.flow, asked)
        self.flow = join(self.flow, getattr(rec, "break"))

    # ---- expressions
    def ty(self, e):
        e.ways = None
        e.t = self.type_of(e)
        if e.ways is None:                                              # each case of it comes the same way
            e.ways = {c: self.flow for c in e.t.cases()}
        else:
            self.flow = joined(e.ways.values())
        return e.t

    def fit(self, t, want, at):
        """Plain types are no matter of this reference: where they do not fit, it does not read on."""
        if t.ok not in (None, want) and not (t.ok == "member" and want in self.c.p.enums):
            raise NotRead("cannot read the value at %d:%d: `%s` where `%s` has to stand" % (at + (t.ok, want)))

    def plain(self, e, want):
        self.ty(e)
        for x in spots(e):
            self.fit(x.t, want, x.at)
            if not x.t.plain():
                self.find("Q25802", x.at)

    def effect(self, e, drop=False):
        """An expression whose value goes nowhere; `drop`: `_ =` stands in front of it."""
        self.ty(e)
        for x in spots(e):
            if not x.t.plain():
                self.find("Q45801", x.at)
            elif x.t.ok in (None, "void"):
                continue
            elif x.kind == "handle" and x.w == "catch" and x.h.kind not in LEAVES + ("block",) and not list(calls(x.h)):
                self.find("Q34123", x.word)
            elif not drop:
                self.find("Q20328", x.at)

    def side(self, x, value=True):
        """A branch, an arm or what stands behind a handler word."""
        if x.kind in LEAVES:
            self.stmt(x)
        elif x.kind == "block":
            self.block(x)
            if value and self.flow is not None:
                self.find("Q25833", x.end)
        elif value:
            return self.ty(x)
        else:
            self.effect(x)
        return T(None)

    def type_of(self, e):
        k = e.kind
        if k == "value":
            return T(e.lit)
        if k == "none":
            return T(None, True)
        if k == "error":
            return T(None, False, {e.name})
        if k == "name":
            for B in reversed(self.blocks):
                if e.name in B.names:
                    t, at = B.names[e.name]
                    if at and self.flow is not None:
                        self.flow -= {at}
                    return t
            raise NotRead("cannot read the name `%s` at %d:%d" % ((e.name,) + e.at))
        if k == "call":
            return self.call(e)
        if k in ("and", "or"):
            self.plain(e.a, "bool")
            short = self.flow
            self.plain(e.b, "bool")
            self.flow = join(short, self.flow)
        elif k == "not":
            self.plain(e.e, "bool")
        elif k == "compare":
            self.plain(e.a, "u8"), self.plain(e.b, "u8")
        elif k == "either":
            self.plain(e.c, "bool")
            start, ts = self.flow, []
            for x in (e.a, e.b):
                self.flow = start
                ts.append(self.side(x))
            return self.both(e, ts, (e.a, e.b))
        elif k == "match":
            return self.match(e, False)
        elif k == "try":
            t = self.ty(e.e)
            if self.inside("cleanup"):
                self.find("R25816", e.at)
            elif t.plain():
                self.find("Q25815", e.at)
            else:
                self.leaves(t, e.at, True)
                self.go({c: f for c, f in e.e.ways.items() if c != "ok"})
                self.flow = e.e.ways.get("ok")
            return T(t.ok)
        elif k == "limit":
            B = Block("within", N("rec", e.at, stops=None))
            self.blocks = self.blocks + [B]
            t = self.ty(e.e)
            self.blocks = self.blocks[:-1]
            e.ways = dict(e.e.ways, Timeout=join(e.e.ways.get("Timeout"), B.rec.stops))     # from the middle of e, where a wait is stopped
            return T(t.ok, t.none, t.errs | {"Timeout"})
        elif k == "bind":
            return self.bind(e)
        else:
            return self.handle(e)
        return T("bool")

    def both(self, e, ts, sides):
        """The type of an `if` or a `match` from those of its branches, and its ways."""
        e.ways = {}
        for x in sides:
            for c, f in (getattr(x, "ways", None) or {}).items():
                e.ways[c] = join(e.ways.get(c), f)
        ok = {t.ok for t in ts if t.ok}
        if len(ok) > 1:
            raise NotRead("cannot read two branches of the types %s" % sorted(ok))
        return T(ok.pop() if ok else None, any(t.none for t in ts), NOTHING.union(*(t.errs for t in ts)))

    def call(self, e):
        f = self.c.p.fns.get(e.name)
        gives = self.c.gives(e.name, e.at)
        if len(f.params) != len(e.args):
            raise NotRead("cannot read the arguments at %d:%d" % e.at)
        for a, (_, want, _) in zip(e.args, f.params):
            if want.plain():
                self.plain(a, want.ok)
                continue
            self.fit(self.ty(a), want.ok, a.at)
            if a.t.errs - want.errs or a.t.none and not want.none:
                raise NotRead("cannot read the argument at %d:%d: it does not fit" % a.at)
        if e.name in self.c.waits:
            self.may_stop()
        return gives

    def bind(self, e):
        """A step of a chain: its mark says whether it, or in front of the first step the value, can be absent or fail."""
        t, f = self.ty(e.e), self.c.gives(e.then.name, e.then.at)
        if e.first and not t.plain():
            if e.m == "|>":
                self.find("Q25801", e.mark)
        elif not f.plain() and e.m == "|>":
            self.find("Q25803", e.mark)
        elif f.plain() and e.m == "!>":
            self.find("Q25804", e.mark)
        B = Block("arm")
        B.names["%"] = (T(t.ok), None)
        self.blocks, self.flow = self.blocks + [B], e.e.ways.get("ok")
        self.ty(e.then)
        self.blocks = self.blocks[:-1]
        e.ways = dict(e.then.ways)
        for c in t.cases():
            if c != "ok":                                               # goes past the step
                e.ways[c] = join(e.ways.get(c), e.e.ways[c])
        return T(f.ok, t.none or f.none, t.errs | f.errs)

    def handle(self, e):
        tried = e.e.kind == "try"
        x = e.e.e if tried else e.e
        t = self.ty(x)
        good, h, void = x.ways.get("ok"), e.h, t.ok == "void"
        self.flow = joined(f for c, f in x.ways.items() if c != "ok")
        if tried:
            self.find("Q15801", e.e.at)
        elif t.plain():
            self.find("Q25815", e.word)
        elif t.none and t.errs:
            self.find("Q25818", e.word)
        elif t.none != (e.w == "orelse"):
            self.find("Q20324", e.word)
        elif e.w == "orelse" and self.hands_on(h, ("none",)) and (self.task or self.f.gives.none):
            self.find("Q25829", e.word)
        elif e.w == "catch" and h.kind == "block" and not h.body and void:
            self.find("Q34123", e.word)
        if h.kind in LEAVES + ("block",):
            self.side(h, not void)
        else:
            self.plain(h, t.ok)
        self.flow = join(good, self.flow)
        return T(t.ok)

    def hands_on(self, way, pat):
        """Whether an arm or a handler gives its case back as it came."""
        if self.inside("cleanup"):
            return False
        way = way.body[0] if way.kind == "block" and len(way.body) == 1 else way
        e = way.e if way.kind == "return" else None
        return bool(e) and (e.kind == pat[0] == "none" or e.kind == pat[0] == "error" and e.name == pat[1] or e.kind == "name" and pat[0] == "errors" and e.name == pat[1])

    def match(self, e, stmt):
        t = self.ty(e.e)
        pats = [p for arm in e.arms for p in arm.pats]
        outcome = any(p[0] in ("ok", "none", "error", "errors") for p in pats) or not t.plain() and all(p[0] == "rest" for p in pats)
        if outcome and any(p[0] == "in" for p in pats):
            raise NotRead("cannot read the `match` at %d:%d: values beside cases" % e.at)
        if outcome and t.plain():
            self.find("Q25815", e.at)
        elif not outcome and not t.plain():
            for x in spots(e.e):
                self.find("Q25802", x.at)
        cases = {"u8": range(256), "bool": (False, True)}.get(t.ok) or ["." + m for m in self.c.p.enums.get(t.ok, ())]
        if any(p[0] == "in" and {type(v) for v in p[1]} != {type(v) for v in cases} for p in pats):
            raise NotRead("cannot read the `match` at %d:%d: its patterns do not fit" % e.at)
        if outcome:
            cases = [("ok",)] + [("none",)] * t.none + [("error", x) for x in sorted(t.errs)]
        left, start, end, ts = list(cases), self.flow, None, []
        ways = {("ok",) if c == "ok" else ("none",) if c == "none" else ("error", c): f for c, f in e.e.ways.items()}
        for arm in e.arms:
            takes = [c for c in left if any(fits(p, c) for p in arm.pats)]
            left = [c for c in left if c not in takes]
            if not takes and outcome != t.plain():
                self.find("Q25832", arm.at)
            errors = {c[1] for c in takes if outcome and c[0] == "error"}
            B, self.flow = Block("arm"), joined(ways.get(c) for c in takes) if outcome else start
            self.blocks = self.blocks + [B]
            for p in arm.pats:
                if p[0] in ("ok", "errors") and p[1]:
                    if p[0] == "ok" and t.ok == "void":
                        raise NotRead("cannot read the arm at %d:%d: there is no value" % arm.at)
                    self.fill(B, p[1], T(t.ok) if p[0] == "ok" else T(None, False, errors or {"?"}), arm.at, False)
            if stmt and errors and arm.way.kind == "block" and not arm.way.body:
                self.find("Q34123", arm.at)
            ts.append(self.side(arm.way, not stmt))
            self.blocks = self.blocks[:-1]
            end = join(end, self.flow)
        if left and outcome != t.plain():
            self.find("Q25831", e.at)
        good = [a for a in e.arms if a.pats[0][0] == "ok"]
        rest = [a for a in e.arms if a not in good]
        g = self.f.gives
        if len(good) == 1 and rest and all(len(a.pats) == 1 and self.hands_on(a.way, a.pats[0]) for a in rest) and not left \
                and (good[0].way.kind == "name" and good[0].way.name == good[0].pats[0][1] or good[0].way.kind == "block" and not good[0].way.body) \
                and (self.task or (g.none or not t.none) and (g.auto or not t.errs - g.errs)):
            self.find("Q25829", e.at)
        t, self.flow = self.both(e, ts, [a.way for a in e.arms] if not stmt else []), end
        return t


def fits(p, case):
    if p[0] == "in":
        return case in p[1]
    return p[0] == "rest" or (p[0] == "errors" and case[0] == "error") or (p[0] == case[0] and (p[0] != "error" or p[1] == case[1]))
