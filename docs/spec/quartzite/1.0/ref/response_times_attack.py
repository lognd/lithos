#!/usr/bin/env python3
"""Makes random programs that page 12 accepts, as near to the limit as it can, and lets response_times_attack.c try to break their numbers.

usage: gcc -O2 -o response_times_attack response_times_attack.c
       python3 -I response_times_attack.py <seed> <programs> <random runs> <changed runs> [<families> [<a wrong version of response_times.py>]]

The programs take the families in turn. A family is a word, and each letter in it adds a shape:
  w  several waits, also none at all             c  starts by signals, in chains, above, below and beside their starter, two from one
  e  one level for all, or two                   d  drivers, brought about by tasks, handlers, started rows, bursts, the background; queues
  n  bursts                                      j  lateness, up to the period
  x  sections inside transactions                t  transactions and sections that hold everything off
  b  background contexts with transactions       k  a tick that releases tasks, opens lines and lets starts go, and is late itself; modes
  i  a core that sleeps                          m  a core that masks everything
  s  few rows, so that each number is near its limit
  o  starts from above by a row that never waits outside a transaction, which make one job with it (12.5)
  r  shapes that the reference refuses (deadlines above the period, starts by a burst, handlers that wait): only for wrong versions
It prints how many numbers there were, how many a run reached, and each that a run passed, with its program."""
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FAMILIES = "w,wb,ce,cwj,dn,dwc,nj,xt,xtb,kw,kcw,kdb,kn,iw,iwxb,ikw,icdb,mw,mkxd,ktwe,wdcnjxtbkim,wckib,ew,ekdj,ncwxi,tdkjb,co,cob,coxtb,coke,cokwb,coj,cokib,scob,scokb,comdj"
TOP, NEVER = 1000, 10 ** 9


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def make(r, family):
    """One program: a dictionary for each context. A row has T, or `start` (its starter), or both, or `start` with `beat` (so many ticks);
    `line`: the tick opens its line"""
    has = family.__contains__
    size = r.choice([2, 3, 5, 8])
    levels = [r.choice(r.choice([[5], [5, 7]]) if has("e") else [3, 4, 5, 6, 7, 8]) for _ in range(r.choice([1, 2, 2, 3] if has("s") else [1, 2, 3, 3, 4, 4, 5]))]
    handlers = [r.choice([20, 21, 22]) for _ in range(r.choice([0, 0, 1] if has("s") else [0, 1, 1, 2]))] if has("n") or has("k") or r.random() < .3 else []
    ceilings = sorted(set(levels + handlers))
    p = []
    for k, level in enumerate(sorted(handlers + levels, reverse=True)):
        handler = level >= 20
        c = {"name": "%s%d" % ("ht"[level < 20], k), "level": level, "C": 1 + r.randrange(2 if handler else size), "T": 600}
        up = [x for x in ceilings if x >= level] + [TOP] * has("t")
        if has("n") and r.random() < (.6 if handler else .2):
            c["n"] = r.choice([2, 2, 3])
        if r.random() < (.6 if has("j") else .12):
            c["J"] = r.choice([1, 3, 8, 20, 45, 90] if has("j") else [1, 2, 4])
        plain = "n" not in c and not handler or has("r") and r.random() < .3
        if plain and r.random() < (.75 if has("w") else .15 if has("o") else .3):
            c["waits"] = [r.randrange(0, 2 * size + 1) for _ in range(r.choice([1, 1, 2, 3]))]
        c["sections"] = [(1 + r.randrange(c["C"]), r.choice(up)) for _ in range(r.choice([0, 0, 1, 1, 2]))]
        if plain and r.random() < (.6 if has("x") or has("t") else .3):
            c["transactions"] = [(1 + r.randrange(c["C"]), r.randrange(0, 2 * size + 1), r.choice(up), r.choice([1, 1, 2, 3])) for _ in range(r.choice([1, 1, 2]))]
        if has("r") and r.random() < .3:
            c["longer"] = r.choice([2, 3])                          # D is so many periods
        p.append(c)
    if has("k"):                                                    # the tick is a handler with a strict beat; it lies above all tasks
        tick = {"name": "tick", "level": r.choice([19, 19, 20, 21]), "C": 1 + r.randrange(r.choice([3, 8])), "T": 60, "strict": 1, "J": r.choice([0, 0, 0, 2])}
        tick["sections"] = [(1 + r.randrange(tick["C"]), r.choice([tick["level"], TOP]))] if r.random() < .3 else []
        for c in p:
            if "n" not in c and r.random() < .7:
                c.pop("J", None)
                if r.random() < (.7 if c["level"] >= 20 else .2):   # an edge
                    c["line"] = "tick"
                    if r.random() < .5:
                        c["beat"] = 10
                    continue
                c["start"] = "tick"
                if r.random() < .6:
                    c["beat"] = 10
        p.append(tick)
    if has("c"):
        for c in p:
            free = {c["name"]}                                      # rows that c starts, itself or through others: none of them may start c
            for _ in p:
                free |= {x["name"] for x in p if x.get("start") in free}
            givers = [x for x in p if x["name"] not in free and ("n" not in x or has("r"))]
            tied = [x for x in givers if x["level"] >= c["level"] and not x.get("waits")]
            twice = [x for x in givers if any(y.get("start") == x["name"] and "T" not in y for y in p)]
            if givers and c["level"] < 20 and "n" not in c and "strict" not in c and r.random() < (.8 if has("s") or has("o") else .5):
                c["start"] = r.choice(tied if tied and has("o") and r.random() < .8 else twice if twice and r.random() < .3 else givers)["name"]
                for key in ("T", "J", "line", "beat"):
                    c.pop(key, None)
    if has("b") or r.random() < .5:
        for k in range(r.choice([1, 1, 2]) if has("b") else 1):
            c = {"name": "b%d" % k, "back": 1, "C": 1 + r.randrange(2 * size), "level": -1}
            c["sections"] = [(1 + r.randrange(2 * size), r.choice(ceilings + [TOP])) for _ in range(r.choice([0, 1, 1, 2]))]
            if has("b") and r.random() < .8:
                c["transactions"] = [(1 + r.randrange(c["C"]), r.randrange(0, 2 * size + 1), r.choice(ceilings + [TOP] * has("t")), r.choice([1, 1, 2, 3]))]
            p.append(c)
    if has("d"):
        for k in range(r.choice([1, 1, 2])):
            fit = [c for c in p if has("n") and "n" in c or has("b") and "back" in c or has("w") and c.get("waits")]
            causes = r.sample(fit if fit and r.random() < .5 else p, 1) + r.sample(p, r.choice([0, 0, 1, 1, 2]) if len(p) > 1 else 0)
            causes = list({c["name"]: c for c in causes if "back" not in c or has("b") or r.random() < .2}.values()) or [p[0]]
            c = {"name": "d%d" % k, "level": r.choice([24, 24, 22, 20, r.choice(levels)]), "C": 1 + r.randrange(2), "T": r.choice([2, 2, 3, 5, 9]), "fixed": 1}
            c.update(n=r.choice([1, 1, 1, 2]), by=[(x["name"], r.choice([1, 1, 1, 2, 4, 7])) for x in causes])
            c.update(q=r.choice([0, 0, 1, 2, 5]), J=r.choice([0, 0, 1, 3, 8, 15] if has("j") else [0, 0, 0, 1, 3]))
            if has("r") and r.random() < .6:
                c["waits"], c["T"] = [1 + r.randrange(2 * size)], r.choice([20, 40])
            p.append(c)
    r.shuffle(p)
    if has("i"):
        p.insert(0, {"idle": r.choice([1, 2, 3, 5, 8])})
    if has("m"):
        p.insert(0, {"masks": 1})
    return p


