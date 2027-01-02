#!/usr/bin/env python3
"""Second program for chapter 11. It turns each body into a graph of steps and answers by walks over graphs, without the rules of waits.py.
  waits_walk (C)    goes through every order of the steps of all contexts: can each wait still be answered? was a signal lost?
  shared_walk (C)   does the same with what is in the shared objects and in the copies of them: which store buries a change?
  this file         looks at the graphs for what the text alone decides, such as a wait in a lock or a round without a wait, and lets a clock run
                    through one release with every length of every wait, to find the longest.
Then all is compared with waits.py.

usage: python3 -I waits_walk.py random <seed> <programs> [seconds]     random programs
       python3 -I waits_walk.py all <first> [seconds]                  every program of two contexts with short bodies of signals and waits
       python3 -I waits_walk.py stores <first> [seconds]               every short body that reads and stores one object, with real contents
       python3 -I waits_walk.py file <file>                            the programs of a file
After so many seconds it stops and says with which program it has to go on. `WAITS`: another file than waits.py beside this one.
The binaries: gcc -O2 -o waits_walk waits_walk.c, gcc -O2 -o shared_walk shared_walk.c, beside this file or in the directory $WALKS.
"""
import collections
import importlib.util
import itertools
import os
import random
import subprocess
import sys
import time
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
NEVER = 10 ** 9
WAITS = ("START", "SIGNAL", "CLEAR", "STORE", "ONCE", "WAIT", "CHIP", "ROUND")            # the steps that waits_walk.c knows
VALUES = ("START", "READ", "LET", "WRITE", "TAKE", "WAIT", "LOCK")                # .. and shared_walk.c, in its order; the others are left out there
Env = collections.namedtuple("Env", "place locks around first loops")            # around: the limits (place, time) around a step; those from `first` on can stop it
sys.dont_write_bytecode = True
sys.setrecursionlimit(20000)


