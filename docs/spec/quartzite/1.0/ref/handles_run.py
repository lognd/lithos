#!/usr/bin/env python3
"""A small machine that runs the programs which handles.py accepts, and says when one does harm. Python 3, standard library only.

usage: python3 -I handles_run.py <file.qz> [<seed> [<runs>]]
       python3 -I handles_run.py --check <vectors>                  the programs of the file that are accepted
       python3 -I handles_run.py --random <first> <last> [<runs>]   the random programs of handles_programs.py with these seeds: those
                                                                    that handles.py accepts, the program as a whole and each of its
                                                                    functions by itself (12 runs of each, if nothing is said). It stops
                                                                    after 100 seconds and says at which seed

It knows no rule of chapter 7. It has flash controllers with a lock bit, a store that works on one, channels that move memory by themselves, memory,
shared objects and limits; what a program cannot know (a condition, an error, when a limit strikes, who runs in between) is drawn by lot. Code is built
as chapter 7 says: a function is built once for each chain of calls that leads to it, and each place in it has the address of one piece
of hardware in it. Harm is:
  controller   the key is written to an open flash controller, or a page is erased or written on a locked one
  touched      the program or a second channel touches memory into which a channel writes, or changes memory that a channel reads
  read_only    a channel writes into memory that was lent for reading
  address      the code of a place is built for one piece of hardware, and another one arrives there
  not_there    the code uses a name that holds nothing
  run          a run, or the block of a `lock`, begins with a handle in a state that its header does not name
  promise      a function comes back and a handle is not in a state that the header promises
  left_over    a function comes back, or a run ends, and a channel still works on memory that somebody else has
"""
import os
import random
import sys
import time

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
from handles_read import STATES, Node, read      # noqa: E402


class Harm(Exception):
    def __init__(self, what, at):
        self.what, self.at = what, at


class Leaves(Exception):
    """return, break, continue: with the way and the value"""
    def __init__(self, word, way="ok", value=None):
        self.word, self.way, self.value = word, way, value


class Stopped(Exception):
    def __init__(self, limit):
        self.limit = limit


class Over(Exception):
    """a panic, or more steps than the run has"""


class Thing:
    """a piece of hardware or memory: state is `Locked`, .. of a controller, the transfer that a channel does, or None"""
    def __init__(self, kind, name, state=None, read_only=False):
        self.kind, self.name, self.state, self.read_only = kind, name, state, read_only


class Transfer:
    def __init__(self, channel, memory, writes):
        self.kind, self.channel, self.memory, self.writes, self.done = "Transfer", channel, memory, writes, False


class Cell:
    """a place in the memory of the program: what a name holds"""
    def __init__(self, v):
        self.v = v


