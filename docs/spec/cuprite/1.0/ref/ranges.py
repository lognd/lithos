#!/usr/bin/env python3
"""Reference for pages 04 and 05 of cuprite 1.0: what a board does to its parts in every settled state. Python 3, exact fractions.

usage: python3 -I ranges.py [--states] <file>   judges each board, with the state behind each finding; --states: all ranges in each state
       python3 -I ranges.py --check <file>      prints the boards whose findings differ from the lines behind them that begin with `=`
A board is a list of lines; a blank line ends it, `#` starts a comment. A number has its unit (3.3V 10kohm 50nA), a RANGE is lo..=hi, a level
can follow the supply of its part (0.7*vdd vdd-0.4V). A key that is not there is a missing fact, one in [] may be left out. `gnd` is ground.
  port S v:RANGE i:                         a supply from outside, plugged in or not
  reg S KIND IN v:RANGE in:RANGE i: q:      a regulator: linear (drop:, p: above 50 mW), buck (duty: eta:), boost (eta:), buckboost (eta:)
  via S IN r:RANGE i: [ir:]                 a supply behind one part: fuse, bead, switch, transistor; ir: what it lets through while it is open
  diodes S IN .. vf:RANGE i: vr: ir:        a supply behind diodes, one from each IN. All four: [sink:] [leak:] the current that it takes while
                                            on, while off; `switched`: can be off alone; `blocks`: lets nothing through while it is off
  part P S i:RANGE [MODE:RANGE ..] [inj:]   what a part on supply S takes; `program`: a processor; inj: what all its pins stand together beyond their
    [most:] [low:] [program]                limits, and each one that states no inj: of its own; most: what its supply or ground pins carry; low:
                                            the least supply at which it works: what holds a select holds it from there on
  pin P.X NET USE [or USE] max: leak:       USE in, analog, out, od (pulls down only), tri (released by its select net cs:), io (low, high or
    [min: vil: vih: vol: iol: voh: ioh:     released), aout (any voltage up to its supply). max may follow the supply. up: down: a pull in the
     imax: inj: up: down: up0: down0: cs:]  part, in a processor not while the pin drives, for analog also without it; up0: down0: before the program runs
  res R A B r:RANGE [p: i:]                 A and B are nets, supplies or gnd
  cap C A B v: [vr:]                        vr: how far A may lie below B, when that is less than v      pot P A WIPER B r:RANGE [p:]
  diode D A K vf:RANGE [from:] i: vr: leak: vf holds from the current `from` upwards; leak: from K to A while it blocks; an LED is a diode
  contact K A B r:RANGE i: v: [leak:]       a button, relay or transistor: open, then it leaks, or closed; one with an input K.x, its gate, is
                                            open while no program drives that net, if it is safe at the level at which K is off
  apart K K .. (at most one is closed)    open_drain NET ..    leaves NET ..    safe NET low|high    group P S S ..    require R NET.v|S.i <=|>= NUMBER
"""
import re, sys
from collections import defaultdict
from fractions import Fraction as F
from itertools import combinations, product
SCALE = {"": F(1), "p": F(1, 10**12), "n": F(1, 10**9), "u": F(1, 10**6), "m": F(1, 1000), "k": F(1000), "M": F(10**6)}
SMALL, MOST, WIRE, HUGE, NO = F(1, 20), 10, F(1, 10**9), 10**6, F(0)    # power without a rating, resistors in a group, a mere wire
FACTS = {"port": "i", "linear": "i in q drop", "buck": "i in q duty eta", "boost": "i in q eta", "buckboost": "i in q eta", "via": "i", "level": "off",
         "diodes": "i vr ir", "part": "i", "pin": "max leak", "diode": "i vr leak", "contact": "i v", "cap": "v", "in": "vil vih", "od": "vol iol",
         "boost switched": "blocks", "via switched": "ir", "aout": "imax", **dict.fromkeys(("out", "tri", "io"), "vol iol voh ioh")}
CODE = dict(zip("in drop duty blocks max v vr leak vil vih vol voh iol ioh p off leak_allowed i_sink low".split(),
                ("C53116 " * 4 + "C50501 " * 3 + "C50201 " + "C50801 " * 6 + "C50701 C50201 " + "C50401 " * 2 + "C50201").split()))   # the others: C50601
class Rec:                                                           # a line of the board; a key that is not written reads as None
    __getattr__, __init__ = lambda self, key: None, lambda self, **keys: self.__dict__.update(keys)
num = lambda t: (lambda m: F(m[1]) * SCALE[m[2]])(re.fullmatch(r"([-+]?[0-9.]+)([pnumkM]?)(V|A|ohm|W|)", t))
def value(key, t):
    if key in ("min", "max", "vil", "vih", "vol", "voh"):            # a level: a share of the supply plus a constant
        m = re.fullmatch(r"(?:([0-9.]+)\*)?vdd([-+].*)?", t); share, plus = (F(m[1] or 1), num(m[2] or "0")) if m else (NO, num(t))
        return lambda supply: share * supply + plus
    x = t if key == "cs" else tuple(map(num, t.split("..="))) if "..=" in t else num(t)
    return (x, x) if key in ("r", "vf", "up", "down", "up0", "down0") and not isinstance(x, tuple) else x