def load(path):
    spec = importlib.util.spec_from_file_location("waits_under_test", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def lasts(p, n):
    """how long a limit of n can last. The runtime counts ticks, and the wait begins anywhere between two of them: it takes the fewest that are not too
    short when the first one is nearly over and the clock is at its fastest. All of them last longest when the wait begins behind a tick of the slowest"""
    low, high = p.tick or (100, 100)
    ticks = 1
    while (ticks - 1) * Fraction(100, high) < n:
        ticks += 1
    return ticks if p.tick is None else ticks * Fraction(100, low)


class Step:
    """after: where it goes on; over: where its own limit leads; stops: where each limit around leads, the outermost first; late: those of these ways
    that can be the first; bound: its longest time by itself"""
    def __init__(self, kind, env, place, names=(), after=(), stops=(), over=(), bound=None, **more):
        self.kind, self.env, self.place, self.names, self.after = kind, env, place, tuple(names), list(after)
        self.stops, self.over, self.bound = list(stops), list(over), bound
        times = [time for _, time in env.around[env.first:]]                      # of those that are over at one tick the outer one counts
        self.late = [t for k, t in enumerate(self.stops) if all(times[k] < n for n in times[:k])] + [t for t in self.over if all(bound < n for n in times)]
        self.whole = self.memory = False
        self.own = self.more = self.name = None
        self.__dict__.update(more)

    def next(self):
        return self.after + self.late


class Graph:
    """the steps of one context, or of a cleanup alone (`body`); `plain`: each round of a loop with a bound is written out"""
    def __init__(self, p, context, body=None, plain=False):
        self.p, self.v, self.context, self.plain = p, [], context, plain
        self.name, self.kind, self.event, whole = context
        env = Env(self.name + ".", frozenset(), (), 0, ())
        self.add("START", env, self.name, (self.event,) if self.event else ())
        ends = {"end": 0, "leave": 0, "fail": 0, "break": None, "stops": []}
        self.v[0].after.append(self.block(whole if body is None else body, ends, env, self.kind == "background"))
        self.seen = sorted(ahead(0, lambda k: self.v[k].next()))

    def add(self, *a, **k):
        self.v.append(Step(*a, **k))
        return len(self.v) - 1

    def block(self, statements, K, env, top=False):
        defers, made = [s for s in statements if s.op in ("defer", "errdefer")], {0: K}

        def exits(m):
            """where the ways out lead when m cleanups have been set: through the m-th, then through those before it"""
            if m not in made:
                before, s = exits(m - 1), defers[m - 1]

                def run(to, way):
                    if to is None or (s.op == "errdefer" and way not in ("fail", "stops")):
                        return to
                    inside = env._replace(first=len(env.around))                 # the limits around do not reach in
                    nowhere = {"leave": None, "fail": None, "break": None, "stops": [None] * len(env.around)}
                    entry = self.block(s.parts[0], dict(nowhere, end=to), inside)
                    return self.add("CLEAN", env, env.place + str(s.no), after=[entry], more=s.parts[0], own=to)
                made[m] = dict({w: run(before[w], w) for w in ("end", "leave", "fail", "break")}, stops=[run(t, "stops") for t in before["stops"]])
            return made[m]
        m = len(defers)
        now = exits(m)["end"]
        for s in reversed(statements):
            if s.op in ("defer", "errdefer"):
                m -= 1
            else:
                now = self.statement(s, dict(exits(m), end=now), env, top)
        return now

    def statement(self, s, K, env, top):
        p, at, end, stops = self.p, env.place + str(s.no), K["end"], [t for t in K["stops"] if t is not None]
        passed, own = K["fail"] if s.tried else end, None if s.number is None else lasts(p, s.number)
        if s.op == "await":
            return self.add("WAIT", env, at, s.names, [end], stops, [passed] if s.number is not None else [], own)
        if s.op == "sleep":
            return self.add("OP", env, at, (), [end], stops, bound=own)
        if s.op == "do":
            chip, marks = p.time[s.names[0]], p.marks[s.names[0]]
            whole = "whole" in marks
            if "bus" in marks:                                                   # the driver moves the bytes: no wait, and nothing ends it
                return self.add("WORK", env, at, (), [end], name=s.names[1] if s.names[1:] else None)
            over = s.number is not None and not whole and (chip is None or s.number < chip)
            bound = min([n for n in (chip, None if whole else own) if n is not None], default=None)
            return self.add("OP", env, at, (), [end], [] if whole else stops, [passed] if over else [], bound, whole=whole, memory="memory" in marks, own=s.number, name=s.names[1] if s.names[1:] else None)
        if s.op in ("leave", "fail", "break"):
            return K[s.op]
        if s.op in ("signal", "clear", "push"):
            return self.add(s.op.upper(), env, at, s.names, [end])
        if s.op == "pop":
            return self.add("POP", env, at, ("room " + s.names[0],), [end], name=s.names[1] if s.names[1:] else None)
        if s.op in ("read", "let", "write"):                                     # more: the names of which a value is computed
            return self.add(s.op.upper(), env, at, () if s.op == "let" else s.names[:1], [end], name=(s.names + [None, None])[s.op == "read"], more=s.names[1:])
        if s.op == "if":
            return self.add("IF", env, at, after=[self.block(b, K, env) for b in s.parts] + [end] * (len(s.parts) < 2))
        if s.op == "lock":
            return self.add("LOCK", env, at, s.names, [self.block(s.parts[0], K, env._replace(locks=env.locks | set(s.names)))])
        if s.op in ("within", "call"):
            inside, body, ways = env, s.parts[0] if s.op == "within" else p.fns[s.names[0]][3], dict(K)
            if s.number is not None:
                inside, ways["stops"] = env._replace(around=env.around + ((at, own),)), K["stops"] + [passed]
            if s.op == "call":
                inside = inside._replace(place="%s/%s." % (at, s.names[0]))
                ways.update({"leave": end, "fail": passed, "break": None})
            return self.add("IN", env, at, after=[self.block(body, ways, inside)], more=s.number)
        if self.plain and s.number is not None:
            to = end
            for _ in range(s.number):
                to = self.block(s.parts[0], dict(K, end=to, **{"break": end}), env)
                to = to if s.op == "for" else self.add("IF", env, at, after=[to, end])
            return to
        inside = env._replace(loops=env.loops + ((s.number, s.op == "for"),))
        head = self.add("HEAD", inside, at, more=s.number is None and not top)       # more: it needs a bound
        back = self.add("BACK", inside, at, after=[head])
        body = self.block(s.parts[0], dict(K, end=back, **{"break": end}), inside)
        self.v[head].after = [body] + ([] if s.number is None else [end])
        return self.add("LOOP", env, at, after=[body if s.op == "for" else head])       # `for`: the first round comes in any case

    def turns(self, k, rounds):
        """the ways on from a step of a loop, with the rounds that are done of each loop around"""
        v = self.v[k]
        if v.kind == "LOOP":
            return [(v.after[0], rounds + (0,))]
        n, exactly = v.env.loops[-1]
        if v.kind == "BACK":
            return [(v.after[0], rounds[:-1] + (rounds[-1] + 1,))]
        return [(t, rounds) for t in (v.after[:1] if exactly else v.after) if rounds[-1] < n] or [(v.after[1], rounds)]

    def longest(self):
        """(longest time in waits, most waits outside of transactions, longest time in transactions) of one release: every way and every length
        of every wait. A state is a step, what is left of each limit around it (-1: it has passed), and the rounds of each loop around it.
        `taken`: the ways by a limit that some run goes"""
        memo, self.taken = {}, set()

        def run(k, left, rounds):
            v = self.v[k]
            if k == 0:
                return 0, 0, 0
            left, rounds = left[:len(v.env.around)], rounds[:len(v.env.loops)]
            key = (k, left, rounds)
            if key in memo:
                return memo[key]
            best = [(0, 0, 0)]

            def go(t, time=0, count=0):
                a = run(t, tuple(max(-1, n - time) for n in left), rounds)
                best.append((a[0] + time, a[1] + count * (not v.memory), a[2] + time * v.memory))

            def by_limit(t, time):
                self.taken.add((k, t))
                go(t, time, 1)
            if v.kind in ("WAIT", "OP"):
                mine = () if v.whole else left[v.env.first:]                      # what is left of the limits that can stop it, the outermost first
                gone = [t for t, n in zip(v.stops, mine) if n < 0]
                least = min(mine, default=None)
                if gone:                                                         # a limit has passed: nothing new begins, but a signal that is there counts
                    go(gone[0])
                    if v.kind == "WAIT":
                        go(v.after[0])
                elif v.bound is None and least is None:
                    return NEVER, 0, 0
                else:
                    longest = v.bound if least is None else least if v.bound is None else min(least, v.bound)
                    for time in range(longest + 1) if isinstance(longest, int) else (0, longest):
                        go(v.after[0], time, 1)
                    if v.over and (least is None or v.bound < least):
                        by_limit(v.over[0], v.bound)
                    if least is not None and (v.bound is None or v.bound >= least):
                        by_limit(v.stops[mine.index(least)], least)              # the outermost of those that are over now
            elif v.kind == "IN":
                best.append(run(v.after[0], left + ((lasts(self.p, v.more),) if v.more is not None else ()), rounds))
            elif v.kind == "HEAD" and v.env.loops[-1][0] is None:
                return NEVER, 0, 0
            elif v.kind in ("LOOP", "HEAD", "BACK"):
                best += [run(t, left, n) for t, n in self.turns(k, rounds)]
            else:
                for t in v.after:
                    go(t)
            memo[key] = tuple(max(b[i] for b in best) for i in range(3))
            return memo[key]
        return run(self.v[0].after[0], (), ())


def limited(p, statements):
    """is there a limit around a block in it? For how long such a block lasts the page gives a bound, and the clock can come out below it"""
    return any((s.op in ("within", "call") and s.number is not None) or (s.op == "call" and limited(p, p.fns[s.names[0]][3])) or any(limited(p, b) for b in s.parts) for s in statements)


def work(g, k, cleanups):
    """the longest time of the work that the limit at step k cannot stop, on any way through its block: whole operations and cleanups; and whether the
    page may count more, for a cleanup has a limit in it"""
    depth, memo, more_than = len(g.v[k].env.around), {}, set()

    def run(k, rounds):
        v = g.v[k]
        if k == 0 or len(v.env.around) <= depth:                                 # outside of the block
            return 0
        rounds = rounds[:len(v.env.loops)]
        if (k, rounds) not in memo:
            memo[k, rounds] = 0                                                  # a loop without a bound: another finding
            more, ways = v.bound if v.whole else 0, [(t, rounds) for t in v.next()]
            if v.kind == "CLEAN":
                more, ways = cleanup(g.p, v, cleanups), [(v.own, rounds)] if v.own is not None else []
                more_than.update([True] * limited(g.p, v.more))
            elif v.kind in ("LOOP", "BACK", "HEAD") and (v.kind == "LOOP" or v.env.loops[-1][0] is not None):
                ways = g.turns(k, rounds)
            memo[k, rounds] = more + max([run(*w) for w in ways], default=0)
        return memo[k, rounds]
    return run(g.v[k].after[0], (0,) * len(g.v[k].env.loops)), bool(more_than)


def cleanup(p, v, memo):
    """how long this cleanup can last, by itself"""
    if id(v.more) not in memo:
        memo[id(v.more)] = Graph(p, ("c", "every", None, None), v.more).longest()[0]
    return memo[id(v.more)]


def ahead(start, follows):
    seen, todo = {start}, [start]
    while todo:
        for t in follows(todo.pop()):
            if t not in seen:
                seen.add(t)
                todo.append(t)
    return seen


def circle(g, nodes):
    """is there a circle among these steps? takes away what nothing leads to, until nothing changes. A loop with a bound ends"""
    def ways(k):
        v = g.v[k]
        return g.v[v.after[0]].after[1:] if v.kind == "BACK" and v.env.loops[-1][0] is not None else v.next()
    into = collections.Counter(t for k in nodes for t in ways(k) if t in nodes)
    todo, left = [k for k in nodes if not into[k]], len(nodes)
    while todo:
        k = todo.pop()
        left -= 1
        for t in ways(k):
            if t in nodes:
                into[t] -= 1
                if not into[t]:
                    todo.append(t)
    return left > 0


def truth(p, graphs):
    """what the text alone decides, one set of places for each code"""
    T = collections.defaultdict(set)
    for g in graphs:
        cleanups = {}
        for k in g.seen:
            v = g.v[k]
            if v.kind in ("WAIT", "OP", "WORK"):
                if g.kind == "handler":
                    T["Q34001"].add(v.place)
                elif v.env.locks:
                    T["Q34006"].add(v.place)
                elif v.kind != "WORK" and g.kind != "background" and v.bound is None and not v.stops:             # nothing ends this wait
                    T["Q34207" if v.names and p.what[v.names[0]] == "shared" else "Q34208"].add(v.place)
                if v.whole and v.own is not None and v.own < v.bound:
                    T["Q34248"].add(v.place)
                if v.kind == "WAIT" and len(v.names) > 1 and any(p.what[x] == "event" for x in v.names):         # an event is taken, a condition looked at
                    T["Q34250"].add(v.place)
            elif v.kind == "IN" and v.more is not None:
                need, more = work(g, k, cleanups)
                if v.more < need and (need < NEVER or g.kind == "background"):   # elsewhere work without an end is another finding
                    T["Q34248"].add(v.place)
                elif more:
                    T["perhaps"].add(v.place)                                    # nothing says that it is long enough
            elif v.kind == "HEAD" and v.more:
                T["Q34203"].add(v.place)
            elif v.kind == "LOCK":
                if v.env.locks:
                    T["Q34135"].add(v.place)
                elif len(set(v.names)) < len(v.names):
                    T["Q43006"].add(v.place)
        if g.kind == "background" and circle(g, {k for k in g.seen if g.v[k].kind not in ("WAIT", "OP")}):
            T["Q34240"].add(g.name)
    return T


def short(g, keep, chip):
    """the graph with these steps only: for each of them where it goes on and where a limit leads; `chip`: and where the end of an operation leads"""
    new, memo = {k: i for i, k in enumerate(keep)}, {}

    def visible(k):
        if k not in memo:
            seen, todo, got = {k}, [k], set()
            while todo:
                a = todo.pop()
                if a in new:
                    got.add(new[a])
                    continue
                for t in g.v[a].next():
                    if t not in seen:
                        seen.add(t)
                        todo.append(t)
            memo[k] = got
        return memo[k]
    out = {}
    for k in keep:
        v = g.v[k]
        late = v.late + (v.after if v.kind == "OP" and chip else [])
        out[k] = [sorted(set().union(*[visible(t) for t in ways])) for ways in (v.after, late)]
    return out


def flat(*lists):
    return " ".join(str(x) for part in lists for x in [len(part)] + list(part))


def for_waits(p, graphs, ident, ring=False, free=()):
    """the graphs as waits_walk.c reads them; `free`: waits that are answered at any time, as if somebody had repaired them"""
    objects, waits = [x for x in p.what if p.what[x] != "op"], answered(p, graphs)
    out = ["P %d %d %d %d %d" % (ident, len(graphs), len(objects), len(waits), ring), " ".join(str(int(p.what[x] == "shared")) for x in objects)]
    changes = {x: [(g, k) for g in graphs for k in g.seen if g.v[k].kind in ("SIGNAL", "WRITE", "PUSH", "POP") and g.v[k].names[0] == x] for x in objects}

    def once(g, k):
        return k not in set().union(*[ahead(t, lambda a: g.v[a].next()) for t in g.v[k].next()])

    def kind(g, k):
        v = g.v[k]
        if v.kind == "SIGNAL":
            return "ONCE" if once(g, k) else "SIGNAL"
        if v.kind == "WRITE" and all(h is g and once(h, j) for h, j in changes[v.names[0]]):
            return "ONCE"                                                        # nobody else changes the object: what is there then is what is waited for
        if v.kind in ("WRITE", "PUSH", "POP"):
            return "STORE"
        return {"OP": "CHIP", "HEAD": "ROUND"}.get(v.kind, v.kind)
    for g in graphs:
        keep = [k for k in g.seen if g.v[k].kind in ("START", "SIGNAL", "CLEAR", "WRITE", "PUSH", "POP", "WAIT", "OP") or (ring and g.v[k].kind == "HEAD")]
        ways = short(g, keep, True)
        out.append("%d %d %d" % (g.kind == "background", objects.index(g.event) if g.event and g.name not in free else -1, len(keep)))
        for k in keep:
            v = g.v[k]
            mask = sum(1 << objects.index(x) for x in set(v.names)) if v.kind != "START" else 0
            wait = waits.index(v.place) if v.kind == "WAIT" or (v.kind == "START" and g.event) else 0
            if v.kind == "WAIT" and v.place in free:                             # it ends as an operation does
                out.append("%d 0 0 %d %s" % (WAITS.index("CHIP"), (None, False) in v.env.loops, flat([], sorted(set(ways[k][0] + ways[k][1])))))
                continue
            out.append("%d %d %d %d %s" % (WAITS.index(kind(g, k)), mask, wait, (None, False) in v.env.loops, flat(*ways[k])))
    return "\n".join(out) + "\n"


def for_values(p, graphs, ident, x):
    """the graphs as shared_walk.c reads them, for the object x alone, and the places of its stores: what comes from another object is something
    that comes in, and the lock of another object holds nobody off"""
    out, stores = ["P %d %d" % (ident, len(graphs))], sorted({g.v[k].place for g in graphs for k in g.seen if g.v[k].kind == "WRITE" and g.v[k].names[0] == x})
    for g in graphs:
        keep = [k for k in g.seen if g.v[k].kind in ("START", "READ", "LET", "POP", "WAIT", "OP", "WORK") or (g.v[k].kind in ("WRITE", "LOCK") and x in g.v[k].names)]
        ways, names = short(g, keep, False), sorted({g.v[k].name for k in keep if g.v[k].name})
        out.append("%d %d" % (g.kind == "background", len(keep) + 1))
        for k in keep:
            v = g.v[k]
            kind = {"OP": "WAIT", "POP": "TAKE", "WORK": "TAKE", "READ": "READ" if x in v.names else "TAKE"}.get(v.kind, v.kind)
            parts = [y for y in v.more or () if v.kind in ("LET", "WRITE")]
            what = [VALUES.index(kind), int(x in v.env.locks), int(x in v.names), names.index(v.name) if v.name else -1, sum(1 << names.index(y) for y in set(parts) if y in names),
                    int(v.kind == "WRITE" and x in parts and x in v.env.locks), stores.index(v.place) if v.kind == "WRITE" else 0]
            out.append(" ".join(map(str, what)) + " " + flat(ways[k][0] or [len(keep)], ways[k][1]))
        out.append("%d 0 0 -1 0 0 0 0 0" % VALUES.index("LET"))                   # here nothing comes any more that has to do with a value
    return "\n".join(out) + "\n", stores


def answered(p, graphs):
    """the waits for an event or a condition, and the starts by an event, by place"""
    out = []
    for g in graphs:
        out += [g.name] if g.event else []
        out += sorted({g.v[k].place for k in g.seen if g.v[k].kind == "WAIT"})
    return out


def in_front(graphs):
    """the waits with a limit from which a way leads to where no way comes back: in front of the endless loop of a background task. Whether what
    answers them comes before that loop is not asked by the rule"""
    out = set()
    for g in graphs:
        back = {k: [] for k in g.seen}
        for k in g.seen:
            for t in g.v[k].next():
                back[t].append(k)
        out |= {g.v[k].place for k in g.seen if g.kind == "background" and g.v[k].kind == "WAIT" and g.v[k].late
                and ahead(k, lambda a: g.v[a].next()) - ahead(k, back.get)}
    return out


def walk(name, texts):
    """{number of the program: what the binary says}"""
    got = subprocess.run([os.path.join(os.environ.get("WALKS", HERE), name)], input="".join(texts), capture_output=True, text=True, check=True).stdout
    return {int(w[0]): [int(x) for x in w[1:]] for w in (line.split() for line in got.splitlines())}


# ---- random programs ----
def make(r):
    ev, sh = ["a", "b", "c"][:r.choice([1, 2, 2, 3])], ["x", "y"][:r.choice([0, 0, 1, 1, 2])]
    qu, n = ["q"][:r.random() < .15], r.choice([2, 2, 3, 3, 4])
    kinds = [r.choice(["every", "every", "handler", "start", "background", "background", "background"]) for _ in range(n)]
    fns = ["f", "g"][:r.choice([0, 0, 1, 2])]
    quiet = r.random() < .3                                                   # a function that touches no shared object: it may be called in a lock
    use = {o: r.randrange(n) for o in ev + sh}                                # the context that waits for it, most of the time
    wild = r.random() < .25
    out = ["event %s;" % " ".join(ev)] + (["shared %s;" % " ".join(sh)] if sh else []) + (["queue q;"] if qu else [])
    out += ["op p 3;", "op u;", "op e %d whole%s;" % (r.choice([2, 2, 4]), r.choice(["", " memory"])), "op s 2 memory;", "op g bus;"] + [r.choice(["tick 99 101;", "tick 95 100;", "tick 100 130;", "tick 40 41;"])] * (r.random() < .08)

    def limit(k, some=1.0):
        return " within %d" % r.choice([1, 2, 3, 4, 5, 6]) if r.random() < (.95 if kinds[k] != "background" else .35) * some else ""

    def body(k, room, deep, loop, clean, locked, fn):
        """statements for context k; for a function k is the context that calls it"""
        text, kind = [], kinds[k]
        seldom = .8 if clean else 1.0                                          # in a cleanup a limit is missing more often
        attempt = lambda t: ("try " if not clean and "within" in t and r.random() < .3 else "") + t
        for _ in range(r.randrange(1, 4) if deep else r.randrange(1, 5)):
            if room[0] <= 0:
                break
            room[0] -= 1
            mine = [o for o in ev if use[o] == k or r.random() < .04]
            cond = [o for o in sh if use[o] == k or r.random() < .04]
            w = r.random()
            if w < .30:
                if (kind == "handler" or locked) and not (wild and r.random() < .15):
                    continue
                if mine and r.random() < .7:
                    text.append(attempt("await %s%s;" % (r.choice(mine), limit(k, seldom))))
                elif cond:
                    text.append(attempt("await %s%s;" % (" ".join(sorted(r.sample(cond, r.randrange(1, len(cond) + 1)))), limit(k, seldom))))
                elif qu and r.random() < .5:
                    text.append(attempt("await %s%s;" % (r.choice(["q", "room q"]), limit(k, seldom))))
                else:
                    text.append(r.choice(["sleep %d;" % r.choice([1, 2, 3]), attempt("do p%s;" % limit(k, .3)), attempt("do u%s%s;" % (r.choice(["", " v"]), limit(k, seldom))), "do e%s;" % limit(k, .1), "do e;", "do s%s;" % limit(k, .1), "do g v%s;" % limit(k, .2)]))
            elif w < .50:
                text.append(r.choice(["push q;", "pop q;", "pop q v;"]) if qu and r.random() < .4 else "signal %s;" % r.choice([o for o in ev if use[o] != k or r.random() < .1] or ev))
            elif w < .54 and mine:
                text.append("clear %s;" % r.choice(mine))
            elif w < .68 and sh:
                o, z = r.choice(sh), r.choice(["", " v", " v", " w"])
                text.append(r.choice(["read %s%s;" % (o, z), "write %s;" % o, "write %s%s;" % (o, z), "write %s v;" % o, "let w v;", "let v;"]
                                     + ["lock %s { read %s%s; write %s%s; }" % (o, o, z, o, r.choice(["", " v", " w", " " + o])), "lock %s { if { read %s; } else { write %s; } }" % (o, o, o),
                                        "lock %s { write %s v %s; }" % (o, o, o), "lock %s { read %s; write %s v; }" % (o, o, o)] * (not locked)))
            elif w < .73 and deep < 3 and sh and (not locked or (wild and set(sh) - set(locked))):
                o = [q for q in sh if q not in locked]
                o = r.sample(o, r.randrange(1, len(o) + 1))
                text.append("lock %s { %s }" % (" ".join(o + (o[:1] if wild and r.random() < .1 else [])), body(k, room, deep + 1, False, clean, locked + o, fn)))
            elif w < .80 and deep < 3:
                text.append("if { %s }" % body(k, room, deep + 1, loop, clean, locked, fn) + (" else { %s }" % body(k, room, deep + 1, loop, clean, locked, fn) if r.random() < .4 else ""))
            elif w < .84 and deep < 3:
                head = "loop" if r.random() < .05 else r.choice(["loop %d", "for %d"]) % r.choice([1, 2, 3])
                text.append("%s { %s }" % (head, body(k, room, deep + 1, True, clean, locked, fn)))
            elif w < .88 and deep < 3:
                some = body(k, room, deep + 1, loop, clean, locked, fn) if r.random() < .6 or not mine or kind == "handler" or locked else "await %s; signal %s;" % (r.choice(mine), r.choice(ev))
                if not clean and not locked and kind != "handler" and r.random() < .15:
                    some = "defer { %s } " % r.choice(["sleep 1;", "do s;", "do e;"]) + some
                text.append(attempt("within %d { %s }" % (r.choice([2, 3, 4, 5, 6]), some)))
            elif w < .93 and deep < 3:
                text.append("%s { %s }" % (r.choice(["defer", "defer", "errdefer"]), body(k, room, deep + 1, False, True, locked, fn)))
            elif w < .96 and not fn and (quiet or (fns and not locked)):
                text.append(("try " if not clean and r.random() < .4 else "") + "call %s%s;" % ("h" if locked or not fns else r.choice(fns), r.choice(["", " within %d" % r.choice([3, 4, 5, 6])])))
            elif loop and not clean and r.random() < .5:
                text.append("if { break; }" if r.random() < .8 else "break;")
            elif not clean:
                text.append(("if { %s; }" if r.random() < .8 else "%s;") % r.choice(["leave", "leave", "fail"]))
        return " ".join(text)
    for f in fns:
        out.append("fn %s { %s }" % (f, body(r.randrange(n), [r.randrange(1, 5)], 1, False, False, [], True)))
    if quiet:
        out.append("fn h { %s }" % r.choice(["signal a;", "signal a; if { leave; } signal a;", "do p;", "await a within 2;", "if { do u; }", "do e;", "try await a within 2; signal a;"]))
    once = r.random() < .2                                                    # what comes once is signalled and waited for in front of the loops
    for k, kind in enumerate(kinds):
        text = body(k, [r.randrange(1, 8 if n < 4 else 5)], 0, False, False, [], False)
        rest = lambda: r.choice(["", " sleep 1;", " sleep 1;", " do s;", " do u;"])     # most rounds of a background task should have a wait
        if kind == "background" and once and r.random() < .8:
            x = r.choice(ev[:1] + sh[:1])
            text = r.choice(["await %s%s;" % (x, limit(k)), "%s %s;" % ("signal" if x in ev else "write", x), text]) + r.choice(["", " sleep 1;", " if { sleep 1; }", " " + text])
            text += " loop { %s sleep 1; }" % r.choice(["", "", body(k, [2], 1, True, False, [], False)])
        elif kind == "background" and r.random() < .6:
            text += " loop { %s%s }" % (body(k, [r.randrange(1, 6 if n < 4 else 4)], 1, True, False, [], False), rest())
        elif kind == "background":
            text += rest()
        out.append("%s %s%d { %s }" % (kind + (" " + r.choice([o for o in ev if use[o] == k] or ev) if kind == "start" else ""), "rtsq"[k], k, text))
    return "\n".join(out)


def any_form(r):
    """a small program with any form: one body, somebody who answers it, and somebody who waits for `b`"""
    def some(n, deep, clean=False):
        return " ".join(one(deep, clean) for _ in range(n))

    def one(deep, clean):
        limit = r.choice(["", " within %d" % r.choice([1, 2, 3, 5]), " within %d" % r.choice([1, 2, 3, 5])])
        attempt = "" if clean or not limit or r.random() < .7 else "try "
        plain = ["%sawait a%s;" % (attempt, limit), "%sdo u%s;" % (attempt, limit), "do p%s;" % limit, "do e%s;" % limit, "do s%s;" % limit, "%sdo g%s;" % (attempt, limit), "sleep %d;" % r.choice([1, 1, 2, 4]), "signal b;", "%scall f%s;" % (attempt, limit)]
        plain += [] if clean else ["if { leave; }", "if { fail; }", "leave;"]
        if deep > 2 or r.random() < .55:
            return r.choice(plain)
        inner = some(r.choice([1, 1, 2, 2]), deep + 1, clean)
        cleanup = "%s { %s }" % (r.choice(["defer", "defer", "errdefer"]), some(r.choice([1, 1, 2]), deep + 1, True))
        return r.choice(["within %d { %s }" % (r.choice([1, 2, 3, 4, 5, 6]), inner)] * 3 + ["within %d { %s %s }" % (r.choice([2, 3, 4, 6]), cleanup, inner), "try within 3 { %s }" % inner if not clean else inner,
                         "if { %s }" % inner, "if { %s } else { %s }" % (inner, some(1, deep + 1, clean)), "for %d { %s }" % (r.choice([1, 2, 3]), inner), "loop %d { %s }" % (r.choice([1, 2, 3]), inner), cleanup, cleanup])
    head = r.choice(["", "", "", "tick 99 101;\n", "tick 90 100;\n", "tick 100 150;\n"]) + "event a b;\nop p 2;\nop u;\nop e 4 whole%s;\nop s 3 memory;\nop g bus;\n" % r.choice(["", " memory"])
    return head + "fn f { %s }\n%s t { %s }\nhandler h { signal a; }\nbackground w { await b; }" % (r.choice(["signal b;", "if { leave; } signal b;", "if { fail; }", "fail;", "do u; signal b;", "defer { signal b; } if { fail; }"]), r.choice(["every", "every", "background"]), some(r.choice([1, 2, 2, 3]), 0))


def rare(r):
    """forms that random programs hardly ever have"""
    if r.random() < .4:
        return any_form(r)
    kind = r.choice([0, 1, 1, 2, 2, 3, 3, 3, 3, 4, 5, 6, 7, 7, 8, 9, 9, 10])
    if kind == 0:                                                                # work that goes on to its end under a limit, with a way out behind it
        body = "within %d { do e; %s } signal b;" % (r.randrange(4, 7), r.choice(["leave;", "if { signal b; } leave;", "sleep 1; leave;"]))
        body = r.choice([body, "loop 2 { %s }" % body.replace("leave;", "break;")])
        return "event b;\nop e 4 whole;\n%s t { %s }\n%s w { await b; }" % (r.choice(["every", "background"]), body, "background")
    if kind == 1:                                                                # a loop with a signal in front of it, and what leads out of it
        n, away = r.randrange(1, 5), r.choice(["break", "leave"])
        out = r.choice(["within %d { await c;%s %s; }" % (n, r.choice(["", " sleep 1;"]), away), "within %d { await c; } if { %s; }" % (n, away), "try await c within %d;" % n, "sleep 1; if { %s; }" % away,
                        "within %d { await c; leave; } break;" % n, "await c within %d; if { %s; }" % (n, away)])
        rest = r.choice(["", " sleep 1;", " signal b;", " do u;"])
        answer = r.choice(["background s { await a; signal c; }", "start a s { signal c; }", "background s { loop { await a; if { signal c; } } }", "background s { await a; do u; signal c; }"])
        text = "event a b c;\nop u;\nbackground t { signal a; loop { %s%s } }\n%s" % (out, rest, answer)
        return text.replace("event a b c;", "event a b;\nshared c;").replace("signal c;", "write c;") if r.random() < .4 else text
    if kind == 2 and r.random() < .15:                                           # a store in front of a loop, and another one in it
        back = r.choice(["await a;", "await a within 3;", "sleep 1;"])
        return "event a;\nshared x;\nbackground s { write x; loop { %s } }\nbackground w { await x%s; loop { signal a; sleep 1; } }" % (r.choice(["write x; " + back, back + " write x;", back, "if { write x; } " + back]), r.choice(["", " within 4"]))
    if kind == 2:                                                                # what comes once
        x = r.choice(["event", "shared"])
        send = "%s x;" % ("signal" if x == "event" else "write")
        first = r.choice([send, "sleep 1; " + send, "if { %s }" % send, "await c; " + send, "await c within 3; " + send, "if { leave; } " + send, send + " if { leave; }", "for 2 { %s }" % send])
        wait = r.choice(["await x;", "await x within 4;", "try await x within 4;", "clear x; await x;" if x == "event" else "await x; await x;", "await x; if { leave; }", "for 1 { await x; }", "within 3 { await x; } await x;"])
        wait = wait.replace("await x", "await x y") if x == "shared" and r.random() < .3 else wait        # nobody changes y
        more = r.choice(["", "", "\nevery m { %s }" % send, "\nbackground m { if { %s } loop { sleep 1; } }" % send, "\nhandler m { signal c; }"])
        return "%s x y;\nevent c;\nbackground s { %s loop { sleep 1; } }\n%s w { %s%s }%s" % (x, first, r.choice(["background"] * 4 + ["every"]), wait, r.choice([" loop { sleep 1; }", " loop { sleep 1; }", " loop { await x; }", " sleep 1;"]), more)
    if kind == 3:                                                                # values under locks of one and of another object
        first = r.choice(["read x v;", "read x v; let w v;", "read x v; do line w;", "read x v; read y w;", "read x v; sleep 1; read y w;", "do line w; read x v;", "read x v; read x w;", "lock x { read x v; }",
                          "lock x y { read x v; read y w; }", "lock y { read x v; }", "await x within 3; read y v;", "do line v;", "if { read x v; } else { do line v; }", "do line w within 3; read x v;", "read x v; do g w;", "read x v; do g w;", "read x v; sleep 1; do g w;"])
        then = r.choice(["", "", "sleep 1;", "do line w;", "let v;", "let w w v;", "await x within 3;", "read y v;", "do line w within 2;", "do g w;"])
        new = r.choice(["", " v", " v", " w", " w", " x", " x v", " v w"])
        store = r.choice(["write x%s;", "write x%s;", "lock x { write x%s; }", "lock x { read x; write x%s; }", "lock x { read x v; write x%s; }", "lock x { read x w; write x%s; }", "lock y { write x%s; }",
                          "lock y { read x v; write x%s; }", "lock x y { write x%s; }", "lock x { if { read x; } write x%s; }", "loop 2 { if { write x%s; } read x v; }", "call put;", "lock x { do g w; write x%s; }", "lock y { do g w; } write x%s;", "lock y { lock x { write x%s; } }", "lock y { call put; }"])
        body = " ".join([first, then, store.replace("%s", new)])
        body = r.choice([body, body, "loop { %s sleep 1; }" % body if r.random() < .5 else body])
        return "shared x y;\nop line 3;\nop g bus;\nfn put { lock x { write x%s; } }\n%s t { %s sleep 1; }\n%s" % (new, "background" if body.startswith("loop") else r.choice(["every", "background"]), body,
                                                                                          r.choice(["handler h { write x; }", "every h { lock x y { write x x; write y; } }"]))
    if kind == 6:                                                                # a limit that can pass, or cannot, for the chip is done before it
        n, more = r.choice([1, 2, 3, 5]), r.choice(["", "sleep 1; ", "if { do p; } "])
        body = r.choice(["errdefer { signal b; } %stry do p within %d;", "%sread x v; do p w within %d; write x w;", "%sloop 3 { try do p within %d; } signal b;", "%scall f within %d;", "%swithin 9 { try do p within %d; leave; } signal b;"]) % (more, n)
        return "event b;\nshared x;\nop p 2;\nfn f { errdefer { signal b; } try do p within %d; }\n%s t { %s }\nevery r { write x; }\nbackground w { await b; }" % (r.choice([1, 2, 3]), r.choice(["every", "background"]), body)
    if kind == 7:                                                                # work that goes on to its end, behind a wait or in front of one
        part = lambda: r.choice(["await a;", "await a;", "sleep 1;", "do p;", "do u;", "do s;", "do s;", "do e;", "do e;", "do e within %d;" % r.choice([1, 2, 4, 5]), "defer { sleep 2; }", "defer { do e; }", "if { do e; }", "call f;",
                                 "within %d { await a; do e; }" % r.choice([2, 5]), "defer { await a%s; }" % r.choice(["", " within 1"])])
        body = "within %d { %s }" % (r.choice([1, 2, 3, 4, 5, 8, 9, 12]), " ".join(part() for _ in range(r.choice([1, 2, 2, 3]))))
        return "event a;\nop p 2;\nop u;\nop e 4 whole%s;\nop s 5 memory;\nfn f { do e; }\n%s t { %s }\nhandler h { signal a; }" % (r.choice(["", " memory"]), r.choice(["every", "every", "background"]), body)
    if kind == 10:                                                               # what may not stand in a handler or a lock, and what may
        part = lambda: r.choice(["do g;", "do g v;", "await a;", "sleep 1;", "do p;", "signal a;", "call f;", "read x v;", "lock y { write y; }"])
        body = lambda: r.choice(["%s", "%s", "if { %s }", "lock x { %s }", "defer { %s }", "for 2 { %s }", "within 3 { %s }"]) % part()
        return "event a;\nshared x y;\nop p 2;\nop g bus;\nfn f { %s }\nhandler h { %s }\nbackground t { %s sleep 1; }\nevery u { signal a; write x; }" % (r.choice(["do g;", "signal a;", "do p;", "read y;"]), body(), body())
    if kind == 9:                                                                # limits in limits, with something behind each
        n = lambda: r.choice([1, 2, 3, 4])
        wait = r.choice(["await a;", "do u;", "await a within %d;" % n(), "try await a within %d;" % n(), "call f;", "try call f;", "do u w within %d; write x w;" % n(), "sleep 1;", "do e;", "do g;"])
        body = r.choice(["within %d { within %d { %s leave; } signal b; }" % (n(), n(), wait), "within %d { %s leave; } signal b;" % (n(), wait), "within %d { within %d { within %d { %s leave; } leave; } signal b; }" % (n(), n(), n(), wait),
                         "read x v; within %d { do u w within %d; write x w; }" % (n(), n()), "within %d { defer { for 1 { within %d { %s break; } signal b; } } sleep 1; }" % (n() + 5, n(), wait.replace("try ", "")),
                         "within %d { try within %d { %s leave; } } signal b;" % (n(), n(), wait), "for 2 { within %d { within %d { %s break; } leave; } signal b; }" % (n(), n(), wait)])
        inside = r.choice(["await a;", "within %d { await a; leave; } signal b;" % n(), "await a within %d; fail;" % n(), "errdefer { signal b; } try do u within %d;" % n()])
        return "%sevent a b;\nshared x;\nop u;\nop e 2 whole;\nop g bus;\nfn f { %s }\n%s t { %s }\nhandler h { signal a; write x; }\nbackground w { await b; }" % (r.choice(["", "", "tick 40 41;\n", "tick 40 41;\n", "tick 90 100;\n"]), inside, r.choice(["every", "background"]), body)
    if kind == 8:                                                                # two cleanups: the one that was set last runs first
        one, two = r.sample(["read x v;", "write x v;", "write x;", "read x;", "await c within 2;", "await c;", "signal b;", "sleep 1;"], 2)
        word = lambda: r.choice(["defer", "defer", "defer", "errdefer"])
        way = lambda: r.choice(["", "", "if { leave; }", "read x w;", "try do u within 2;", "if { fail; }", "sleep 1;"])
        body = "%s { %s } %s %s { %s } %s" % (word(), one, way(), word(), two, way())
        return "event b c;\nshared x;\nop u;\n%s t { %s }\nhandler h { write x; }\nbackground w { await b; }%s" % (r.choice(["every", "every", "background"]), body, r.choice(["", "\nevery m { signal c; }"]))
    if kind == 4:                                                                # an event with two uses
        uses = ["background p { await x; }", "every p { await x within 3; }", "start x p { }", "every p { clear x; }", "handler p { await x; }", "start x p { await x within 2; }", "background p { clear x; await x; }", "background p { await x y; }", "every p { await y x within 3; }", "background p { await x z; }", "background p { await y w; }"]
        a, b = r.choice(uses), r.choice(uses).replace(" p {", " q {")
        return "event x z;\nshared y w;\n%s\n%s\nhandler h { signal x; write y; signal z; }" % (a, b)
    ring = ["await %s;", "await %s within 4;", "within 3 { await %s; }", "try await %s within 3;", "if { await %s; }"]
    first = r.random() < .3                                                      # rings: each waits for what the other one signals
    body = lambda x, y: ("signal %s; " % y if first and x == "a" else "") + r.choice(ring) % x + r.choice([" signal %s;", " signal %s;", " if { signal %s; }"]) % y
    outside = r.choice(["", "", "\nevery m { signal a; }", "\nhandler m { signal b; }", "\nbackground m { signal a; loop { sleep 1; } }"])
    return "event a b;\n%s s { %s }\n%s t { %s }%s" % (r.choice(["background", "background", "every"]), body("a", "b"), r.choice(["background", "every"]), body("b", "a"), outside)


def every_small(first):
    """all programs of two contexts whose bodies have up to three of these statements, a background task also with a loop behind the first"""
    limited = ["await a within 3;", "await b within 3;", "signal a;", "signal b;", "within 3 { await a; signal b; }", "within 3 { await b; signal a; }"]
    steps = ["await a;", "await b;", "await a within 3;", "signal a;", "signal b;"]
    bodies = lambda of, least, most: [" ".join(c) for n in range(least, most + 1) for c in itertools.product(of, repeat=n)]
    shapes = [(k, b) for k in ("every", "start a") for b in bodies(limited, 0, 3)] + [("background", b) for b in bodies(steps, 0, 3)]
    shapes += [("background", "%s loop { %s }" % (f, b)) for f in [""] + steps for b in bodies(steps, 1, 2)]
    for i, j in itertools.islice(itertools.combinations_with_replacement(range(len(shapes)), 2), first, None):
        yield "event a b;\n%s r { %s }\n%s t { %s }" % (shapes[i][0], shapes[i][1], shapes[j][0], shapes[j][1])


def every_store(m, first, over):
    """every body of up to three of these statements, in a task with a period and in the background, beside a handler that sets the object and one
    that adds to it. The content of the object is the set of the changes that are in it. Up to two changes come at any moments between the steps"""
    single = ["read n a;", "read n b;", "write n;", "write n a;", "do line a;", "do gyro a;", "sleep 1;", "let a;", "let b a;"]
    locked = ["read n a; write n a;", "write n a;", "read n b; write n a;", "write n a n;", "write n;", "write n n;", "let b a; read n; write n b;"]
    programs = wrong = lost = orders = 0
    parts, at = [(s,) for s in single] + [tuple(x + ";" for x in t.split("; ")) for t in (u.rstrip(";") for u in locked)], first
    for n in range(1, 4):
        for body in itertools.islice(itertools.product(parts, repeat=n), max(0, first - sum(len(parts) ** k for k in range(1, n))), None):
            if over():
                break
            at += 1
            steps, no = [], 0
            for part in body:                                                    # a step: its statements with their numbers; a lock is one step
                no += part not in [(s,) for s in single]
                steps.append([(no + i + 1, s.rstrip(";").split()) for i, s in enumerate(part)])
                no += len(part)
            text = " ".join(part[0] if part in [(s,) for s in single] else "lock n { %s }" % " ".join(part) for part in body)
            for kind, runs in (("every", 1), ("background", 2)):
                bad = {}
                for adds in (False, True):
                    bad[adds] = set()
                    where = range(runs * len(steps) + 1)
                    for moments in [()] + [(i,) for i in where] + list(itertools.combinations_with_replacement(where, 2)):
                        orders += 1
                        bad[adds] |= contents(steps * runs, len(steps), moments, adds)
                    p = m.Program("shared n;\nop line;\nop gyro bus;\n%s t { %s sleep 1; }\nhandler h { %s }" % (kind, text, "lock n { write n n; }" if adds else "write n;"))
                    says = {int(w.split()[1].split(".")[1]) for w in m.judge(p).split(", ") if w.startswith("Q34134 t.")}
                    programs, lost = programs + 1, lost + bool(bad[adds])
                    if says != bad[adds]:
                        wrong += 1
                        if wrong <= 5:
                            print("----\n%s t { %s }: waits.py %s, with contents %s" % (kind, text, sorted(says), sorted(bad[adds])))
    print("programs %d, orders %d, programs that lose a change %d, differ %d" % (programs, orders, lost, wrong))
    print("goes on with %d of %d" % (at, sum(len(parts) ** k for k in range(1, 4))))
    return wrong


def contents(steps, run, moments, adds):
    """one order: the numbers of the stores behind which a change of the handler is gone, though the task did not know of it"""
    n, value, known, came, waited, bad = frozenset(["first"]), {}, None, {}, False, set()       # known: all that the release has seen in n
    for i, step in enumerate(steps + [[]]):
        for k, at in enumerate(moments):
            if at == i:
                n = (n if adds else frozenset()) | {"handler %d" % k}
        if i % run == 0:
            value, came, waited = {}, {}, known is not None                       # the last run has ended with a `sleep`
        for no, w in step:
            if w[0] == "read":
                known, waited = (known or frozenset()) | n, False
                came = {}
                if len(w) > 2:
                    value[w[2]] = ("copy", n)
            elif w[0] in ("do", "sleep"):
                waited = known is not None if w[1] != "gyro" else waited         # a call on a bus is no wait
                if w[0] == "do":
                    value[w[2]], came[w[2]] = ("else", frozenset()), waited
            elif w[0] == "let":
                parts = [value.get(x, ("else", frozenset())) for x in w[2:]]
                value[w[1]], came[w[1]] = ("copy" if any(x[0] == "copy" for x in parts) else "else", frozenset().union(*[x[1] for x in parts])), any(came.get(x) for x in w[2:])
            else:
                parts = [("copy", n) if x == "n" else value.get(x, ("else", frozenset())) for x in w[2:]]
                new = frozenset().union(*[x[1] for x in parts])
                gone = {c for c in n if c.startswith("handler")} - new
                if any(x[0] == "copy" for x in parts):
                    bad |= {no} if gone else set()
                elif known is not None and not any(came.get(x) for x in w[2:]):
                    bad |= {no} if gone - known else set()
                n = new | {"task %d" % i}
    return bad


class Compare:
    def __init__(self, reference):
        self.m = reference
        self.careful = []
        self.count, self.wrong, self.batch, self.texts, self.stores, self.seen = collections.Counter(), [], {}, [], ({}, [], {}), []

    def differ(self, text, what):
        self.count["differ"] += 1
        if len(self.wrong) < 5:
            self.wrong.append("%s\n%s" % (what, text))
        self.seen.append(text)

    def program(self, text, extra=None):
        """extra: events with two waiters; then the text has a handler that signals everything, and a signal of each of them must get lost"""
        p = self.m.Program(text)
        graphs = plain = [Graph(p, c) for c in p.contexts]
        if any(v.kind == "HEAD" and v.env.loops[-1][0] is not None for g in graphs for v in g.v):
            plain = [Graph(p, c, plain=True) for c in p.contexts]
        result, found, only = None, extra, False
        if extra is None:
            result = self.m.judge(p)
            found = collections.defaultdict(set)
            for f in ([] if result.startswith("ok") else result.split(", ")):
                w = f.split()
                found[w[0]].add(w[1])
                if w[0] in ("Q34215", "Q33301"):
                    found["twice"].add(w[2])
            T = truth(p, graphs)
            self.count["programs"] += 1
            self.count["accepted"] += result.startswith("ok")
            endless = T["Q34203"] or T["Q34207"] or T["Q34208"]                # a time that has no end is another finding
            for code in ("Q34001", "Q34006", "Q34207", "Q34208", "Q34203", "Q34135", "Q43006", "Q34250") + ("Q34240",) * (not T["Q34203"]) + ("Q34248",) * (not endless):
                if not T[code] <= found[code] <= T[code] | (T["perhaps"] if code == "Q34248" else set()):
                    self.differ(text, "%s: waits.py %s, the walk %s" % (code, sorted(found[code]), sorted(T[code])))
                    return
                self.count[code] += bool(T[code])
            for g in graphs:                                                 # is a signal its answer, or the next start?
                if g.event and any(g.v[k].kind == "WAIT" and g.event in g.v[k].names for k in g.seen) and not any(x.startswith(g.name + ".") or x == g.name for x in found["Q34215"]):
                    self.differ(text, "Q34215: `%s` waits for the event that starts it" % g.name)
            for x in sorted({g.v[k].names[0] for g in graphs for k in g.seen if g.v[k].kind == "WRITE"}):
                ident = len(self.stores[0])
                lines, places = for_values(p, plain, ident, x)
                self.stores[0][ident] = text, found["Q34134"] & set(places), places
                self.stores[2][ident] = bool(T["Q34203"])                    # a lock with a loop that never ends lets nobody else store
                self.stores[1].append(lines)
            other = {c for c in T if T[c]} - {"Q34248", "Q34135", "Q43006", "perhaps"}
            if other - {"Q34001"}:
                return
            only = bool(other)                                               # a handler that waits: it is asked whether a signal gets lost, no more
            if result.startswith("ok"):
                self.times(text, result, graphs)
            uses = collections.Counter(x for g in graphs for x in {x for k in g.seen if g.v[k].kind in ("WAIT", "START", "CLEAR") for x in g.v[k].names})
            waited = {x for x in found["twice"] if uses[x] > 1} & {x for g in graphs for k in g.seen if g.v[k].kind in ("WAIT", "START") for x in g.v[k].names}
            if waited:
                everything = " ".join("pop %s;" % x[5:] if " " in x else "%s %s;" % ("signal" if w == "event" else "push" if "room " + x in p.what else "write", x) for x, w in p.what.items() if w != "op")
                self.program(text + "\nhandler zz { %s }" % everything, waited)
        ident = len(self.batch)
        self.batch[ident] = (text, result, found, answered(p, plain), [x for x in p.what if p.what[x] != "op"], in_front(plain), only, (p, plain))
        self.texts.append(for_waits(p, plain, ident))
        if len(self.texts) >= 400:
            self.flush()

    def times(self, text, result, graphs):
        says = {w[0]: {x[0]: float(x[2:]) for x in w[1:]} for w in (part.split() for part in result.split(", ")[1:]) if "=" in w[-1]}
        for g in graphs:
            if g.kind != "background":
                S, o, H = g.longest()
                if any(t not in g.v[k].late for k, t in g.taken):
                    self.differ(text, "%s: a run goes on by a limit that the graph calls impossible" % g.name)
                mine = says.get(g.name, {})
                self.count["times"] += bool(S)
                self.count["times reached"] += bool(S) and abs(mine.get("S", 0) - S) < .01
                if mine.get("S", 0) < S or mine.get("o", 0) < o or not H <= mine.get("H", 0) <= mine.get("S", 0):
                    self.differ(text, "%s: waits.py %s, the clock S=%s o=%d H=%s" % (g.name, mine, S, o, H))

    def flush(self):
        for ident, (states, *lost) in (walk("shared_walk", self.stores[1]) if self.stores[1] else {}).items():
            text, named, places = self.stores[0][ident]
            if states < 0:
                self.count["too large"] += 1
                continue
            self.count["stores walked"] += 1
            self.count["states"] += states
            self.count["Q34134"] += bool(lost)
            if {places[k] for k in lost} != named and not self.stores[2].get(ident):
                self.differ(text, "Q34134: waits.py %s, a change is lost at %s" % (sorted(named), sorted(places[k] for k in lost)))
        asked = {}
        for ident, (states, open_, alone, lost, stood) in (walk("waits_walk", self.texts) if self.texts else {}).items():
            text, result, found, waits, objects, front, only, _ = self.batch[ident]
            if states < 0:
                self.count["too large"] += 1
                continue
            self.count["walked"] += 1
            self.count["states"] += states
            lost = {x for k, x in enumerate(objects) if lost >> k & 1}
            if result is None:
                self.count["two waiters"] += 1
                if found - lost and " clear " not in text:                    # a `clear` that comes at the wrong time only needs not show
                    self.differ(text, "Q34215: no signal of %s gets lost" % sorted(found - lost))
                continue
            if lost - found["twice"]:
                self.differ(text, "a signal of %s gets lost, waits.py says %s" % (sorted(lost), result))
            if found["twice"] or only:
                continue
            open_, alone, stood = ({x for k, x in enumerate(waits) if m >> k & 1} for m in (open_, alone, stood))
            named = found["Q34220"]
            conditions = {g.v[k].place for g in self.batch[ident][7][1] for k in g.seen if g.v[k].kind == "WAIT" and self.batch[ident][7][0].what[g.v[k].names[0]] == "shared"}
            if open_ - front - named - (conditions if named else set()):     # a condition can hang because it is never true while another wait hangs: `reasons`, 2
                self.differ(text, "Q34220: waits.py %s, the walk finds open %s" % (sorted(named), sorted(open_)))
            self.count["Q34220"] += bool(named)
            self.count["accepted and walked"] += result.startswith("ok")
            self.count["waits without a limit"] += any("=" not in w for w in result.split(", ")[1:]) and result.startswith("ok")
            asked[ident] = (named - alone) & stood                           # for these a reason has still to be found; to the others nobody comes
        self.reasons(asked)
        self.batch, self.texts, self.stores = {}, [], ({}, [], {})

    def ask(self, ident, ring, free=()):
        """one more walk through a program; gives its key and its text"""
        self.asks.append((ident, ring, free))
        return for_waits(*self.batch[ident][7], len(self.asks) - 1, ring, free)

    def answer(self, texts):
        """for each of these walks: the program, the question, the open waits, those that nobody else answers"""
        for n, (states, open_, alone, _, _) in (walk("waits_walk", texts) if texts else {}).items():
            ident, ring, free = self.asks[n]
            if states < 0:
                self.count["too large"] += 1
                self.large.add(ident)
                continue
            self.count["states"] += states
            yield (ident, ring, free) + tuple({x for k, x in enumerate(self.batch[ident][3]) if m >> k & 1} for m in (open_, alone))

    def reasons(self, asked):
        """1. Is there for each wait somebody to answer who does not live on a limit, or on a signal or a store of its own? 2. When all the waits that waits.py names are repaired, does
        nothing hang any more? 3. If nobody has hung in one of them, though somebody came there: does it hang when all the others are repaired?
        One that never does is named for it rests on another one; but each program has one that hangs"""
        self.asks, self.large = [], set()
        limits = {i: " within " in self.batch[i][0] for i in asked}
        for ident, _, _, open_, alone in self.answer([self.ask(i, True) for i in asked if asked[i] or (limits[i] and not self.batch[i][2]["Q34220"])]):
            text, _, found, _, _, front, _, _ = self.batch[ident]
            self.count["asked for limits"] += 1
            self.count["only by limits"] += bool(asked[ident] & alone)
            asked[ident] -= alone
            if open_ & front:                                                # it can live on this limit for good; that is the case which is not claimed
                self.count["on a limit in front"] += 1
            elif open_ and not found["Q34220"]:
                self.differ(text, "Q34220: waits.py [], the walk finds that only a limit answers %s" % sorted(open_))
        named = {i: frozenset(self.batch[i][2]["Q34220"]) for i in asked}
        for ident, ring, free, open_, _ in self.answer([self.ask(i, ring, named[i]) for i in asked if named[i] for ring in (False, True)[:1 + limits[i]]]):
            self.count["repaired"] += not ring
            if open_ - self.batch[ident][5] and not (ring and open_ & self.batch[ident][5]):
                self.differ(self.batch[ident][0], "Q34220: waits.py %s; when these are repaired the walk finds %s open" % (sorted(free), sorted(open_)))
        left = {(i, x) for i in asked for x in asked[i]}
        self.count["one left"] += len(left)
        for ident, _, free, _, alone in self.answer([self.ask(i, ring, named[i] - {x}) for i, x in sorted(left) for ring in (False, True)]):
            left -= {(ident, x) for x in (named[ident] - free) & alone}
        for i in asked:
            if i not in self.large and named[i] and {x for j, x in left if j == i} == named[i]:
                conditions = collections.Counter((g.name, x) for g in self.batch[i][7][1] for v in {g.v[k].place: g.v[k] for k in g.seen if g.v[k].kind == "WAIT"}.values() for x in v.names)
                if max(conditions.values(), default=0) > 1 and any("shared" == self.batch[i][7][0].what[x] for (_, x), n in conditions.items() if n > 1):
                    self.count["two conditions"] += 1                        # waits.py lets one of them hold and the other not; here an object has one
                    continue
                self.count["careful"] += 1                                   # refused, though nobody hangs; rare in the right version, so it shows a wrong one
                self.careful.append("Q34220: waits.py %s; the walk finds an answer for each, also when the others are repaired" % sorted(named[i]) + "\n" + self.batch[i][0])
            self.count["only with others"] += any(j == i for j, _ in left)

    def end(self):
        self.flush()
        c = self.count
        print("programs %d, accepted %d, walked %d (stores %d) with %d states, too large %d, differ %d" % tuple(c[k] for k in ("programs", "accepted", "walked", "stores walked", "states", "too large", "differ")))
        print("  found: " + ", ".join("%s %d" % (k, c[k]) for k in ("Q34001", "Q34006", "Q34134", "Q34135", "Q43006", "Q34203", "Q34207", "Q34208", "Q34220", "asked for limits", "only by limits", "on a limit in front", "repaired", "one left", "only with others", "two conditions", "careful", "two waiters", "Q34240", "Q34248", "Q34250")))
        print("  accepted and walked %d, with a wait without a limit %d; releases with waits %d, their longest time reached %d" % (c["accepted and walked"], c["waits without a limit"], c["times"], c["times reached"]))
        for w in self.wrong + self.careful[:3]:
            print("----\n" + w)
        return c["differ"]


def main():
    how, rest = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    needs = {"random": 2, "all": 1, "stores": 1, "file": 1}.get(how, 9)
    if len(rest) < needs:
        sys.exit(__doc__)
    begin, most = time.time(), float(rest[needs]) if len(rest) > needs else 10.0 ** 9

    def over():
        return time.time() - begin > most
    m = load(os.environ.get("WAITS", os.path.join(HERE, "waits.py")))
    if how == "stores":
        sys.exit(bool(every_store(m, int(rest[0]), over)))
    c, n = Compare(m), int(rest[0]) if how == "all" else 0
    if how == "random":
        r = random.Random(int(rest[0]))
        texts = (make(r) if r.random() < .5 else rare(r) for _ in range(int(rest[1])))
    else:
        texts = every_small(n) if how == "all" else (text for text, _ in m.read(open(rest[0]).read()))
    for text in texts:
        c.program(text)
        n += 1
        if over():
            break
    wrong = c.end()
    print("goes on with %d" % n)
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
