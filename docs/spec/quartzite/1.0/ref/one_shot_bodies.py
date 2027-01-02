#!/usr/bin/env python3
"""Reference for the bodies of page 7b: where a one-shot is armed and fired, and what a program does wrong with it. It is handles.py, the
judge of chapter 7, with the kind `OneShot`, its three headers and one mark more. Python 3, standard library only.

usage: python3 -I one_shot_bodies.py <file.qz>           one line for each finding; exit 1 if there is one, 3 where a form is not read
       python3 -I one_shot_bodies.py --check <vectors>   compares every program of the file with the findings that stand behind it

The files and the findings have the form of handles.py. Added to it:
  the mark    An armed channel is undecided until an event has been awaited that was cleared behind its `arm`. So behind an `arm`, and
              behind a call that gives the channel back `Armed`, it is undecided. `go.clear();` counts for this `go`; `go.signal();`, and a
              call that gets `go`, take that back. `await go` decides for each channel for which `go` counts, also when its limit ends it.
              A call that wants a channel `Armed` and may change it is a fire: Q34716 where it can be undecided there.
  the header  A task, a handler and a `shared` have a channel as `OneShot[Safe]`; anything else is Q20001 at the type.
  the modes   `mode name [entry] { stops [..]; arms [..]; .. }`: a context that arms a channel runs in no mode without `arms` for it, and
              the `entry` mode names none: Q34717 at the `arm`, or at the call that leads to it, or at the name in the `arms` of `entry`.
              A channel is followed in every shape: behind a `&mut`, by value into a function and out of it again, and through a `shared`
              to its `lock`. Where two go in by value and one comes out, it can be either. A function without a body arms what its header
              can give back `Armed`.
              A program without a mode has one, the entry.
"""
import os
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import handles                                                       # noqa: E402
import handles_read as reader                                        # noqa: E402

HEADERS = """fn arm(s: &mut OneShot[Safe -> Armed, on error -> Safe], hold: duration) -> void!Used;
fn fire(s: &mut OneShot[Armed -> Safe, on error -> Safe], for_: duration) -> void!Lapsed waits to its end;
fn disarm(s: &mut OneShot[_ -> Safe]);"""
reader.STATES["OneShot"] = ("Safe", "Armed")
reader.CLAIMS.append((r"pyro_\w+", ("OneShot", ""), "Safe"))
reader.GRAMMAR = reader.GRAMMAR.replace("file:      item* END", "file:      (item | mode)* END\nmode:      'mode' NAME 'entry'? '{' line* '}'\n"
                                        "line:      ('stops' | 'arms') '[' (NAME (',' NAME)*)? ']' ';' | !'}' !'stops' !'arms' ANY")
reader.FILE = reader.grammar(reader.GRAMMAR)
handles.SLUG.update(Q34716="fire_without_await", Q34717="one_shot_armed_outside_mode")
SAFE, ARMED = frozenset(["Safe"]), frozenset(["Armed"])


class Open(str):
    """`Armed`, and nobody has decided yet; clear: the events that were cleared since"""
    def __new__(cls, clear=()):
        x = super().__new__(cls, "Armed")
        x.clear = frozenset(clear)
        return x

    def __eq__(self, other):
        return isinstance(other, Open) and self.clear == other.clear

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self.clear)


def plain(states):
    return states and frozenset("Armed" if isinstance(q, Open) else q for q in states)


def undecided(states):
    return frozenset(Open() if q == "Armed" else q for q in plain(states))


class Reader(reader.Reader):
    def program(self, t):
        self.modes = [k for k in t.kids if k.rule == "mode"]
        return super().program(t)

    def value(self, t):
        e = super().value(t)
        if t.rule == "expr" and t.get("await"):
            w, x = e, reader.words(t.get("within").get("logic"))
            while w.kind != "wait":
                w = w.e
            x = self.find(x) or self.top.get(x)
            w.event = x if x and x.type == ("event", "") else None
        return e

    def operation(self, x, word, args, at):
        e = super().operation(x, word, args, at)
        return reader.Node("mark", at, parts=e.parts, event=x, word=word) if x.type == ("event", "") else e


BASE = handles.Walk