def show(x, unit, up=True):                                          # four digits, rounded away from the inside of the range
    p = next((p for p in ("M", "k", "", "m", "u", "n") if abs(x) >= SCALE[p]), "")
    y, d = x / SCALE[p], next((d for d in (1000, 100, 10) if abs(x) / SCALE[p] * d < 10000), 1)
    return ("%.3f" % ((-((-y * d) // 1) if up else (y * d) // 1) / d)).rstrip("0").rstrip(".") + p + unit
def reach(start, links):                                             # the nets that links join to the first ones
    more = {y for l in links for x, y in ((l.a, l.b), (l.b, l.a)) if x in start and y not in start}
    return reach(start | more, links) if more else start
def read(lines):
    b = Rec(sup={}, part={}, all=[], at=defaultdict(list), links=[], safe=[], open_drain=[], leaves=[], apart=[], group=[], require=[])
    link = lambda kind, n, a, z, **keys: b.links.append(Rec(**{"start": NO, **keys, "kind": kind, "n": n, "a": a, "b": z, "id": len(b.links)}))
    for kind, *w in (line.split() for line in lines if line[0] != "="):
        args = [x for x in w if ":" not in x and x not in ("program", "switched", "blocks", "or")]
        keys = {k: value(k, t) for k, t in (x.replace("from:", "start:").split(":", 1) for x in w if ":" in x)}
        r = Rec(kind=args.pop(1) if kind == "reg" else kind, n=args[0], program="program" in w, switched="switched" in w,
                blocks="blocks" in w or None, **keys)
        b.all.append(r)
        if kind in ("port", "reg", "via", "diodes"):
            r.src, b.sup[r.n], r.v = args[1:], r, r.v if r.v is None or isinstance(r.v, tuple) else (r.v, r.v)
        elif kind == "part": r.sup, b.part[r.n] = args[1], r
        elif kind == "pin":
            r.net, r.uses, r.part = args[1], args[2:], b.part.get(r.n.split(".")[0], Rec())
            r.inj, r.iol, r.ioh = r.part.inj if r.inj is None else r.inj, *((r.imax, r.imax) if "aout" in r.uses else (r.iol, r.ioh))
            if r.uses == ["in"] and r.net in ("gnd", *b.sup):        # an input that is tied to a supply: a net of its own
                link("tie", r.n, r.net, r.n, r=(NO, NO)); r.net = r.n
            b.at[r.net].append(r)
            link("low", r.n, r.net, "gnd", r=(NO, NO), pin=r)        # what an output does, and the pulls inside the part
            link("high", r.n, r.part.sup or "gnd", r.net, r=(NO, NO), pin=r)
            for k in {"up", "down", "up0", "down0"} & set(keys):
                link("pull", r.n + "." + k, *((r.part.sup, r.net) if "up" in k else (r.net, "gnd")), r=keys[k], pin=r)
            if r.max and r.max(1) != r.max(0):                       # its limit follows its supply: a diode leads there
                link("clamp", r.n, r.net, r.part.sup, vf=(r.max(0),) * 2, pin=r)
        elif kind in ("res", "contact", "diode", "cap"):             # seep: from which net to which it leaks
            link(kind, *args, **keys, seep=[(args[2], args[1]), (args[1], args[2])][:1 + (kind == "contact")])
        elif kind == "pot":                                          # the wiper: any voltage between A and B, behind 0 to r/4
            link("res", args[0], args[1], args[3], **keys)
            for k, track in [(k, b.links[-1]) for k in (1, 3)]: link("wiper", args[0] + ".wiper", args[k], args[2], r=(NO, r.r[1] / 4), track=track)
        else: getattr(b, kind).append(args)
    b.drain, b.away, b.fixed = sum(b.open_drain, []), sum(b.leaves, []), {"gnd", *b.sup}
    selects = [(r.cs, sum(p.uses != ["in"] for p in b.at[r.net]) > 1) for r in b.all if r.cs and r.cs not in b.fixed]     # does its line have others
    b.safe = {n: {x, "high" if (n, True) in selects else x} for n, x in {**{n: "high" for n, _ in selects}, **dict(b.safe)}.items()}
    free = {n for l in b.links for n in (l.a, l.b)} - b.fixed; joint = [l for l in b.links if l.kind != "cap" and {l.a, l.b} <= free]
    b.gate = {p.n.split(".")[0]: p.net for ps in b.at.values() for p in ps if p.uses == ["in"] and p.net in b.safe}
    def over(nets):                                                  # the nets whose outputs drive these: through parts, or the gate of a transistor
        more = reach(nets, joint) | {b.gate[l.n] for l in b.links if l.kind == "contact" and l.n in b.gate and {l.a, l.b} & nets}
        return over(more) if more != nets else nets
    b.gate = {k: n for k, n in b.gate.items() if not any(l.n == k and {l.a, l.b} & over({n}) for l in b.links)}     # not one behind its own transistor
    b.over, b.near = {n: over({n}) for n in free}, {n: reach({n}, [l for l in joint if l.kind == "res"]) for n in free}
    joined = lambda: sorted({tuple(sorted(reach({n}, [l for l in b.links if {l.a, l.b} <= free]))) for n in free})      # nets that parts join
    for some in [x for x in [[l for l in b.links if {l.a, l.b} & {*g}] for g in joined()] if sum(bool(l.r) and l.r[0] != l.r[1] for l in x) > MOST]:
        ends = b.fixed & {x for l in some for x in (l.a, l.b)} if all(l.pin.part.sup for l in some if l.pin) else b.fixed
        for l in [l for l in some if l.kind == "res" and {l.a, l.b} <= free]:      # too many corners: it is cut, its far end stands anywhere
            for n, s in product((l.a, l.b), sorted(ends)): link("wiper", l.n + "/" + n, "=" + s, n, r=l.r, p=l.p, i=l.i)
            l.kind, l.a, l.b = "cut", "gnd", "gnd"
    b.fixed |= {"=" + s for s in b.fixed}                            # the voltage of a supply where no current is counted
    b.clusters = [(g, [l for l in b.links if {l.a, l.b} & {*g}]) for g in joined()] + [((), [l]) for l in b.links if {l.a, l.b} <= b.fixed]; return b
def solve(free, links, volt, cases):
    """V[a] - V[b] = r*i + e in each link (a, b, r), and a push of current into each free net. A case is a list of e, then of
    pushes; for each case the voltages of the free nets and the currents of the links."""
    no, m = {x: k + len(links) for k, x in enumerate(free)}, len(free) + len(links)
    A = [[NO] * m + [c[k] for c in cases] for k in range(m)]         # first the currents, then the voltages
    for k, (a, b, r) in enumerate(links):
        A[k][k] = -r
        for x, s in ((a, 1), (b, -1)):
            if x in no: A[k][no[x]], A[no[x]][k] = A[k][no[x]] + s, A[no[x]][k] + s
            elif volt[x]: A[k][m:] = [y - s * volt[x] for y in A[k][m:]]
    for c in range(m):
        p = next((q for q in range(c, m) if A[q][c]), None)
        if p is None: return solve(free, [(x, y, r or WIRE) for x, y, r in links], volt, cases)    # a loop without resistance: give it nearly none
        A[c], A[p] = A[p], A[c]
        for q in [q for q in range(m) if q != c and A[q][c]]: A[q] = [u - f * v if v else u for f in [A[q][c] / A[c][c]] for u, v in zip(A[q], A[c])]
    got = [[y / A[k][k] for y in A[k][m:]] for k in range(m)]
    return [({x: got[no[x]][j] for x in free}, [got[k][j] for k in range(len(links))]) for j in range(len(cases))]
class Group:
    """Free nets joined by links, each supply at one voltage. A bound is a list of rows: every end of every range, every set of diodes that can
    conduct together; the truth lies in each bound. An output is some resistance to its supply or ground; if none is loaded too much (`over`) or
    pushed, they also stand in their stated drops. Below the first current of its table a diode is a wire (`zero`), and a source of it (`cur`)."""
    def __init__(self, free, links, volt, drops, leak, roof, tops, stops):
        self.args, self.memo, self.bounds, self.stops, self.drops = (free, volt, leak, roof, tops), {}, [], stops, drops
        outs = [l for l in links if l.id in drops]
        released = [[l for l in links if l not in off] for k in range(len(outs) + 1) for off in combinations(outs, k)]
        self.raw = [self.bound(released, {}, stops[0])] + [self.bound([links], drops, stops[1])] * bool(outs)
    def choose(self):
        """once every end is solved: drop the rows in which a diode is open that always conducts; take the stated drops, if they hold"""
        self.bounds = [[r for r in rows if r.shut <= stops[""] | stops["zero"] & stops["cur"]] or rows for rows, stops in zip(self.raw, self.stops)]
        exact, self.bounds = self.bounds[1:], self.bounds[:1]
        amps = [(*self.span(("I", l), lambda r: r.I.get(l, NO)), *x[2:]) for l, x in self.drops.items()]
        self.over = any(hi > max(leaks, most) for lo, hi, leaks, most in amps)
        self.bounds, self.memo = self.bounds + exact * (not self.over and all(lo >= -leaks for lo, _, leaks, _ in amps)), {}
    def bound(self, shapes, drops, stops):
        (free, volt, leak, roof, tops), rows = self.args, []
        for links in shapes:
            wires, dio = [l for l in links if l.r], [l for l in links if l.vf]
            for us in product(*[[None, *sorted(set(l.vf))] + ["zero", "cur"] * (l.start > 0) for l in dio]):
                on, src = [l for l, u in zip(dio, us) if u not in (None, "cur")], [l for l, u in zip(dio, us) if u == "cur"]
                kind, held = "cur" if src else "zero" if "zero" in us else "", reach(set(volt), wires + on)
                if src and "zero" in us or any(x not in held for l in on + src for x in (l.a, l.b)): continue
                hold, use = [n for n in free if n in held], [l for l in wires if l.a in held]
                loose = list({frozenset(reach({n}, wires + on)) for n in free if n not in held})      # nets that float together
                falls = [sorted(set(drops.get(l.id, (NO,))[:2])) for l in use] + [[NO if u == "zero" else u] for l, u in zip(dio, us) if l in on]
                cases = list(product(*falls, *[[x + sum(l.start * ((l.b == n) - (l.a == n)) for l in src) for x in {*leak[n]}] for n in hold]))
                for rs in product(*[sorted(set(l.r)) for l in use]):
                    for V, I in solve(hold, [(l.a, l.b, r) for l, r in zip(use + on, rs + (NO,) * len(on))], volt, cases):
                        I = dict(zip([l.id for l in use + on], I)); back = [l.id for l in on if I[l.id] <= 0]
                        stops[kind] |= set(back) if len(back) == 1 else set()      # it alone would carry current backwards: it can be open
                        for zs in product(*[{NO, *(tops[n] for n in some)} for some in loose]) if not back else ():
                            rows.append(Rec(I={**I, **{l.id: l.start for l in src}}, V={**volt, **V, **{n: z for some, z in zip(loose, zs) for n in some}},
                                            kind=kind, shut={l.id for l, u in zip(dio, us) if u is None and l.kind == "diode"}))
        return rows
    def span(self, key, f):                                          # the lowest and the highest value
        self.bounds or self.choose()
        if key not in self.memo:
            ends = []
            for rows in self.bounds:
                got, zero, cur = [[f(r) for r in rows if r.kind == k] for k in ("", "zero", "cur")]
                got, zero, cur = got or zero or cur, zero or got or cur, cur or zero or got
                ends.append((min(min(got), max(min(zero), min(cur))), max(max(got), min(max(zero), max(cur)))))
            top = self.args[3] if key[0] in ("V", "D") else HUGE ** 2     # no net above the highest supply at its group, nor below ground
            self.memo[key] = tuple(min(max(x, NO if key[0] == "V" else -top), top) for x in (max(x for x, _ in ends), min(x for _, x in ends)))
        return self.memo[key]
class Judge:
    """every settled state of a board: what is broken, which fact is missing, the range of each net, the load of each supply"""
    def __init__(self, b):
        self.b, self.memo, self.stops, self.order, pins = b, {}, {}, list(b.sup.values()), [p for ps in b.at.values() for p in ps]
        self.lack, self.range, self.high, sets, gates = set(), defaultdict(lambda: defaultdict(list)), {}, [frozenset()], {p.n.split(".")[0] for p in pins}
        [self.need(r, k) for r in b.all + [Rec(n=n, kind="level") for n in b.safe if not any(p.vil for p in b.at[n])]       # level: nobody states it
            for k in " ".join(FACTS.get(x, "") for x in (r.kind, r.kind + " switched" * bool(r.switched), *(r.uses or ()))).split()]
        for s, t in [(b.sup[a], b.sup[c]) for d in self.order if d.kind == "diodes" for a, c in product(d.src, d.src) if b.sup[a].v and b.sup[c].v]:
            s.v += tuple(y for y in t.v[:2] if s.v[0] < y < s.v[1])  # where the other source takes over, inside its range
        self.quiet, self.taken = sum((p.leak or NO for p in pins), NO), {p.sup for p in b.part.values() if p.i and p.i[1]}      # where a part takes a current
        [self.taken.update(s.src) for s in reversed(self.order) if s.kind[0] in "lb" or s.kind == "via" and not s.switched and s.n in self.taken]
        self.keys = {(l.id, n) for l in b.links if l.kind == "contact" and l.n not in gates for x in (l.a, l.b) for n in b.near.get(x, ())}      # a key
        self.sums = [(n, kind, x) for n, p in b.part.items() for kind, x in (("low", p.most), ("high", p.most), ("clamp", p.inj)) if x is not None]
        for s in self.order:                                         # sets: the supplies that can be on together
            self.high[s.n] = s.v[1] if s.v else max(self.high[a] for a in s.src)
            sets = [x for on in sets for fed in [s.kind == "port" or (any if s.kind == "diodes" else all)(a in on for a in s.src)]
                    for x in [on | {s.n}] * fed + [on] * (not fed or s.kind == "port" or s.switched)]
        for _ in range(1 + any(s.kind == "via" for s in self.order)):      # its voltage falls by its resistance times its load: so all is done twice
            self.fall = {s.n: s.r[1] * min(s.i or NO, max(sum(self.range["load", s.n].values(), []) or [s.i or NO])) for s in self.order if s.kind == "via"}
            self.bad, self.range, self.reads = {}, defaultdict(lambda: defaultdict(list)), defaultdict(lambda: (set(), set()))
            for self.on in sets: self.where = self.base = "on: " + (" ".join(sorted(self.on)) or "nothing"); self.state()
            for self.where, (n, key, _), (shut, open_) in [("every state", *x) for x in self.reads.items()]:       # a key that changes nothing: a wrong pull
                self.over("C50302", n, shut == open_ in ({(True, False)}, {(False, True)}), 0, text="the same level with %s open and closed" % key)
        for (name, _, op, x), self.where, got in [(r, *y) for r in b.require for y in self.range["net" if r[1][-2:] == ".v" else "load", r[1][:-2]].items()]:
            self.over("C53732", name, max(got) if op == "<=" else min(got), num(x), x[-1], 1 if op == "<=" else -1)
    def over(self, code, who, x, limit, unit="", sign=1, text=None):  # x must not lie above the limit (sign -1: below)
        if limit is not None and sign * (x - limit) > self.bad.get((code, who), (0,))[0]:
            self.bad[code, who] = (sign * (x - limit), text or ("nothing limits the current" if unit == "A" and x > HUGE else "%s %s %s" % (
                show(x, unit, sign > 0), "over" if sign > 0 else "under", show(limit, unit, sign < 0))), self.where)
    def need(self, r, fact):                                         # the number, or a row that says it is missing
        return self.lack.update([(CODE.get(fact, "C50601"), "%s.%s" % (r.n, fact))] * (getattr(r, fact) is None)) or getattr(r, fact)
    def state(self):
        """one set of supplies: which outputs meet on a net, which supplies belong together, and all that follows"""
        self.live, over = lambda p: p.part.sup is None or p.part.sup in self.on, self.b.over
        for n, uses in [(n, uses) for n, pins in self.b.at.items() for uses in product(*[[(p, u) for u in p.uses] for p in pins])]:
            act, fixed = [(p, u) for p, u in uses if u not in ("in", "analog") and self.live(p)], n in self.b.fixed
            wrong = (n in self.b.drain) == (push := any(u != "od" for _, u in act)) and not fixed       # only open-drain outputs, or none, against its word
            bad = act and (fixed or wrong or push and any(not {p.cs, q.cs} <= {*over} or over[p.cs] & over[q.cs] for (p, _), (q, _) in combinations(act, 2)))
            self.over("C50303" if wrong else "C50301", n, bool(bad), 0, text="driven by " + " and ".join(p.n for p, _ in act[:2]))
        [self.over("C52101", who, len({s in self.on for s in sup}), 1, text="only some of %s on" % " ".join(sup)) for who, *sup in self.b.group]
        self.path = {"gnd": NO}                                      # the way from a net or a supply that is off to ground through resistors, in ohms
        [self.path.update({y: min(self.path.get(y, HUGE), self.path[x] + l.r[1])}) for _ in self.b.links for l in self.b.links if l.kind == "res"
         for x, y in ((l.a, l.b), (l.b, l.a)) if x in self.path and y not in self.on]
        self.work, self.seen, fed, more = [(nets, links, list(self.ways(nets, links))) for nets, links in self.b.clusters], {}, {}, True
        while more:                                                  # fed: how high a supply that is off can be lifted; what grows again has no limit
            fed.update(more := {s: HUGE if s in fed else x for s, x in self.sweep(fed).items() if x > fed.get(s, 0)})
        self.rise(fed)
        for (n, who, level, safe, push, self.where), (low, high, lo, hi) in self.seen.items():
            x, text = low if level == "low" else high if level else min(low, high), "%s..=%s at %s" % (show(-lo, "V", False), show(hi, "V"), who)
            self.over("C50201" if safe or not (push or level or n in self.b.drain) else "C50801" if push else "C50302", n, x, 0, text=text)
    def rise(self, fed):
        """while supplies rise: a part whose output a net keeps off reads that level from the least supply at which it works, if no program drives the net"""
        keep = [(w, n, p) for w in self.work for n in w[0] for p in self.b.at[n] if p.vih and p.vil and p.part.sup and self.live(p)
                and any(q.cs == n and q.part is p.part for q in self.b.all)]
        self.on |= {"rising"}                                        # circuits of their own
        for (nets, links, ways), n, p in keep:
            lost = {l.id for l in links if l.kind == "pull" for q in [l.pin.part] if q is not p.part and
                    (q.sup != p.part.sup or not q.low or q.low > (p.part.low or 0))}
            more = ways + [Rec(on=w.on - lost, name=w.name + "; pulls not there yet", asks=w.asks) for w in ways if w.on & lost]      # below its least supply
            some = [(volt, x, self.circuit(nets, links, way, volt)[0], self.base + way.name + "; supplies rise") for volt in self.rising(p.part, fed)
                    for way in more for q, x, safe in way.asks[n][2] if q is p and safe]
            for volt, x, g, self.where in some:
                (lo, hi), s = g.span(("V", n), lambda r: r.V[n]), volt[p.part.sup]; miss = p.vih(s) - lo if x == "high" else hi - p.vil(s)
                if (miss > 0 or x == "high" and not s) and self.need(p.part, "low") is not None:
                    self.over("C50201", n, miss, 0, text="%s..=%s at %s with %s at %s" % (show(lo, "V", False), show(hi, "V"), p.n, p.part.sup, show(s, "V")))
        self.on -= {"rising"}
    def rising(self, part, fed):
        """the supply of a part from its least on, each one in front of it no lower, for a boost no lower than it needs; any other one from 0 V on"""
        out, chain = [{"gnd": NO, "=gnd": NO}], {part.sup: None}     # chain: the supplies in front of it, each with the one behind it
        for s in reversed(self.order):
            chain.update({s.n: c for c in self.order if s.n in self.on & {*c.src} and c.n in chain and (not c.vf or len(self.on & {*c.src}) == 1)})
            c, top = chain.get(s.n), self.high[s.n] if s.n in self.on else min(self.high[s.n], fed.get(s.n, NO))
            least = lambda v: part.low or NO if s.n == part.sup else NO if not c else (getattr(c, "in") or (NO,))[0] if c.eta and not c.duty else v[c.n]
            out = [{**v, s.n: y, "=" + s.n: y} for v in out for y in {min(least(v), top), top}] if s.n != part.sup or least({}) <= top else []
        return out
    def ways(self, nets, links):
        """every position of the pins, contacts and wipers of a cluster: its name, the links in it, and what each net asks for.
        A pin of a processor is as the reset left it (it waits), or as the board says, each for itself."""
        pins, far = [p for n in nets for p in self.b.at[n]], {x for l in links if l.kind in ("res", "pull", "diode") for x in (l.a, l.b)}
        self.up = far & self.on or not far & {*self.b.sup}           # whether a supply at the far end of the pulls is on, or there is none
        for uses in product(*[p.uses for p in pins]):
            could, every = {}, [[("", [l], None) for l in links if l.n == n] for n in {l.n for l in links if l.kind == "wiper"}]
            for p, p.use in zip(pins, uses):                         # could: from which net a program can drive, by which pin or transistor
                name, own, acts = p.n + (" as " + p.use) * (len(p.uses) > 1), [l for l in links if l.pin is p], p.use not in ("in", "analog")
                start, later = [[l for l in own if l.kind == "pull" and l.n.endswith("0") == x] for x in (True, False)]
                could.update({p: p.net} if acts and p.part.program else {})
                held = [] if p.part.program and p.use in ("out", "aout") else later      # a processor has its pull only while the pin reads
                some = [((name + " " + l.kind) * (p.use != "aout"), [l] + held, None) for l in own if acts and l.kind in ("low", "high")[:1 + (p.use != "od")]]
                some += [(name + " off" if acts else "", later, None)] * (p.use not in ("out", "aout"))
                some += [(name + " without its pull", [], None)] * bool(p.part.program and p.use == "analog" and later)
                some += [(name + " waits", start, p)] * bool(p.part.program and (acts or start or later))
                every.append(some if self.live(p) else [("", [], p)] + [(name + " pulls", later, p)] * bool(later and not p.part.program))
            for l in [l for l in links if l.kind == "contact"]:
                ruled = any(p.part.program and {*p.uses} - {"in", "analog"} for m in self.b.over.get(self.b.gate.get(l.n), ()) for p in self.b.at[m])
                could.update({l: self.b.gate[l.n]} if ruled else {})
                every.append([(l.n + " waits", [], l)] * ruled + [(l.n + " open", [], None), (l.n + " closed", [l], None)])
            for k, way in enumerate(product(*every)):
                on, waits = [l for w in way for l in w[1]], {w[2] for w in way}
                now = [(l.pin.net, l.kind if l.pin.use != "aout" else None) for l in on if l.kind in ("low", "high")]
                both = any(len({l.n for l in on if l.kind == "contact"} & {*some}) > 1 for some in self.b.apart)
                if k == 0 or len(now) == len(dict(now)) and not both:    # one output at a time: two that meet are refused, or a select releases one
                    yield Rec(on={l.id for l in on}, name="".join("; " + w[0] for w in way if w[0]),
                              asks={n: self.claims(n, dict(now), {*could.values()}, {m for x, m in could.items() if x not in waits}, waits) for n in nets})
    def claims(self, n, now, could, drives, waits):
        """the inputs that hear a net; whether an output drives it; and who needs which level: (pin, low or high or None: any of the two, safe)"""
        pins, over, safe, driven = self.b.at[n], self.b.over[n], self.b.safe.get(n, ()), self.b.over[n] & drives
        hear, push = [p for p in pins if p.vil and n not in self.b.away and p.use not in ("out", "analog", "aout")], bool(over & {*now})
        free = over & could and not driven or not push and any(p.use == "tri" for m in over for p in self.b.at[m])
        near = [now[m] for m in self.b.near[n] if m in now]          # an input reads what the output on its net gives, or the one behind resistors
        only = {u for m in self.b.near[n] for p in self.b.at[m] for u in p.uses} - {"in", "analog"} == {"od"}       # released, such a line is high
        level = now.get(n, near[0] if len(near) == 1 else "high" if only and self.up and not push else None)
        return hear, push, [(p, x, True) for x in safe for p in pins if not driven and p.vil and p.vih and self.live(p)] + [
            (p, level, False) for p in hear if p.vih and self.live(p) and not free and p not in waits]
    def volts(self, fed):                                            # each supply at both ends; one that is off at 0 V, and as high as it can be lifted
        out = [{"gnd": NO, "=gnd": NO}]
        for s in sorted(self.order, key=lambda s: s.n not in self.on):
            ends = lambda v, x: (NO, min(self.high[s.n] if s.n in self.taken else HUGE, max(v.values()), fed.get(s.n, NO))) if s.n not in self.on else s.v or (
                max(NO, x - (s.vf[1] if s.vf else self.fall[s.n])), x)
            out = [{**v, s.n: y, "=" + s.n: y} for v in out for y in sorted({*ends(v, max([v[a] for a in s.src if a in self.on] or [NO]))})]
        return out
    def sweep(self, fed):                                            # one pass over the voltages of the supplies; how high each one can be lifted
        more, ends = {}, self.volts(fed)
        [self.circuit(nets, links, way, volt) for volt in ends for nets, links, ways in self.work for way in ways]      # all of them before the first range
        for volt in ends:
            self.share, self.least = {s: [{s: F(1)} for _ in range(3)] for s in self.b.sup}, {}
            for s in reversed(self.order):                           # what a supply gives, least and most, of a current behind it
                for a in self.on & {*s.src} if s.n in self.on else ():
                    ratio = volt[s.n] / volt[a] if volt[a] else NO
                    times = self.least[a, s.n], _ = (ratio, ratio / s.eta) if s.eta else (len(self.on & {*s.src}) == 1, ratio <= 1) if s.vf else (1, 1)
                    [m.update({x: m.get(x, 0) + w * k for x, w in y.items()}) for m, y, k in zip(self.share[a][1:], self.share[s.n][1:], times)]
            flow = {**{x[:2]: [NO] * 3 for x in self.sums}, **{s: [-sum(x * self.leaks(y, (), self.b.at[y], volt, NO)[k < 2] for y, x in w.items())
                                                                   for k, w in enumerate(share)] for s, share in self.share.items()}}
            for nets, links, ways in self.work:
                got = [self.scene(nets, links, way, volt) for way in ways]
                flow = {s: [x + (min, min, max)[k](g[s][k] for g in got) for k, x in enumerate(f)] for s, f in flow.items()}
            for mode in {"i"} | {m for p in self.b.part.values() for m, x in p.__dict__.items() if isinstance(x, tuple)}:
                self.supplies(volt, flow, mode, more)
            [self.pin(p, volt[n], volt[n], volt) for n in ("gnd", *self.on) for p in self.b.at[n]]
        return more
    def leaks(self, n, off, pins, volt, top):
        """the least and the most current that leaks into a net: through its pins, and through parts that block, from a net that can be higher"""
        up = [l.leak for l in off for x, y in l.seep if y == n and volt.get(x, top) > volt.get(n, 0)] + [p.leak or NO for p in pins if self.live(p) and self.on]
        return -sum([p.leak or NO for p in pins] + [l.leak for l in off for x, _ in l.seep if x == n], NO), sum(up, NO)
    def circuit(self, nets, links, way, volt):
        """one cluster in one position, the supplies at one end each: its group, and the leakage of its nets"""
        act = [l for l in links if l.id in way.on or l.kind in ("res", "diode", "tie")]
        tops = {n: max([NO] + [volt[p.part.sup] if p.part.sup else max(volt.values()) for p in self.b.at[n] if self.live(p)]) for n in nets}
        roof = max([NO, *tops.values()] + [volt[x] for l in links for x in (l.a, l.b) if x in volt])
        act, shut = act + [l for l in links if l.kind == "clamp" and roof > volt[l.b] + l.vf[0]], [l for l in links if l.leak and l.id not in way.on]
        leak = {n: self.leaks(n, shut, self.b.at[n] if n in nets else (), volt, roof) for n in (*nets, *(x for l in shut for x in (l.a, l.b)))}
        key = (tuple(l.id for l in act), tuple(volt[x] for l in act for x in (l.a, l.b) if x in volt), *tops.items(), *leak.items(), self.on, roof)
        if key not in self.memo:
            fall = lambda p, s, low: (p.vol(s) if p.vol else NO) if low else max(NO, s - p.voh(s)) if p.voh else NO
            drops = {l.id: (NO, fall(p, volt.get(p.part.sup, NO), l.kind == "low"), sum(max(map(abs, leak[n])) for n in nets), HUGE ** 2 if y is None else y)
                     for l in act if l.kind in ("low", "high") for p in [l.pin] for y in [p.iol if l.kind == "low" else p.ioh]}
            stops = self.stops.setdefault((self.on, nets, way.name), (defaultdict(set), defaultdict(set)))      # one for all ends of a position
            self.memo[key] = Group(nets, act, volt, drops, leak, roof, tops, stops), act, leak, roof
        return self.memo[key]
    def scene(self, nets, links, way, volt):
        """the ranges of one cluster in one position; gives what flows out of each supply, nothing into the highest, and the sums for a part"""
        self.where, (g, act, leak, roof) = self.base + way.name, self.circuit(nets, links, way, volt)
        for n in nets:
            lo, hi = g.span(("V", n), lambda r: r.V[n]); self.range["net", n][self.base] += (lo, hi)
            for p in self.b.at[n]: self.pin(p, lo, hi, volt, g, next((l for l in act if l.kind == "clamp" and l.pin is p), None))
            for q, level, safe in way.asks[n][2] * (not g.over):     # how far an input misses low and high, at worst over all ends
                s, key = volt.get(q.part.sup, NO), (n, q.n, level, safe, way.asks[n][1], self.where); new = (hi - q.vil(s), q.vih(s) - lo, -lo, hi)
                self.seen[key] = tuple(map(max, new, self.seen.get(key, new)))
                [self.reads[n, l.n, q.n][l.id not in way.on].add((new[0] <= 0, new[1] <= 0)) for l in links if (l.id, n) in self.keys]
        [self.wire(l, g, way) for l in links]
        total = lambda key, f: g.span(key, lambda r, some=[(l.id, f(l)) for l in act if f(l)]: sum(x * r.I.get(l, NO) for l, x in some))
        out = lambda w, k: total(("out", *w.items()), lambda l: w.get(l.a, 0) - w.get(l.b, 0))[k == 2] - sum(leak[y][k < 2] * w[y] for y in w if y in leak)
        return {**{s: [max(out(w, k), NO if k == 0 and roof <= volt[s] else -HUGE ** 2) for k, w in enumerate(share)] for s, share in self.share.items()},
                **{(p, kind): [NO, NO, total((p, kind), lambda l: l.kind == kind and l.pin.part.n == p)[1]] for p, kind, _ in self.sums}}
    def pin(self, p, lo, hi, volt, g=None, clamp=None):              # a voltage inside its limits; above them a current that the part stands
        s, amps = volt.get(p.part.sup, NO), g.span(("I", clamp.id), lambda r: r.I.get(clamp.id, NO))[1] if clamp and p.inj is not None else None
        self.over("C50501", p.n, *((hi, p.max(s) if p.max else None, "V") if amps is None else (amps, p.inj, "A")))
        self.over("C50501", p.n, lo, p.min(s) if p.min else None, "V", -1)
    def wire(self, l, g, way):
        """voltage, current and power of one part, or the current of an output, whose level holds up to a stated current"""
        (lo, hi), (back, amps) = g.span(("D", l.id), lambda r: r.V[l.a] - r.V[l.b]), g.span(("I", l.id), lambda r: r.I.get(l.id, NO))
        if l.kind in ("low", "high") and l.id in way.on and amps <= HUGE:
            p, stated = l.pin, l.pin.iol if l.kind == "low" else l.pin.ioh
            read, heard = [any(x[k] and p.net in self.b.over[n] for n, x in way.asks.items()) and "aout" not in p.uses for k in (2, 0)]
            self.over("C50302" if p.net in self.b.drain else "C50801", p.net, amps, stated if read else None, "A")
            self.over("C50601", p.n, amps, p.imax or (None if heard else stated), "A")
        elif l.kind in ("res", "diode", "contact", "cap", "wiper"):
            self.range["part", l.n][self.base] += back, amps; self.over("C50601", l.n, max(-back, amps), F(HUGE) if l.i is None else l.i, "A")
            self.over("C50501", l.n, hi, None if l.kind == "diode" else l.v, "V"); self.over("C50501", l.n, -lo, l.v if l.vr is None else l.vr, "V")
            r = l.track or l                                         # what a wiper carries burns in the track, beside its own current
            watt = max(-lo, hi) * max(-back, amps) + (g.span("track", lambda x: (x.V[r.a] - x.V[r.b]) ** 2 / r.r[0])[1] if l.track else 0)
            self.over("C50701", r.n, watt, None if r.kind not in ("res", "wiper") or watt > HUGE else r.p if watt <= SMALL else self.need(r, "p"), "W")
    def supplies(self, volt, flow, mode, fed):
        """all that hangs on each supply, and on those behind it; `fed` gets how high each one that is off can be lifted"""
        self.where, parts = self.base, [(p.sup, getattr(p, mode) or p.i or (NO, NO)) for p in self.b.part.values()] + [
            (s.src[0], (NO, x)) for s in self.order for x in [s.q if s.n in self.on else s.ir] if x and s.src[0] in self.on]
        least, most = [{s: sum((x[k] for n, x in parts if n == s), NO) for s in volt} for k in (0, 1)]
        for n, kind, limit in self.sums:                             # a part as a whole: its supply pins, its ground pins, and what it takes beyond limits
            own = max(getattr(self.b.part[n], mode) or self.b.part[n].i or (NO,)) if kind != "clamp" and self.b.part[n].sup in self.on else NO
            self.over("C50501" if kind == "clamp" else "C50601", n, flow[n, kind][2] + own if flow[n, kind][2] < HUGE else NO, limit, "A")
        low, into = dict(least), dict.fromkeys(volt, NO)             # what leaves a supply at least: a regulator or a diode gives nothing back
        for s in reversed(self.order):
            v, u, (own, few, hi) = volt[s.n], max([volt[a] for a in s.src] or [NO]), flow[s.n]
            back = sum(x.ir or NO for x in self.order if x.vf and s.n in x.src and x.n in self.on and v < volt[x.n])      # through the diodes behind it
            low[s.n] = max(low[s.n] + own, few + sum(w * least[x] for x, w in self.share[s.n][1].items())) - back
            load = max(NO, hi + sum(w * most[x] for x, w in self.share[s.n][2].items()))
            for a in self.on & {*s.src} if s.n in self.on else (): low[a] += self.least[a, s.n] * max(low[s.n], NO if s.kind != "via" else low[s.n])
            into[s.n] += back - own + (s.ir or NO) * bool(self.on & {*s.src})     # and through an open switch before it
            into.update({a: into[a] + max(NO, into[s.n]) for a in s.src if s.n not in self.on and not s.vf and not s.blocks})      # it goes on into its source
            if s.n not in self.on and into[s.n] < HUGE:              # what the pins leak lifts no supply on which a part takes it, and needs no number
                lifts, way = into[s.n] > self.quiet, self.path.get(s.n)
                fed[s.n] = max(fed.get(s.n, NO), NO if s.n in self.taken and not lifts else HUGE if way is None else max(NO, into[s.n]) * way)
                self.over("C50401", s.n, into[s.n], None if v else self.need(Rec(n=s.n, leak_allowed=s.leak), "leak_allowed") if lifts else s.leak, "A")
            if s.n not in self.on or max(load, -low[s.n]) > HUGE: continue    # the part that lets so much through is named
            [self.range[kind, s.n][self.base].extend(x) for kind, x in (("load", (low[s.n], load)), ("net", (v,)))]; self.over("C50601", s.n, load, s.i, "A")
            if s.kind == "port" or s.kind != "via" and v == (s.v[1] if s.v else u):      # a regulator that is pushed stands at its upper end
                self.over("C50401", s.n, -low[s.n], s.sink if s.sink is not None or -low[s.n] <= self.quiet else
                          self.need(Rec(n=s.n), "i_sink") if s.kind == "port" else NO, "A")
            self.over("C50501", s.n, v - min([volt[a] for a in s.src] or [v]), s.vr, "V")
            if s.v and s.src:                                        # a regulator: what its input has to be
                (floor, top), gives = getattr(s, "in") or (None, None), u - s.drop if s.drop is not None else u * s.duty if s.duty else None
                [self.over("C53116", s.n, *x) for x in ((u, top, "V", 1), (u, floor, "V", -1), (v, gives, "V", 1), (u, {"boost": v}.get(s.kind), "V", 1))]
                watt = (u - s.v[0]) * load + u * (s.q or 0) if s.kind == "linear" else NO
                self.over("C50701", s.n, watt, s.p if watt <= SMALL else self.need(s, "p"), "W")
def report(b, short=False, states=False):
    """the ranges over all states, then for each state if asked, then what is broken, then which fact is missing"""
    j, out = Judge(b), []
    for where in [""] * (not short) + list(dict.fromkeys(w for x in j.range.values() for w in x)) * states:
        some = [(kind, n, x.get(where, []) if where else sum(x.values(), []), "AV"[kind == "net"]) for (kind, n), x in sorted(j.range.items())]
        out += [where] * bool(where) + ["%s %s %s..=%s" % (kind, n, show(min(x), unit, False), show(max(x), unit)) for kind, n, x, unit in some if x]
    bad = ["broken %s %s: %s%s" % (*k, x[1], "" if short else "  [%s]" % x[2]) for k, x in sorted(j.bad.items())
           if not any(c == k[0] and who.startswith(k[1] + ".") for c, who in j.bad)]       # a pin that is too much alone says it better than its part
    return out + (bad + ["open %s %s" % k for k in sorted(j.lack)] or ["holds"])
def main():
    check, states = "--check" in sys.argv, "--states" in sys.argv
    text = re.sub(r"[ \t]*#.*", "", open(sys.argv[-1]).read()) if len(sys.argv) == 2 + check + states else sys.exit(__doc__)
    every = [[line for line in board.splitlines() if line.strip()] for board in re.split(r"\n\s*\n", text) if board.strip()]
    out = [b * check + g for b in every for g in [report(read(b), check, states)] if not check or g != [x[1:].strip() for x in b if x[0] == "="]]
    sys.exit(print("\n".join("\n".join(g) + "\n" for g in out) + "%d boards, %d differ" % (len(every), len(out)) * check) or check and bool(out))
main() if __name__ == "__main__" else None
