#!/usr/bin/env python3
"""Compares modes.py with modes_run.c on random programs, then lets the tick come late and asks modes_run.c what goes wrong.
With a tick in time both have to give the same changes and the same releases. With one that is up to 0.99 ticks late the moments differ, but
nothing may go wrong: see the letters in modes_run.c. Where the table of response times (`fits`) says that every release is in time with all
contexts of all modes, none may be late, however the modes change.

usage: python3 -I modes_attack.py <seed> <programs> [wrong version of modes.py]
The binary: gcc -O2 -o modes_run modes_run.c, beside this file or at $MODES_RUN.
"""
import collections
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
KINDS = ["every", "event", "edge"]


def load(path, name="modes_under_test"):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def show(t):
    return ("%d.%02d" % divmod(t, 100)).rstrip("0").rstrip(".")


def make(r):
    """a program as text"""
    names, busy, lines = ["a", "b", "c", "d", "e"][:r.choice([1, 2, 2, 3, 3, 4, 5])], 0.0, []
    load_most, kinds = r.choice([.5, .8, .95, 1.3]), {}
    mix, same = r.choice([["every", "every", "every", "event", "edge"], ["every", "event", "edge"], ["every", "edge"]]), r.random() < .2
    for name in names:
        kind = kinds[name] = r.choice(mix)
        period = r.choice([1, 1, 2, 3, 4, 5, 8, 12]) * 100
        if kind != "every" and r.random() < .5:
            period = r.randrange(50, 900)
        deadline = min(period, 100) if same else r.choice([period, period, r.randrange(max(10, period // 4), period + 1)])
        time = max(2, min(deadline, int(period * r.uniform(.02, .7) * r.choice([1, 1, .2]))))
        if kind == "edge":
            time = max(2, min(time, r.choice([r.randrange(2, 20), r.randrange(2, 120)])))
        if busy + time / period > load_most:
            time = max(2, int(period * .03))
        busy += time / period
        head = {"every": "every %s %s", "event": "event %s x%s spacing %s", "edge": "edge %s spacing %s"}[kind]
        head = head % ((name, name, show(period)) if kind == "event" else (name, show(period)))
        lines.append((name, kind, time, "%s deadline %s time %s" % (head, show(deadline), show(time))))
    if r.random() < .15:                                                        # a quick task, and a slow one for which a change waits long
        names, kinds, period = ["a", "b"], {"a": "every", "b": "every"}, r.randrange(6, 15)
        times = r.randrange(2, 40), r.randrange(200, period * 50)
        lines = [("a", "every", times[0], "every a 1 deadline 1 time %s" % show(times[0])),
                 ("b", "every", times[1], "every b %d deadline %d time %s" % (period, period, show(times[1])))]
    elif r.random() < .1:                                                       # handlers that are in each other's way
        names, lines, deadline = ["a", "b"], [], r.randrange(100, 200)
        kinds = {"a": "edge", "b": "edge"}
        for name in names:
            period, time = r.randrange(200, 500), r.randrange(30, 99)
            lines.append((name, "edge", time, "edge %s spacing %s deadline %s time %s" % (
                name, show(period), show(r.choice([deadline, r.randrange(100, 200)])), show(time))))
    modes = ["m%d" % k for k in range(r.choice([2, 2, 3, 3, 4]))]
    events = ["go", "back", "lost"][:r.choice([1, 2, 2, 3])]
    out = [x[3] for x in lines]
    for name, kind, time, _ in lines:
        for _ in range(r.choice([0, 0, 0, 1, 1, 2])):
            what = r.choice(events + ["x" + n for n in names if kinds[n] == "event"])
            out.append("signal %s %d %s %s" % (name, r.randrange(1, 9), show(r.randrange(1, time + 1)), what))
    for m in modes:
        stops = [n for n in names if r.random() < (.2 if m == "m0" else .5)]
        on = [(e, r.choice([x for x in modes if x != m])) for e in r.sample(events, r.randrange(1, len(events) + 1))]
        parts = (["stops " + " ".join(stops)] if stops else []) + ["on %s %s" % x for x in on]
        out.append("mode %s: %s" % (m, "; ".join(parts)))
    for name in names:                                                          # variables that the entry of a mode fills
        if r.random() < .4:
            out.append("fill %s %s" % (name, " ".join(r.sample(modes, r.randrange(1, len(modes) + 1)))))
    until = r.choice([12, 20, 30, 45])
    sources = events * r.choice([1, 1, 2]) + [n for n in names if kinds[n] == "edge"] * 2 + ["x" + n for n in names if kinds[n] == "event"] * 2
    moments, t = [], 0
    while True:
        t += r.choice([r.randrange(1, 60), r.randrange(1, 400), r.randrange(100, 900)])
        if t >= until * 100:
            break
        moments.append("%s %s" % (show(t), r.choice(sources)))
    edges = [n for n in names if kinds[n] == "edge"]
    if edges and r.random() < .5:                                               # a loose wire: one edge after the other
        t, wire = r.randrange(1, until * 50), r.choice(edges)
        for _ in range(r.randrange(5, 40)):
            t += r.randrange(2, r.choice([20, 60, 120]))
            if t < until * 100:
                moments.append("%s %s" % (show(t), wire))
    if moments:
        out.append("at " + " ".join(sorted(moments, key=lambda x: float(x.split()[0]))))
    return "\n".join(out + ["until %d" % until])


def fits(p, late):
    """the table of chapter 12 with every context of every mode; equal levels count as higher ones"""
    for c in p.contexts:
        above, w = [x for x in p.contexts if x is not c and x.level >= c.level], c.time
        while True:
            new = c.time + sum(-(-(w + late) // x.period) * x.time for x in above)
            if new + late > c.deadline:
                return False
            if new == w:
                break
            w = new
    return True


def numbers(p, late, seed):
    ids = {}
    for _, _, on in p.modes:
        for e, _ in on:
            ids.setdefault(e, len(ids))
    for c in p.contexts:
        ids.setdefault(c.source, len(ids)) if c.source else None
    known = [(n, k) for (n, k) in p.signals]
    out = [len(p.contexts), len(p.modes), sum(s in ids for _, s in p.outside), p.until, late, seed, int(fits(p, late))]
    for c in p.contexts:
        sig = [(k, m, ids[e]) for (n, k) in known if n == c.name for m, e in p.signals[n, k] if e in ids]
        out += [KINDS.index(c.kind), c.period, c.deadline, c.time, ids.get(c.source, -1), len(sig)] + [x for s in sig for x in s]
    order = [m[0] for m in p.modes]
    for name, stops, on in p.modes:
        out += [sum(1 << k for k, c in enumerate(p.contexts) if c.name in stops), sum(1 << k for k, c in enumerate(p.contexts) if name in p.fills.get(c.name, ()))]
        out += [len(on)] + [x for e, m in on for x in (ids[e], order.index(m))]
    for t, s in p.outside:
        out += [t, ids[s]] if s in ids else []
    return " ".join(map(str, out))


def run(programs, wrong=0):
    """programs: lines of numbers; what modes_run says to each"""
    binary = os.environ.get("MODES_RUN") or os.path.join(HERE, "modes_run")
    got = subprocess.run([binary, str(wrong)], input="\n".join(programs) + "\n", capture_output=True, text=True)
    lines = got.stdout.splitlines()
    assert len(lines) == len(programs), (len(lines), len(programs), got.stderr[:200])
    return [line.partition(" ")[::2] for line in lines]


def raw(m, p):
    x, order = m.Machine(p), [q[0] for q in p.modes]
    return " ".join("%d %d" % (at, order.index(name)) for at, name in x.changes) + "".join(" |" + "".join(" %d" % t for t in x.begun[c.name]) + " /" + "".join(" %d" % t for t in x.filled[c.name]) for c in p.contexts)


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    m = load(sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "modes.py"))
    r, count, bad = random.Random(int(sys.argv[1])), collections.Counter(), 0
    left = int(sys.argv[2])
    while left > 0:
        texts = [make(r) for _ in range(min(left, 5000))]
        left -= len(texts)
        ps = [m.Program(t) for t in texts]
        for text, p, (letters, trace) in zip(texts, ps, run([numbers(p, 0, 0) for p in ps])):
            got = raw(m, p)
            count["programs"] += 1
            count["changes"] += trace.partition("|")[0].count(" ") // 2 - 1
            count["in time by the table"] += fits(p, 0)
            count["releases that fill"] += sum(len(x.split()) for x in "|".join(y.partition("/")[2] for y in trace.split("|")[1:]).split("|"))
            if letters != "-" or got.strip() != trace.strip():
                bad += 1
                if bad <= 3:
                    print("----\n%s\nmodes.py:  %s\nmodes_run: %s %s" % (text, got, letters, trace))
        late = [r.choice([1, 20, 50, 99, 99]) for _ in ps]
        for text, p, x, (letters, trace) in zip(texts, ps, late, run([numbers(p, x, r.randrange(1, 10 ** 9)) for p, x in zip(ps, late)])):
            count["runs with a late tick"] += 1
            count["of them in time by the table"] += fits(p, x)
            if letters != "-":
                bad += 1
                if bad <= 3:
                    print("----\n%s\nwith a tick up to %d late: %s %s" % (text, x, letters, trace))
    print(", ".join("%s %d" % x for x in count.items()) + ", wrong %d" % bad)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