def contexts(p):
    return [c for c in p if "name" in c]


def period(p, c):
    """T as the lines have it: a beat is a number of ticks; 0 where it is that of the starter"""
    return c["beat"] * next(x["T"] for x in p if x.get("strict")) if "beat" in c else c.get("T", 0)


def text(p):
    out = ["idle %d" % c["idle"] for c in p if "idle" in c] + ["masks all" for c in p if "masks" in c]
    for c in contexts(p):
        if "back" in c:
            line = "back %s C=%d" % (c["name"], c["C"])
        else:
            line = "row %s %d C=%d %s" % (c["name"], c["level"], c["C"], "T=%d" % period(p, c) if period(p, c) else "from=" + c["start"])
            line += " from=" + c["start"] if "start" in c and period(p, c) else ""
            line += "".join(" %s=%d" % (key, c[key]) for key in ("J", "n", "q") if c.get(key) and not (key == "n" and c["n"] == 1))
            if "longer" in c and period(p, c):
                line += " D=%d" % (c["longer"] * period(p, c))
            if "by" in c:
                line += " by=" + ",".join("%s:%d" % x for x in c["by"])
        out.append(line)
        out += ["wait %d" % w for w in c.get("waits", [])] + ["sec %d %d" % s for s in c.get("sections", [])] + ["hold %d %d %d %d" % t for t in c.get("transactions", [])]
    return "\n".join(out) + "\n"


def answer(m, lines):
    """The line that a solver prints; the numbers in it, or None if it refuses the program"""
    line = m.Program(*m.read(lines)[0][:3]).text()[0]
    return line, None if line.startswith("Q") else {k: int(v) for k, v in (w.split("=") for w in line.split() if "=" in w)}