class Walk(BASE):
    def run(self):
        self.arms, self.out_of = {}, {}                              # {(function, its parameter): where it is armed}; {a channel: what it was before}
        for n in self.file.items:
            if n.kind == "shared":
                self.held(n.name)
        super().run()
        self.outside()
        return sorted((at, code, text) for (at, code), text in self.found.items())

    # ---- headers
    def held(self, p):
        if p.type and p.type[0] == "OneShot" and handles.wanted(p) != SAFE:
            self.say("Q20001", p.at, "a channel that comes `Armed` cannot stand here: write `OneShot[Safe]`")

    def heading(self, f):
        super().heading(f)
        for p in f.params:
            if (f.kind == "task" or f.handler) and not p.loan or p.how == "shared":
                self.held(p)

    # ---- the mark
    @staticmethod
    def promise(p, way, errors, came):
        s = BASE.promise(p, way, errors, came)
        return undecided(s) if p.type and p.type[0] == "OneShot" else s

    def back(self, x, are, want, at, way):
        super().back(x, plain(are), plain(want), at, way)

    def given(self, e):
        c = handles.core(e)
        got = super().given(e)
        if c.kind != "call":
            return got
        if c.g.kind != "op" and c.gives[0] == "OneShot":
            self.out_of[got[0][0]] = [self.thing[x] for p, x, _ in c.hands if x.kept and p.how == "own" and p.type == c.gives]
        return [g and (g[0], undecided(g[1])) for g in got]

    def step(self, s, st):
        if s.kind == "lock":
            self.out_of.update({x: [p] for x, p in zip(s.inner, s.shared)})
        return super().step(s, st)

    def before(self, t):
        """the parameters that the channel t can be"""
        return {y for x in self.out_of[t] for y in ([x] if x is t else self.before(x))} if t in self.out_of else {t}

    def marked(self, st, what):
        return {x: frozenset(what(q) if isinstance(q, Open) else q for q in s) for x, s in st.items()}

    def ways(self, e, st):
        if e.kind == "mark":
            for p in e.parts:
                st = self.runs(p, st)
            if st is None:
                return {}
            return {"ok": self.marked(st, lambda q: Open(q.clear | {e.event} if e.word == "clear" else q.clear - {e.event}))}
        if e.kind == "wait" and getattr(e, "event", None) and st is not None:
            st = self.marked(st, lambda q: "Armed" if e.event in q.clear else q)
        return super().ways(e, st)

    def asks(self, c, st):
        st, keep = dict(st), {}
        for p, x, _ in c.hands:
            if p.type and p.type[0] == "OneShot" and c.kind == "call" and "Safe" in handles.wanted(p) and p in self.arming(c.g):
                for y in self.before(self.thing.get(x, x)):
                    self.arms.setdefault((self.f, y), []).append(c.at)
            if p.type and p.type[0] == "OneShot" and x.kept:
                are = st.get(x, handles.GONE)
                if p.how != "&" and handles.wanted(p) == ARMED and any(isinstance(q, Open) for q in are):
                    self.say("Q34716", c.at, "`%s` is armed, and no event is awaited that was cleared behind its `arm`" % x.text)
                    are = frozenset(q for q in are if not isinstance(q, Open))
                keep[x], st[x] = are, plain(are)
        st = super().asks(c, st)
        if st is None:
            return None
        for p, x, _ in c.hands:
            if x in keep and p.how == "&":
                st[x] = frozenset(q for q in keep[x] if plain([q]) <= st[x])
        gets = {x for p, x, _ in getattr(c, "also", []) if p.type == ("event", "")}
        return self.marked(st, lambda q: Open(q.clear - gets))

    # ---- modes
    def arming(self, g):
        """the parameters that a call of g can arm: by its operations, or, without a body, by what its header says"""
        if g.body:
            return [p for f, p in self.arms if f is g]
        gives = g.gives and g.gives[0] == "OneShot" and "Armed" in (g.states or reader.STATES["OneShot"])
        return [p for p in g.params if p.type and p.type[0] == "OneShot" and p.how != "shared" and (gives if p.how == "own" else
                any(s is None or s != "same" and "Armed" in s for s in [p.post] * p.arrow + [s for _, s, _ in p.exits]))]

    def outside(self):
        names = lambda t, word: [k for n in t.all("line") if n.kids[0].rule == word for k in n.all("NAME")]
        modes = [(t.names()[0], bool(t.get("entry")), t) for t in self.file.modes]
        for name, entry, t in modes:
            for k in names(t, "arms") if entry else ():
                self.say("Q34717", k.at, "`%s` is the entry mode, and it arms nothing" % name)
        for n in self.file.items:
            for p, x, _ in n.hands if n.kind == "begin" else ():
                for at in self.arms.get((n.g, p), ()):
                    for name, entry, t in modes or [("the only mode", True, None)]:
                        here = t is None or n.g.name not in [k.text for k in names(t, "stops")]
                        if here and (entry or x.text not in [k.text for k in names(t, "arms")]):
                            self.say("Q34717", at, "`%s` arms `%s` and runs in `%s`, which does not name it in `arms`" % (n.g.name, x.text, name))


def operations():
    for line in HEADERS.split("\n"):
        f = Reader({}).header(reader.tree(line).kids[0].kids[0], "op")
        for p in f.params:
            p.text = p.text.rstrip("_")
        reader.OPS["OneShot", f.name] = f


operations()
handles.Walk, handles.read = Walk, lambda text: Reader(reader.OPS).program(reader.tree(text))
judge = handles.judge

if __name__ == "__main__":
    handles.__doc__ = __doc__
    handles.main()
