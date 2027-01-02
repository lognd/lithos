#!/usr/bin/env python3
"""Second program for chapter 4b. It has no counter and no formula for a certain point.
  contacts <seed> <n>     a contact closes, bounces and rests, in continuous time; a task looks at it once in each period, anywhere inside it. Each press is one change
                          of the stored value, at the latest after the stated time; a pulse that is too short changes nothing. The stored value is also read off the
                          history: it is that of the last row of n equal ones.
  edges    <seed> <n>     every number of a type of 7 bits, and true values around each edge: which numbers can be read at this true value, and what do they do?
usage: python3 -I stored_modes_attack.py contacts|edges <seed> <n> [a wrong version of stored_modes.py]"""
import importlib.util
import os
import random
import re
import sys
from collections import Counter
from fractions import Fraction as Q

HERE = os.path.dirname(os.path.abspath(__file__))


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def history(n, first, values):
    """the stored value after each store, from all that was stored before"""
    out = []
    for i in range(len(values)):
        s = first
        for k in range(i + 1):
            if k + 1 >= n and len(set(values[k + 1 - n:k + 1])) == 1: s = values[k]
        out.append(s)
    return out


def contacts(ref, seed, runs):
    r, out, bad = random.Random(seed), Counter(), []
    for _ in range(runs):
        period = r.choice([1000, 5000, 7000])                        # in microseconds
        asked = r.randrange(2, 7) * period - r.choice([0, 0, 1, period // 2])
        n = ref.stores(Q(asked, 10 ** 6), Q(period, 10 ** 6), ".ceil")
        if not (n - 1) * period < asked <= n * period: bad.append("%dus asked, every %dus: %d stores" % (asked, period, n))
        d = n * period
        values = [r.random() < .5 for _ in range(r.randrange(1, 14))]
        first = r.random() < .5
        if ref.debounce(n, first, values) != history(n, first, values): bad.append("n %d, %s then %s: %s" % (n, first, values, ref.debounce(n, first, values)))
        # a contact: presses and releases, each bounces for at most d and then rests
        late, t, level, flips, presses = r.choice([0, 0, period // 10, period - 1]), 3 * d, False, [], []
        for _ in range(r.randrange(1, 4)):
            level = not level
            bounce = r.choice([0, d, r.randrange(0, d + 1)])
            presses.append((t, level))
            edges = sorted(r.randrange(t, t + bounce + 1) for _ in range(2 * r.randrange(0, 6)))
            flips += [t] + [e for e in edges if e > t]
            if len([e for e in edges if e > t]) % 2: flips.append(t + bounce)
            t += bounce + d + late + period + r.randrange(0, 3 * d)
        ends = t
        def at(when): return sum(f <= when for f in flips) % 2 == 1
        times = [k * period + (r.randrange(0, late + 1) if late else 0) for k in range(ends // period + 1)]
        stored = ref.debounce(n, False, [at(x) for x in times])
        changes = [x for x, a, b in zip(times, [False] + stored, stored) if a != b]
        if len(changes) != len(presses): bad.append("period %d, n %d, presses %s, flips %s, stores %s: %d changes" % (period, n, presses, flips, times, len(changes)))
        else:
            for (begin, _), change in zip(presses, changes):
                quiet = max([f for f in flips if begin <= f <= begin + d] or [begin])
                if change > quiet + d + late: bad.append("period %d, n %d: taken %d after it was quiet" % (period, n, change - quiet))
        # one pulse, shorter than n - 1 periods
        length = max((n - 1) * period - late - r.choice([0, 1, period // 3]) - (late > 0), 0)
        start = r.randrange(d, 2 * d)
        looks = [k * period + (r.randrange(0, late + 1) if late else 0) for k in range(6 * n)]
        if any(ref.debounce(n, False, [start <= x < start + length for x in looks])): bad.append("period %d, n %d: a pulse of %d was taken" % (period, n, length))
        out["presses and releases"] += len(presses)
        out["rows"] += 1
    return out, bad


def edges(ref, seed, runs):
    r, out, bad = random.Random(seed), Counter(), []
    for _ in range(runs):
        signed = r.random() < .3
        lo, hi = (-64, 63) if signed else (0, 127)
        a, b = r.choice([0, 1, 2, 5, 12]) * r.choice([1, 1, Q(1, 2)]), r.choice([0, 0, 10, 30, 80, Q(12345, 1000), Q(33333, 10000)])       # in steps; thousandths of the number
        low, p, q = r.random() < .5, r.randrange(lo * 10, hi * 10), r.randrange(lo * 10, hi * 10)
        p, q = Q(min(p, q), 10), Q(max(p, q), 10)
        crossed = r.random() < .08
        if crossed: p, q = q, p                                      # then both edges could hold for one number
        on, off = ("hi < %sV" % num(p), "lo > %sV" % num(q)) if low else ("lo > %sV" % num(q), "hi < %sV" % num(p))
        line = "static s: bool hyst(on: %s, off: %s, trip_within: 1000V) = false ; v: V<i7> +/- (%sV, %s%%)" % (on, off, num(Q(a)), num(Q(b, 10)))
        if not signed: line = line.replace("i7", "u7")
        fed, began = [r.randrange(lo, hi + 1) for _ in range(8)], r.random() < .5
        if began: line = line.replace("= false", "= true")
        got, why = ref.judge(line + " ; " + " ".join("%dV" % x for x in fed), ref)
        E = {x: a * 1000 + b * abs(x) for x in range(lo, hi + 1)}   # thousandths of a step
        up = {x: -((-(x * 1000 + E[x])) // 1000) for x in E}         # the ends in whole steps
        down = {x: (x * 1000 - E[x]) // 1000 for x in E}
        below, above = [x for x in E if up[x] < p], [x for x in E if down[x] > q]
        if p == q or crossed or not below or not above:
            if got not in ("Q25604", "Q25605"): bad.append("%s: %s, and an edge is empty or out of reach" % (line, got))
            out["refused"] += 1
            continue
        m = re.fullmatch(r"on: v (<|>=) (-?\d+), off: v (<|>=) (-?\d+) ; on for sure (.*?), off for sure (.*) ; ([01 ]*)", got)
        if not m: bad.append("%s: %s" % (line, got)); continue
        kept, told = began, []
        for x in fed:                                                # what is certain is stored, and nothing else changes it
            if x in below: kept = low
            if x in above: kept = not low
            told.append("%d" % kept)
        if m[7].split() != told: bad.append("%s ; %s: %s, and by the ends %s" % (line, fed, m[7], " ".join(told))); continue
        sets = {"on": (m[1], int(m[2]), m[5]), "off": (m[3], int(m[4]), m[6])}
        for word, want, edge, under in (("on", below if low else above, p if low else q, low), ("off", above if low else below, q if low else p, not low)):
            sign, k, sure = sets[word]
            if [x for x in E if (x < k if sign == "<" else x >= k)] != want: bad.append("%s: %s at %s %d, and by the ends at %s" % (line, word, sign, k, want[:1] + want[-1:])); break
            want = set(want)
            reads = lambda t: [x for x in E if abs(t - x * 1000) <= E[x]]                                                 # which numbers can be read at the true value t
            for t in [edge * 1000 + j for j in (0, 1, -1)]:
                if (t >= edge * 1000) == under and t != edge * 1000 and any(x in want for x in reads(t)): bad.append("%s: %s at the true value %s" % (line, word, t)); break
            if sure == "everywhere":
                if want != set(E) : bad.append("%s: %s is not certain everywhere" % (line, word))
                continue
            limit = Q(sure.split()[1])
            for t, certain in ((limit * 1000 - Q(1, 10 ** 6), under), (limit * 1000 + Q(1, 10 ** 6), not under), (limit * 1000 + (2 if under else -2) * Q(1, 1), False)):
                can = reads(t)
                if not can: continue
                if certain and not all(x in want for x in can): bad.append("%s: %s is not certain at %s" % (line, word, t)); break
                if not certain and abs(t - limit * 1000) >= 1 and all(x in want for x in can): bad.append("%s: %s is certain further than stated, at %s" % (line, word, t)); break
        out["edges"] += 2
    return out, bad


def num(v):
    k = next(k for k in range(12) if (v * 10 ** k).denominator == 1)
    s = "%0*d" % (k + 1, abs(v * 10 ** k))
    return "-" * (v < 0) + (s[:-k] + "." + s[-k:] if k else s)


def main():
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "stored_modes.py"))
    out, bad = {"contacts": contacts, "edges": edges}[sys.argv[1]](ref, int(sys.argv[2]), int(sys.argv[3]))
    print(", ".join("%d %s" % (v, k) for k, v in out.items()))
    for x in sorted(bad, key=len)[:int(os.environ.get("SHOW", 5))]: print(x)
    print("%s %s wrong %d" % (sys.argv[1], sys.argv[3], len(bad)))
    sys.exit(bool(bad))


main()
