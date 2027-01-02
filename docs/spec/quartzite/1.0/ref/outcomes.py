#!/usr/bin/env python3
"""Reference for pages 6 and 14.5 of quartzite 1.0: what a body gives, in which order its cleanups run, and which body is refused.
Python 3, standard library only.

usage: python3 -I outcomes.py <file>             prints every program of the file with its results
       python3 -I outcomes.py --check <file>     compares every program with the results that stand behind it

A program is quartzite; a blank line ends it. This reader knows `error`, `enum`, `fn`, `task`; numbers of type u8, `bool`, enums, `void`
and outcomes of them; `let`, `return`, `if`, `match`, `for`, `while`, `loop`, `break`, `continue`, `within`, `defer`, `errdefer`, `panic`,
calls, comparisons, `and`, `or`, `not`, `try`, `orelse`, `catch` and chains. It says `cannot read` with a place to everything else.
A function without a body is an operation from outside: it answers with a value, `none` or an error, as its header says. `waits` behind
the header: it waits, and a limit around the call can stop it; with `waits to its end` no limit does. A loop without a bound that stands
directly in a task cannot be read: the run line says whether the task may have it.

Results, each on a line that begins with `= `:
  Q25805 4:13                          a finding with its place, line and column in the program; brackets around a value are no place of theirs
  auto f u8!(A | B)                    what `!auto` stands for; `leaves t none | A`: what can leave the task t
  f(1): get(1)=0 note(2) -> error.A    one run of the last body of the program: the operations in their order, each with its arguments and
                                       its answer (`=stopped.2`: the second limit around it ends the wait), then what comes out:
                                       a value, `ok` for void, `none`, `error.A` or `panic.x`
Every run is there: each argument and each answer takes the numbers that the program itself compares with, 0 and 1.
"""
import itertools
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from outcomes_check import Check, fits               # noqa: E402
from outcomes_read import LEAVES, NotRead, Reader   # noqa: E402

MOST = 400                                           # runs of one program


class Way(Exception):
    """A way out that is under way: return, break, continue, panic, or a wait that a limit stops."""
    def __init__(self, kind, value=None, to=None):
        self.kind, self.value, self.to = kind, value, to


class Run:
    """One run of a body. An outcome is a pair: ok with its value, none, or err with its name; `script` says which answer each operation gives."""
    def __init__(self, p, script):
        self.p, self.script, self.asked, self.log, self.limits = p, script, [], [], []

    def body(self, name, args):
        f = self.p.fns[name]
        if f.body is None:
            return self.outside(f, args)
        try:
            self.block(f.body, [{p[0]: a for p, a in zip(f.params, args)}])
        except Way as w:
            if w.kind != "return":
                raise
            return w.value
        return ("ok", None)

    def values(self, ok):
        return {"u8": sorted(self.p.numbers), "bool": [False, True], "void": [None]}.get(ok) or ["." + m for m in self.p.enums[ok]]

    def outside(self, f, args):
        g = f.gives
        answers = [("ok", v) for v in self.values(g.ok)] + [("none", None)] * g.none + [("err", x) for x in sorted(g.errs)]
        live = list(itertools.takewhile(lambda x: x, reversed(self.limits)))
        if f.waits:
            answers += [("stop", k) for k in range(1, len(live) + 1)]
        text = "%s(%s)" % (f.name, ", ".join(show(a) for a in args))
        pick = answers[0]
        if len(answers) > 1:
            pick = answers[self.script[len(self.asked)] if len(self.asked) < len(self.script) else 0]
            self.asked.append(len(answers))
            text += "=stopped" + ("." + str(pick[1]) if pick[1] > 1 else "") if pick[0] == "stop" else "=" + show(pick)
        self.log.append(text)
        if pick[0] == "stop":
            raise Way("stop", to=live[pick[1] - 1])
        return pick

    def block(self, b, names):
        here, cleanups, way = names + [{}], [], None
        try:
            for s in b.body:
                if s.kind == "cleanup":
                    cleanups.append(s)
                else:
                    self.stmt(s, here)
        except Way as w:
            way = w
        if way and way.kind == "panic":
            raise way
        bad = way and (way.kind == "stop" or way.kind == "return" and way.value[0] == "err")
        for s in reversed(cleanups):
            if s.word == "defer" or bad:
                self.under(None, lambda: self.block(s.body, here))      # no limit from outside stops a cleanup
        if way:
            raise way

    def under(self, limit, what):
        self.limits.append(limit)
        try:
            return what()
        finally:
            self.limits.pop()

    def stmt(self, s, names):
        k = s.kind
        if k == "let":
            names[-1][s.name] = self.ev(s.e, names)
        elif k == "expr":
            self.ev(s.e, names)
        elif k == "match":
            self.match(s, names)
        elif k == "return":
            raise Way(k, self.ev(s.e, names) if s.e else ("ok", None))
        elif k in LEAVES:
            raise Way(k, getattr(s, "name", None))
        elif k == "if":
            if self.ev(s.c, names)[1]:
                self.block(s.a, names)
            elif s.b:
                self.side(s.b, names)
        elif k == "within":
            limit = [s]
            try:
                self.under(limit, lambda: self.block(s.body, names))
            except Way as w:
                if w.to is not limit:
                    raise
                self.block(s.h, names)
        else:
            rounds = iter(range(s.lo, s.hi)) if k == "for" else itertools.count()
            for i in rounds:
                if k == "loop" and s.c and not self.ev(s.c, names)[1]:
                    break
                if k == "loop" and i == s.n:
                    self.block(s.rest, names)
                    break
                try:
                    self.block(s.body, names + ([{s.name: ("ok", i)}] if k == "for" else []))
                except Way as w:
                    if w.kind == "break":
                        break
                    if w.kind != "continue":
                        raise

    def side(self, x, names):
        if x.kind not in LEAVES + ("block", "if"):
            return self.ev(x, names)
        self.block(x, names) if x.kind == "block" else self.stmt(x, names)
        return ("ok", None)

    def ev(self, e, names):
        k = e.kind
        if k == "value":
            return ("ok", e.v)
        if k == "none":
            return ("none", None)
        if k == "error":
            return ("err", e.name)
        if k == "name":
            return next(n[e.name] for n in reversed(names) if e.name in n)
        if k == "call":
            return self.body(e.name, [self.ev(a, names) for a in e.args])
        if k in ("and", "or"):
            a = self.ev(e.a, names)
            return self.ev(e.b, names) if a[1] == (k == "and") else a
        if k == "not":
            return ("ok", not self.ev(e.e, names)[1])
        if k == "compare":
            a, b = self.ev(e.a, names)[1], self.ev(e.b, names)[1]
            return ("ok", {"==": a == b, "!=": a != b}[e.op] if e.op in ("==", "!=") else {"<": a < b, ">": a > b, "<=": a <= b, ">=": a >= b}[e.op])
        if k == "either":
            return self.side(e.a if self.ev(e.c, names)[1] else e.b, names)
        if k == "match":
            return self.match(e, names)
        if k == "try":
            v = self.ev(e.e, names)
            if v[0] != "ok":
                raise Way("return", v)
            return v
        if k == "limit":
            limit = [e]
            try:
                return self.under(limit, lambda: self.ev(e.e, names))
            except Way as w:
                if w.to is not limit:
                    raise
                return ("err", "Timeout")
        if k == "bind":                                                 # a step of a chain: the value goes on, everything else goes by
            v = self.ev(e.e, names)
            return self.ev(e.then, names + [{"%": v}]) if v[0] == "ok" else v
        v = self.ev(e.e, names)                                         # orelse, catch
        return v if v[0] == "ok" else self.side(e.h, names)

    def match(self, e, names):
        v = self.ev(e.e, names)
        outcome = any(p[0] in ("ok", "none", "error", "errors") for a in e.arms for p in a.pats) or v[0] != "ok"
        case = ((v[0],) if v[0] != "err" else ("error", v[1])) if outcome else v[1]
        for arm in e.arms:
            for p in arm.pats:
                if fits(p, case):
                    return self.side(arm.way, names + [{p[1]: v}] if p[0] in ("ok", "errors") else names)