def least(m, lines):
    """What a solver says of a program, also of one that misses: (R and W, J + R); nothing if it is refused before they are computed"""
    q = m.Program(*m.read(lines)[0][:3])
    if q.refused:
        return {}, {}
    R, W = q.solve()
    ends = {a: q.late(q.by[a], R) + v for a, v in R.items()}
    ends = {a: v if v <= q.by[a].period else NEVER for a, v in ends.items()}
    return dict([(a, v if ends[a] < NEVER else NEVER) for a, v in R.items()] + [("%s.%d" % x, v) for x, v in W.items()]), ends


def tighten(m, r, p):
    """Periods as short as the solver accepts, taken in any order; gives its numbers"""
    best = answer(m, text(p))[1]
    knobs = [(c, "beat" if "beat" in c else "T") for c in contexts(p) if "fixed" not in c and ("T" in c or "beat" in c)]
    for step in (.5, .7, .9, .97, 1):
        r.shuffle(knobs)
        for c, key in knobs:
            while best and c[key] > 1:
                old, c[key] = c[key], max(1, min(c[key] - 1, int(c[key] * step)))
                got = answer(m, text(p))[1]
                if not got:
                    c[key] = old
                    break
                best = got
                if step < 1 and r.random() < .12:
                    break
    return best


def numeric(p, number, ident, only=None, ends=None):
    """The program as response_times_attack.c reads it, with R, J + R and W as the numbers that no run may pass (0: not looked at).
    J is reckoned here from the words of 12.5; for a wrong version `ends` says what that has for J + R"""
    rows = contexts(p)
    at = {c["name"]: k for k, c in enumerate(rows)}

    def late(c):
        if "start" not in c:
            return c.get("J", 0)
        g = rows[at[c["start"]]]                                    # one job with it: its J; else it is due when g is, and ready when g ends
        return late(g) + (0 if g["level"] >= c["level"] and not g.get("waits") else number.get(g["name"], 0))

    longest = max(period(p, c) for c in rows)
    out = ["P %d %d %d %d %d" % (ident, min(1000, 5 * longest + 60), sum(c.get("idle", 0) for c in p), int(any("masks" in c for c in p)), len(rows))]
    for c in rows:
        name = c["name"]
        R = number.get(name, 0) if only is None or name in only else 0
        line = [name, int("back" in c), c["level"], c["C"], period(p, c), c.get("J", 0), c.get("n", 1), c.get("q", 0), int(name in number)]
        line += [at[c["start"]] if "start" in c else -1, at[c["line"]] if "line" in c else -1, R, R and (ends[name] if ends else late(c) and late(c) + R)]
        for group in ([(at[g], k) for g, k in c.get("by", [])], [(w,) for w in c.get("waits", [])], c.get("sections", []),
                      [t + (0 if only is not None and "%s.%d" % (name, k) not in only else number.get("%s.%d" % (name, k), 0),) for k, t in enumerate(c.get("transactions", []))]):
            line += [len(group)] + [x for item in group for x in item]
        out.append(" ".join(str(x) for x in line))
    return "\n".join(out) + "\n"


def attack(m, seed, count, runs, changes, families, reference=None):
    """(the last line of the C program, its other lines, the programs). A family can also be a program itself. With a reference, m is a
    wrong version of it: then only programs count in which m says less than the reference, or lets through what that refuses, and only
    those numbers are looked at"""
    r, made, lines, tries = random.Random(seed), [], [], 0
    while len(made) < count and tries < (40 * count if reference else NEVER):
        tries += 1
        p = families[tries % len(families)]
        if isinstance(p, str):
            p = make(r, p)
            number, only, ends = tighten(m, r, p), None, None
        else:
            number, only, ends = answer(m, text(p))[1], None, None
        if number and reference:
            right, late = least(reference, text(p))
            ends = least(m, text(p))[1]
            only = {k for k, v in number.items() if v < right.get(k, NEVER) or k in ends and ends[k] < late.get(k, NEVER)}
        if number and (only or only is None):
            lines.append(numeric(p, number, len(made), only, ends))
            made.append(p)
    if not made:
        return "numbers 0", [], made
    got = subprocess.run([os.path.join(HERE, "response_times_attack"), str(runs), str(changes)], input="".join(lines), capture_output=True, text=True)
    out = got.stdout.splitlines()
    if not out or not out[-1].startswith("numbers"):
        sys.exit("response_times_attack stopped: " + got.stderr)
    return out[-1], out[:-1], made


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    seed, count, runs, changes = (int(x) for x in sys.argv[1:5])
    families = (sys.argv[5] if len(sys.argv) > 5 else FAMILIES).split(",")
    m = load(sys.argv[6] if len(sys.argv) > 6 else os.path.join(HERE, "response_times.py"))
    last, over, made = attack(m, seed, count, runs, changes, families)
    print("programs %d, %s" % (len(made), last))
    for line in over[:5]:
        print(line)
        print(text(made[int(line.split()[1])]))
    sys.exit(1 if over else 0)


if __name__ == "__main__":
    main()