class Machine:
    def __init__(self, file, rnd, steps=1500):
        self.file, self.r, self.steps = file, rnd, steps
        self.channels, self.limits, self.built, self.copy = [], [], {}, ()
        self.open, self.contexts, self.busy, self.count, self.board, self.here, self.statics = [], [], set(), 0, {}, (0, 0), {}

    # ---- hardware
    def new(self, kind, states=None, name=None, read_only=False):
        self.count += 1
        t = Thing(kind, name or "%s%d" % (kind, self.count), self.r.choice(sorted(states)) if states else None, read_only)
        if kind == "DmaChannel":
            self.channels.append(t)
        if kind == "Store":
            t.flash = self.new("Flash", ["Locked"])
        return t

    def works_on(self, m, writes=True):
        """whether a channel works on m so that a write into m, or only a read of it, does harm"""
        return any(c.state and c.state.memory is m and (writes or c.state.writes) for c in self.channels)

    def touch(self, m, at, writes=False):
        if m.kind == "memory" and self.works_on(m, writes):
            raise Harm("touched", at)

    def at_place(self, node, thing, which=None):
        """the address that is built into the code of this place, for each piece of hardware in it"""
        if isinstance(thing, Transfer):
            thing = thing.channel
        if isinstance(thing, Thing) and thing.kind != "memory" and self.built.setdefault((self.copy, id(node), which), thing) is not thing:
            raise Harm("address", node.at)

    @staticmethod
    def state(v):
        return ("Done" if v.done else "Running") if isinstance(v, Transfer) else v.state if v.kind in ("Flash", "Pin") else None

    def wait(self):
        """a limit may strike here, and others may run, for who waits gives the processor away, also in a lock"""
        for thing, states in self.open:                              # and they may take what is open here
            if states and thing.state not in states:
                raise Harm("run", self.here)
        self.others(0.3, True)
        k = max([k for k, x in enumerate(self.limits) if x == "wall"], default=-1)
        if self.limits[k + 1:] and self.r.random() < 0.3:
            raise Stopped(self.r.choice(self.limits[k + 1:]))

    def others(self, chance, waits=False):
        """another context gets the processor and runs once; not while a lock is open that it could want"""
        if (waits or not self.open) and self.contexts and self.r.random() < chance:
            free = [c for c in self.contexts if id(c) not in self.busy]
            if free:
                self.context(self.r.choice(free))

    def context(self, c):
        """one run of a task or a handler"""
        g, cells, name = c
        self.busy.add(id(c))
        keep = self.limits, self.copy, self.open
        self.limits, self.copy, self.open = [], (name,), []
        for p in g.params:
            if p.kept and p.type[0] != "memory" and cells[p].v:
                self.at_place(p, cells[p].v)
                if STATES.get(p.type[0]) and self.state(cells[p].v) not in wanted(p):
                    raise Harm("run", p.at)
        try:
            self.block(g.body, dict(cells))
        except Leaves:
            pass
        for (who, x), m in self.statics.items():                     # the next run finds its memory as if nobody worked on it
            if who == name and self.works_on(m):
                raise Harm("left_over", g.at)
        self.limits, self.copy, self.open = keep
        self.busy.discard(id(c))

    # ---- calls
    def call(self, c, env):
        """(the way out, what comes out)"""
        for p in c.parts:
            self.value(p, env)
        self.here = c.at
        g, at = c.g, c.at
        got = []
        for p, x, _ in c.hands:
            if p.how == "shared":
                got.append(env[x])
                continue
            if x.how == "array":                                     # memory of the body itself
                env.setdefault(x, Cell(self.new("memory")))
            v = env[x].v if isinstance(env.get(x), Cell) else env[x]
            if v is None:
                raise Harm("not_there", at)
            got.append(v)
        for (p, x, _), v in zip(c.hands, got):                       # an element is lent: the function reads it, or writes it
            if p.kept and p.type == ("memory", "") and not p.taken:
                self.touch(v, at, p.how == "&mut")
                if p.how == "&mut" and v.read_only:
                    raise Harm("read_only", at)
        if g.kind == "op":
            return self.operation(c, env, got)
        mine = {p: v for (p, _, _), v in zip(c.hands, got)}
        for (p, x, _), v in zip(c.hands, got):
            if p.kept and STATES.get(p.type[0]) and self.state(v) not in wanted(p):
                raise Harm("promise", at)
        before = {p: self.state(v) for p, v in mine.items() if p.kept and p.type[0] != "memory"}
        cells = {}
        for (p, x, _), v in zip(c.hands, got):
            cells[p] = v if p.how == "shared" else Cell(v) if p.how == "own" or p.type[0] == "memory" or not isinstance(env.get(x), Cell) else env[x]
            if p.how == "own" and isinstance(env.get(x), Cell):
                env[x].v = None
        for p in g.params:
            cells.setdefault(p, Cell(None))
        way, value = self.bodiless(c, cells) if not g.body else (None, None)
        if g.body:
            keep, self.copy = self.copy, self.copy + (id(c),)
            stopped = None
            try:
                self.block(g.body, cells)
                way = "ok"
            except Leaves as e:
                way, value = e.way, e.value
            except Stopped as e:
                way, stopped = "cancelled", e
            self.copy = keep
            self.promised(g, cells, before, way, at)
            if g.gives and isinstance(value, Thing) and STATES.get(g.gives[0]) and value.state not in (g.states or STATES[g.gives[0]]):
                raise Harm("promise", at)
            for (p, x, _), v in zip(c.hands, got):
                if p.kept and p.type[0] == "memory" and self.works_on(v):
                    raise Harm("left_over", at)
            if stopped:
                raise stopped
        return way, value

    def promised(self, g, cells, before, way, at):
        for p in g.params:
            if p.kept and p.how == "&mut" and p.type[0] != "memory":
                v = cells[p].v
                if v is None:
                    raise Harm("not_there", at)
                want = promise(p, way, g.errors, before[p])
                if want is not None and self.state(v) not in want:
                    raise Harm("promise", at)

    def bodiless(self, c, cells):
        """a function whose body is somewhere else does what its header says, one way or the other"""
        g, at = c.g, c.at
        value = None
        for p in g.params:
            if p.how == "shared" and STATES.get(p.type and p.type[0]):
                self.locked(cells[p], p, at)
                cells[p][0].state = self.r.choice(sorted(wanted(p)))
                if cells[p][0].state not in cells[p][1]:
                    raise Harm("promise", at)
            elif p.kept and p.type[0] == "memory":
                self.touch(cells[p].v, at, p.how == "&mut")
            elif p.kept and p.type[0] != "memory":
                self.at_place(c, cells[p].v, p)
        ways = ["ok"] * (not g.never) + g.errors + ["none"] * g.none
        stopped = None
        if g.waits == "stop":
            try:
                self.wait()
            except Stopped as e:
                stopped = e
        elif g.waits:
            self.others(0.3)
        if not ways:
            raise Over()
        way = "cancelled" if stopped else self.r.choice(ways)
        for p in g.params:
            if p.kept and p.how == "&mut" and p.type[0] in ("Flash", "Pin", "Transfer"):
                v = cells[p].v
                want = promise(p, way, g.errors, self.state(v))
                self.put(v, self.r.choice(sorted(want if want is not None else STATES[p.type[0]])))
            if p.kept and p.how == "own" and g.gives and g.gives[0] == p.type[0]:
                value = cells[p].v
                self.put(value, self.r.choice(sorted(g.states or STATES.get(p.type[0]) or [""])))
        if stopped:
            raise stopped
        return way, value

    def put(self, v, state):
        if isinstance(v, Transfer):
            v.done = state == "Done"
            v.channel.state = None if v.done else v
        elif v.kind != "DmaChannel":
            v.state = state

    def locked(self, shared, p, at):
        """a lock is taken: meanwhile others may have had the object, in its states"""
        thing, states = shared
        if any(thing is x for x, _ in self.open):
            pass                                                     # it is open here already: it is as this body left it
        elif self.r.random() < 0.5 and STATES.get(thing.kind):
            thing.state = self.r.choice(sorted(states))
        if STATES.get(thing.kind) and thing.state not in wanted(p):
            raise Harm("run", at)

    def operation(self, c, env, got):
        op, at = c.g.name, c.at
        if not c.hands:                                              # a shared object of data, or a queue
            return ("none" if c.g.none and self.r.random() < 0.4 else "ok"), None
        v, cell = got[0], env[c.hands[0][1]]
        self.at_place(c, v)
        if v.kind == "Flash":
            if op == "lock":
                v.state = "Locked"
                return "ok", None
            if v.state != ("Locked" if op == "unlock" else "Unlocked"):
                raise Harm("controller", at)
            if op == "unlock":
                v.state = "Unlocked"
                return "ok", None
            self.others(0.3)                                         # it waits, and no limit stops it
            return ("ok" if self.r.random() < 0.7 else self.r.choice(["Protected", "Failed"])), None
        if v.kind == "Store":                                        # `save` opens the controller of the flash, writes, and closes it again
            if op == "save" and v.flash.state != "Locked":
                raise Harm("controller", at)
            return ("ok" if self.r.random() < 0.7 else "Failed" if op == "save" else "none"), None
        if op == "start":
            for p in c.parts:                                        # the request of the port is set where the channel is, once for this place
                if p.kind == "use" and p.name.type[0] == "Usart":
                    self.at_place(c, env[p.name].v, "port")
            to, m = c.hands[1][0].how == "&mut", got[1]
            if v.state or self.works_on(m, to):
                raise Harm("touched", at)
            if to and m.read_only:
                raise Harm("read_only", at)
            t = Transfer(v, m, to)
            v.state = t
            cell.v = None
            if isinstance(env.get(c.hands[1][1]), Cell):
                env[c.hands[1][1]].v = None
            return "ok", t
        if op == "wait":
            if v.done:
                raise Harm("controller", at)
            self.wait()
            if self.r.random() < 0.25:
                return "Bus", None
            v.done, v.channel.state = True, None
            return "ok", None
        if op in ("finish", "cancel"):
            if op == "finish" and not v.done:
                raise Harm("controller", at)
            if op == "cancel":
                self.others(0.1)
            if v.channel.state is v:
                v.channel.state = None
            cell.v = None
            return "ok", [v.channel, v.memory, None]
        if op == "split":
            cell.v = None
            return "ok", [self.new("Usart", name=v.name + ".tx"), self.new("Usart", name=v.name + ".rx")]
        if op == "print":
            self.wait()
        return "ok", None

    # ---- values: (way out, what comes out)
    def value(self, e, env):
        self.steps -= 1
        if self.steps < 0:
            raise Over()
        if e.kind in ("data", "copy", "wait", "panic", "claim"):
            for p in e.parts:
                self.value(p, env)
            if e.kind == "wait":
                self.here = e.at
                self.wait()
            if e.kind == "panic":
                raise Over()
            if e.kind == "claim":
                return "ok", self.claimed_as(e)
            return "ok", None
        if e.kind == "kept":
            return env[e.name].v, None
        if e.kind == "use":
            v = env[e.name].v
            if v is None:
                raise Harm("not_there", e.at)
            self.touch(v, e.at, e.writes)
            if e.writes and v.read_only:
                raise Harm("read_only", e.at)
            return "ok", None
        if e.kind == "either":
            self.value(e.a, env)
            if self.r.random() < 0.5:
                self.value(e.b, env)
            return "ok", None
        if e.kind == "choice":
            self.value(e.c, env)
            self.behind(self.r.choice([e.a, e.b]), env)
            return "ok", None
        if e.kind == "limit":
            me = object()
            self.limits.append(me)
            depth = len(self.limits)
            try:
                return self.value(e.e, env)
            except Stopped as x:
                if x.limit is not me:
                    raise
                return "Timeout", None
            finally:
                del self.limits[depth - 1:]
        if e.kind == "try":
            way, v = self.value(e.e, env)
            if way != "ok":
                raise Leaves("return", way)
            return way, v
        if e.kind == "handled":
            way, v = self.value(e.e, env)
            if way != "ok":
                self.behind(e.by, env)
            return "ok", v
        if e.kind == "match":
            way, _ = self.value(e.e, env)
            arms = [by for who, by in e.arms if way in who or "_" in who or "error" in who and way not in ("ok", "none")]
            self.behind(arms[0] if e.outcome else self.r.choice(e.arms)[1], env)
            return "ok", None
        if e.kind == "name":
            v = env[e.name].v
            if v is None:
                raise Harm("not_there", e.at)
            env[e.name].v = None
            return "ok", v
        assert e.kind == "call", e.kind
        return self.call(e, env)

    def behind(self, by, env):
        if by.kind == "block":
            self.block(by, env)
        elif by.kind in ("return", "break", "continue"):
            self.step(by, env, [])
        else:
            self.value(by, env)

    # ---- statements
    def block(self, b, env):
        clean = []
        try:
            for s in b.body:
                self.others(0.02)
                self.step(s, env, clean)
        except (Leaves, Stopped) as e:
            error = isinstance(e, Stopped) or e.word == "return" and e.way not in ("ok", "none")
            self.cleanups(clean, env, error)
            raise
        self.cleanups(clean, env, False)

    def cleanups(self, clean, env, error):
        for always, body in reversed(clean):
            if always or error:
                self.limits.append("wall")
                depth = len(self.limits)
                try:
                    self.block(body, env)
                finally:
                    del self.limits[depth - 1:]

    def step(self, s, env, clean):
        self.steps -= 1
        if self.steps < 0:
            raise Over()
        if s.kind == "do":
            self.value(s.e, env)
        elif s.kind == "let":
            way, v = self.value(s.e, env)
            if s.targets[0][0] is not None and s.targets[0][0].ways:
                env[s.targets[0][0]] = Cell(way)
            for (x, _), y in zip(s.targets, v if isinstance(v, list) else [v]):
                if x is not None and x.kept:
                    if x in env and x.how != "own" and x.type[0] != "memory":
                        env[x].v = y                                 # the place behind the `&mut`
                    elif x in env:
                        env[x].v = y
                    else:
                        env[x] = Cell(y)
        elif s.kind == "return":
            if s.e is None:
                raise Leaves("return", s.way)
            way, v = self.value(s.e, env)
            raise Leaves("return", way, v)
        elif s.kind in ("break", "continue"):
            raise Leaves(s.kind)
        elif s.kind == "cleanup":
            clean.append((s.always, s.body))
        elif s.kind == "if":
            self.value(s.c, env)
            if self.r.random() < 0.5:
                self.block(s.a, env)
            elif s.b:
                self.block(s.b, env)
        elif s.kind == "static":
            if s.name.lasting:                                       # one piece of memory for all runs of this context
                env[s.name] = Cell(self.statics.setdefault((self.copy[0], s.name), self.new("memory")))
        elif s.kind == "loop":
            self.loop(s, env)
        elif s.kind == "within":
            me = object()
            self.limits.append(me)
            depth, struck = len(self.limits), False
            try:
                self.block(s.body, env)
            except Stopped as x:
                if x.limit is not me:
                    raise
                struck = True
            finally:
                del self.limits[depth - 1:]
            if struck and s.late:
                self.block(s.late, env)
        else:
            assert s.kind == "lock"
            self.lock(s, env)

    def loop(self, s, env):
        if s.once:
            self.value(s.once, env)
        n = self.r.randint(0, 5)
        for k in range(1000):
            if s.c:
                self.value(s.c, env)
            if s.ends and k >= n:
                return
            if s.bound and k >= 3:
                return self.block(s.arm, env)
            self.others(0.02)
            try:
                self.block(s.body, env)
            except Leaves as e:
                if e.word == "break":
                    return
                if e.word != "continue":
                    raise

    def lock(self, s, env):
        keep = self.open
        for x, p in zip(s.inner, s.shared):
            thing = env[p][0]
            if STATES.get(thing.kind):
                self.locked(env[p], p, s.at)
            env[x] = Cell(thing) if x.kept else thing
        self.open = self.open + [env[p] for p in s.shared]
        ended = [x for x in s.inner if x.kept]
        try:
            self.block(s.body, env)
        except (Leaves, Stopped):
            self.unlocked(ended, s, env)
            self.open = keep
            raise
        self.unlocked(ended, s, env)
        self.open = keep

    def unlocked(self, names, s, env):
        """what is shared is there again, in one of its states"""
        for x, p in zip(s.inner, s.shared):
            if x in names:
                if env[x].v is None:
                    raise Harm("not_there", s.at)
                if self.state(env[x].v) not in env[p][1]:
                    raise Harm("promise", s.at)

    # ---- where it begins
    def main(self):
        """the program as its top level says: claims, then runs of its tasks and handlers in any order"""
        top = {}
        for n in self.file.items:
            if n.kind == "let":
                self.claimed(n, top)
            elif n.kind == "shared":
                top[n.name] = (self.claimed_as(n.e), wanted(n.name) if n.name.type else ())
            elif n.kind == "begin":
                cells = {}
                for p in n.g.params:
                    cells[p] = Cell(None)
                for p, x, _ in n.hands:
                    if x.how == "shared":
                        cells[p] = top.setdefault(x, (self.new("data"), ()))
                    else:
                        v = top[x].v
                        if v is None:
                            raise Harm("not_there", n.at)
                        cells[p] = Cell(v)
                for p in n.g.params:
                    if p.type == ("Pin", ""):
                        cells[p] = Cell(self.new("Pin", ["Output"]))
                if n.g.body:
                    self.contexts.append((n.g, cells, len(self.contexts)))
        for _ in range(self.r.randint(1, 6)):
            self.others(1)

    def claimed_as(self, e):
        """what a claim gives: the piece of hardware of this path, in the state that the table names; it is there once"""
        split = isinstance(e.gives, list)
        if e.path not in self.board:
            self.board[e.path] = [self.new("Usart"), self.new("Usart")] if split else self.new(e.gives[0], [e.state] if e.state else None)
        v = self.board[e.path]
        if e.path == "store":                                        # it lies in the flash of the board
            v.flash = self.board.setdefault("flash", v.flash)
        if isinstance(v, list) != split or e.state and v.state != e.state or not split and isinstance(v.state, Transfer):
            raise Harm("run", e.at)
        return v

    def claimed(self, n, env):
        if n.e.kind == "claim":
            v = self.claimed_as(n.e)
            v = v if isinstance(v, list) else [v]
        else:
            _, v = self.value(n.e, env)
            v = v if isinstance(v, list) else [v]
        for (x, _), y in zip(n.targets, v):
            if x is not None and x.kept:
                env[x] = Cell(y)

    def one(self, f):
        """one function by itself, called a few times by somebody who has everything, a `pub` one perhaps under a limit. The caller has code
        that is built for what it lends: behind each call that has to fit still, and behind the last one it ends the transfers that it lent
        and uses the memory"""
        cells, env, hands = {}, {}, []
        at = f.at
        for p in f.params:
            if p.type is None or p.type[0] == "event":
                if p.how == "shared":
                    env[p] = (self.new("data"), ())
                    hands.append((p, p, at))
                continue
            kind = p.type[0]
            if p.how == "shared":
                env[p] = (self.new(kind, wanted(p) if STATES.get(kind) else None), wanted(p) if STATES.get(kind) else ())
            elif p.how == "array":
                continue
            elif kind == "Transfer":
                t = Transfer(self.new("DmaChannel"), self.new("memory", read_only=not p.type[1].startswith("&mut")), p.type[1].startswith("&mut"))
                self.put(t, self.r.choice(sorted(wanted(p))))
                env[p] = Cell(t)
            else:
                env[p] = Cell(self.new(kind, wanted(p) if STATES.get(kind) else None, read_only=p.type[1].startswith("&[")))
            hands.append((p, p, at))
        c = Node("call", at, g=f, hands=hands, parts=[])
        if f.kind == "task" or f.inside or f.started:
            context = (f, env, 0)
            for _ in range(self.r.randint(1, 3)):
                self.context(context)
            return
        held = [p for p, _, _ in hands if p.kept and p.type[0] != "memory"]
        lent = [(p, env[p].v.memory if p.type[0] == "Transfer" else env[p].v) for p, _, _ in hands if p.kept and p.type[0] in ("Transfer", "memory")]
        for _ in range(self.r.randint(1, 3)):
            if f.pub and self.r.random() < 0.6:
                self.limits.append(object())
            for p in held:
                self.at_place(p, env[p].v)
            try:
                self.call(c, env)
            except Stopped:
                pass
            self.limits = []
            for p in held:
                if p.how != "own":
                    if env[p].v is None:
                        raise Harm("not_there", at)
                    self.at_place(p, env[p].v)
            if any(p.kept and (p.how == "own" or STATES.get(p.type[0]) and self.state(env[p].v) not in wanted(p)) for p, _, _ in hands):
                break                                                # it cannot be called again as it is
        for p, m in lent:
            if p.type[0] == "Transfer":
                env[p].v.channel.state = None
            self.touch(m, at, True)