def show(v):
    if v[0] == "err":
        return "error." + v[1]
    return "none" if v[0] == "none" else "ok" if v[1] is None else str(v[1]).lower() if isinstance(v[1], bool) else str(v[1])


def kinds(ok, none, errs, some=" | "):
    return ("?" if none else "") + ok + ("!" + ("(%s)" if len(errs) > 1 else "%s") % some.join(sorted(errs)) if errs else "")


def results(text):
    """The lines of results of one program."""
    p = Reader(text)
    c = Check(p)
    if c.found:
        return ["%s %d:%d" % ((code,) + at) for at, code in sorted(c.found)]
    out = ["auto %s %s" % (f, kinds(p.fns[f].gives.ok, c.gave[f].none, c.gave[f].errs)) for f in p.order if p.fns[f].gives.auto]
    out += ["leaves %s %s" % (f, " | ".join(["none"] * c.left[f][0] + sorted(c.left[f][1])) or "nothing") for f in p.order if p.fns[f].kind == "task"]
    entry = p.fns[[f for f in p.order if p.fns[f].body][-1]]
    runs = 0
    for args in itertools.product(*([("ok", v) for v in Run(p, []).values(t.ok)] + [("none", None)] * t.none + [("err", x) for x in sorted(t.errs)] for _, t, _ in entry.params)):
        script = []
        while script is not None:
            r = Run(p, script)
            try:
                end = show(r.body(entry.name, args))
            except Way as w:
                end = "panic." + w.value
            runs += 1
            if runs > MOST:
                raise NotRead("cannot read this program: more than %d runs" % MOST)
            out.append(" ".join(["%s(%s):" % (entry.name, ", ".join(show(a) for a in args))] + r.log + ["->", end]))
            script = script + [0] * (len(r.asked) - len(script))
            while script and script[-1] == r.asked[len(script) - 1] - 1:
                script.pop()
            script = script[:-1] + [script[-1] + 1] if script else None
    return out


def programs(path):
    """The programs of a file: (their text, the lines of their results)."""
    out, text, want = [], [], []
    for line in open(path).read().splitlines() + [""]:
        if line.startswith("= "):
            want.append(line[2:])
        elif line.strip():
            text.append(line)
        elif text:
            out.append(("\n".join(text), want))
            text, want = [], []
    return out


def main():
    bad = n = 0
    for text, want in programs(sys.argv[-1]):
        try:
            got = results(text)
        except NotRead as e:
            got = [str(e)]
        n += 1
        if "--check" not in sys.argv:
            print(text + "\n" + "\n".join("= " + x for x in got) + "\n")
        elif got != want:
            bad += 1
            print("program %d differs:\n%s\n%s" % (n, text, "\n".join("  " + x for x in got)))
    if "--check" in sys.argv:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