def wanted(p):
    return set(p.pre or STATES.get(p.type[0]) or [None])


def promise(p, way, errors, came):
    """what the header says: a set of states, or None for no promise"""
    if not p.arrow:
        return {came} if p.pre is None or len(p.pre) > 1 else p.pre
    s = p.post
    if way != "ok":
        said = [x for who, x, _ in p.exits if way in who] or [x for who, x, _ in p.exits if "error" in who and way in errors] or [None]
        s = said[0]
    return {came} if s == "same" else s


def harm(file, seed, runs=20):
    """{(what, place): how often} over runs of the whole program and of each of its functions; file has been through handles.py"""
    out, rnd = {}, random.Random(seed)
    for k in range(runs):
        for f in [None] + [f for f in file.fns.values() if f.body]:
            m = Machine(file, rnd)
            try:
                m.main() if f is None else m.one(f)
            except Harm as h:
                out[h.what, h.at] = out.get((h.what, h.at), 0) + 1
            except Over:
                pass
    return out


def main():
    from handles import Walk
    a = [int(x) if x.isdigit() else x for x in sys.argv[1:]]
    if not a or a[0] == "--random" and len(a) < 3 or a[0] == "--check" and len(a) < 2:
        sys.exit(__doc__)
    if a[0] == "--check":
        from handles import vectors
        programs = [(n, text) for n, _, text, want in vectors(open(a[1], encoding="utf-8").read()) if not want]
        bad = [(n, sorted(found, key=str)) for n, found in ((n, harm(read(text), n, 60)) for n, text in programs) if found]
        print("%d accepted programs; harm in %d%s" % (len(programs), len(bad), "".join("\nprogram %d: %s" % x for x in bad)))
        sys.exit(1 if bad else 0)
    if a[0] != "--random":
        file = read(open(a[0], encoding="utf-8").read())
        print("refused" if Walk(file).run() else "accepted")
        found = harm(file, *(a[1:] + [1, 200][len(a) - 1:]))
        for (what, at), n in sorted(found.items(), key=str):
            print("%s at %d:%d, %d times" % ((what,) + at + (n,)))
        sys.exit(1 if found else 0)
    import handles_programs
    from handles_read import Found, NotRead
    n = bodies = bad = 0
    end, last = time.time() + 100, a[2]
    for seed in range(a[1], a[2]):
        if time.time() > end:
            last = seed
            break
        try:
            file = read(handles_programs.program(seed))
            if Walk(file).run():
                continue
        except (Found, NotRead):
            continue
        n, bodies = n + 1, bodies + sum(bool(f.body) for f in file.fns.values())
        found = harm(file, seed, *(a[3:] or [12]))
        if found:
            bad += 1
            print("seed %d: %s" % (seed, sorted(found, key=str)))
    print("%d programs, up to seed %d: %d accepted, with %d bodies; harm in %d" % (last - a[1], last, n, bodies, bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
