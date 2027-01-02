#!/usr/bin/env python3
"""Attacks watchdog.py with random chips and programs, which watchdog_run.c carries out without a formula.
For each program: no healthy run is ended, with the smallest and with the largest load; a stuck task that is watched is found within the time
printed, also when it holds up the tick, and one that is not named never; when the tick stands still the reset comes in time; the load below the smallest, the one above the
largest and a time below the bound of a task go wrong in some run; where no load fits, each load of the chip goes wrong. No value is given
that is too old in real time, no read between two sets in time gets none, and under an age that is refused some read does.

usage: python3 -I watchdog_attack.py <seed> <programs> [wrong version of watchdog.py]
The binary: gcc -O2 -o watchdog_run watchdog_run.c, beside this file or at $WATCHDOG_RUN.
"""
import collections
import importlib.util
import os
import random
import subprocess
import sys
from fractions import Fraction as F
from math import ceil

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True


def load(path):
    spec = importlib.util.spec_from_file_location("watchdog_under_test", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def make(r):
    """a chip and a program as text, and its numbers for the simulator"""
    c = {"tick": r.choice([50, 100, 500, 1000, 1000, 2000, 10000]), "off": r.choice([0, 0, 1, 5, 10, 20, 50])}      # us, parts of 1000
    nominal = r.choice([10000, 32000, 32768, 128000, 1000000])
    c["lo"], c["hi"] = nominal * (1000 - r.choice([0, 1, 20, 80, 150])) // 1000, nominal * (1000 + r.choice([0, 1, 20, 60, 150])) // 1000
    c["steps"] = r.choice([[1], [1], [4, 8, 16, 32], [2, 16, 128], [4, 8, 16, 32, 64, 128, 256]])
    c["counts"] = r.choice([range(1, 65), range(1, 257), range(1, 4097), range(1, 4097), [2 ** k for k in range(4, 12)], [2 ** k for k in range(11, 21)]])
    c["every"] = r.choice([r.randint(1, 12), r.randint(2, 60), r.randint(20, 250)])                                  # in ticks
    c["startup"] = c["every"] * c["tick"] * r.randint(1, 8)
    c["window"] = r.choice([None, None, r.randint(1, 95), r.randint(30, 80)])
    c["tasks"] = []
    for k in range(r.choice([1, 1, 2, 3])):
        kind = r.choice(["every", "every", "every", "rate", "event", "background"])
        T = r.randint(1, 40) * 1000 if r.random() < .6 else r.randint(1000, 40000)                                     # in thousandths of a tick
        D = r.choice([T, T, r.randint(1, T)])
        c["tasks"].append(dict(name="t%d" % k, kind=kind, T=T, D=D, n=r.choice([1, 1, 2, 3, 5]), watched=kind != "background" or r.random() < .8,
                               within=None if kind in ("every", "rate") else r.randint(1000, 90000), stops=False, sleeps=[]))
        t = c["tasks"][-1]
        if r.random() < (.05 if kind in ("every", "rate") else .3):
            t["watched"] = False
        if kind in ("every", "rate") and r.random() < .15:
            t["within"] = r.randint(1000, 2 * (t["n"] * T + D))
        if kind == "background" and r.random() < .4:
            t["sleeps"] = [r.randint(1, 50) * 1000 for _ in range(r.choice([1, 1, 2]))]
        if k and r.random() < .15:                                               # a second run line of the task before
            before = c["tasks"][-2]
            t.update(name=before["name"], watched=before["watched"], within=before["within"])
            if t["within"] is None and kind not in ("every", "rate"):
                t.update(kind="every", sleeps=[])
    c["mode"] = r.random() < .3
    if c["mode"]:
        for t in c["tasks"]:
            t["stops"] = t["kind"] != "background" and r.random() < .5
        for t in c["tasks"]:
            t["stops"] = all(x["stops"] for x in c["tasks"] if x["name"] == t["name"])
    c["path"] = r.choice([0, 0, 20, 300])                                       # us
    c["age"], c["setter"] = r.choice([r.randint(100, 60000), r.randint(100, 60000), r.randint(10 ** 7, 10 ** 8)]), r.choice([None, "from", "rate"])
    c["set"] = max(1, r.randint(c["age"] // 3, c["age"] * 11 // 10) // 1000) * 1000 if c["setter"] == "from" else r.randint(c["age"] // 3, c["age"] * 11 // 10)
    c["response"] = min(c["set"] * 9 // 10, r.choice([r.randint(1, 900), r.randint(1, 5000)]))    # in thousandths of a tick; before the next one is due
    return c


def us(thousandths, tick):
    return "%sus" % (("%.3f" % (thousandths * tick / 1000)).rstrip("0").rstrip("."))


def text(c):
    k = c["counts"]
    out = ["clock %d..%d" % (c["lo"], c["hi"]), "step " + " ".join(map(str, c["steps"])), "count %d..%d" % (k[0], k[-1]) if isinstance(k, range) else "count " + " ".join(map(str, k)), "window",
           "tick %dus off %s%%" % (c["tick"], c["off"] / 10), "path %dus" % c["path"],
           "watchdog every %dus startup %dus" % (c["every"] * c["tick"], c["startup"]) + ("" if c["window"] is None else " window %d%%" % c["window"])]
    for k, t in enumerate(c["tasks"]):
        if t["watched"] and t["name"] not in [x["name"] for x in c["tasks"][:k]]:
            out.append("watch %s" % t["name"] + (" within " + us(t["within"], c["tick"]) if t["within"] else ""))
        out.append("task %s %s" % (t["name"], t["kind"] + (" sleeps " + " ".join(us(x, c["tick"]) for x in t["sleeps"]) if t["sleeps"] else "") if t["kind"] not in ("every", "rate") else "%s %s deadline %s errors %d" % (t["kind"], us(t["T"], c["tick"]), us(t["D"], c["tick"]), t["n"])))
    if c["mode"]:
        out.append("mode night stops " + " ".join(dict.fromkeys(t["name"] for t in c["tasks"] if t["stops"])))
    out.append("age x " + us(c["age"], c["tick"]) + (" %s %s response %s" % (c["setter"], us(c["set"], c["tick"]), us(c["response"], c["tick"])) if c["setter"] else ""))
    return "\n".join(out)


class Attack:
    def __init__(self, m, seed):
        self.m, self.count, self.wrong, self.lines, self.ask, self.seed = m, collections.Counter(), [], [], {}, seed

    def differ(self, c, what):
        self.count["differ"] += 1
        if len(self.wrong) < 5:
            self.wrong.append(what + "\n" + text(c))

    def send(self, c, load, open_, start, runs, B, then):
        ident = len(self.ask)
        self.ask[ident] = (c, then)
        for k, t in enumerate(c["tasks"]):                                       # a round is never shorter than its sleeps, whatever is written
            if t["sleeps"] and t["within"]:
                least = sum(1000 * (ceil(F(x * (1000 + c["off"]), 10 ** 6)) + 1) for x in t["sleeps"])
                c = dict(c, tasks=c["tasks"][:k] + [dict(t, within=max(t["within"], least * 1000 // (1000 + c["off"])))] + c["tasks"][k + 1:])
        tasks = " ".join("%d %d %d %d %d %d %d" % (({"every": 0, "rate": 2}.get(t["kind"], 1), (t["within"] if t["kind"] not in ("every", "rate") else t["T"]) * 1000, t["D"] * 1000, t["n"], b, t["watched"], t["stops"])) for t, b in zip(c["tasks"], B))
        dead = 12 if then[0] == "healthy" and then[1] else 0                         # runs in which a task is stuck
        self.lines.append("D %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %s %d %d" % (ident, self.seed * 1000003 + ident, runs, dead, c["lo"], c["hi"], load[0], load[1], open_, c["window"] or 0, start[0], start[1],
                          c["startup"] * 1000, c["tick"] * 1000, c["off"], c["every"], len(c["tasks"]), tasks, c["mode"], c["path"] * 1000))

    def ages(self, c, most, refused, runs):
        ident = len(self.ask)
        self.ask[ident] = (c, refused)
        self.lines.append("A %d %d %d %d %d %d %d %d %d %d" % (ident, self.seed * 1000003 + ident, runs, c["tick"] * 1000, c["off"], most, c["age"] * c["tick"],
                                                                {None: 0, "from": 1, "rate": 2}[c["setter"]], c["set"] * 1000, c["response"] * c["tick"]))

    def program(self, c):
        m, self.count["programs"] = self.m, self.count["programs"] + 1
        p = m.Program(text(c))
        result = m.judge(p)
        words = result.split(", ")
        found = set(w.split()[0] for w in words) if not result.startswith("ok") else set()
        for w in words:
            if w.startswith("age x"):
                most = int(w.split()[2])
                self.ages(c, most, False, 40)
                over = F((most + 2) * c["tick"] * 1000000, 1000 - c["off"]) - c["age"] * c["tick"]        # ns: with one tick more some value is too old
                if not 0 < over <= most + 4:                                      # else too little for the whole ns of a run
                    self.ages(c, most + 1, "old", 200)
            if w == "Q34801 x" and m.kept(p, p.ages[0][1]) >= 1:
                self.ages(c, m.kept(p, p.ages[0][1]), True, 4000)
        unnamed = {t["name"] for t in c["tasks"] if t["kind"] in ("every", "rate") and not t["watched"]}
        if {w.split()[1] for w in words if w.startswith("Q37210")} != unnamed:
            self.differ(c, "not watched: %s, %s" % (sorted(unnamed), result))
        empty = c["mode"] and not [t for t in c["tasks"] if t["watched"] and not t["stops"]]
        if ("Q37223" in found) != bool(empty):
            self.differ(c, "a mode in which nobody is asked: %s, %s" % (empty, result))
        if result.startswith("ok"):
            self.count["accepted"] += 1
            B = [m.bound(p, x, t["within"] and F(t["within"] * c["tick"], 10 ** 9)) if t["watched"] else 0 for t, x in zip(c["tasks"], p.tasks)]
            run = [tuple(map(int, x.split("x"))) for x in words[1].split()[1].split("..")]
            open_ = [int(x) for x in words[1].split("open ")[1].split("..")] if "open" in words[1] else [0, 0]
            start = tuple(map(int, words[2].split()[1].split("x")))
            times = {"still": int(words[3].split()[1])}
            for w in words[4:]:
                if w[0] == "t":
                    times.setdefault(w.split()[0], []).append(tuple(map(int, w.split()[1:])))
            self.send(c, run[0], open_[0], start, 24, B, ("healthy", times))
            if run[1] != run[0]:
                self.send(c, run[1], open_[1], start, 16, B, ("healthy", {}))
            for (step, count), side, k in ((run[0], -1, 0), (run[1], 1, 1)):
                if (count + side) in c["counts"] and (side < 0 or c["window"]):
                    self.send(dict(c, tasks=[], mode=False), (step, count + side), 0 if c["window"] is None else ceil(F(c["window"], 100) * (count + side)) + 1, start, 40, [], ("bad", side, result, (step, count + side)))
            return
        # a refused one: every load of the chip has to go wrong
        self.count["refused"] += 1
        for w in words:
            if w in ("Q33108 long", "Q33108 window"):
                self.count[w] += 1
                r = random.Random(self.seed + len(self.ask))
                every = [(s, k) for s in c["steps"] for k in c["counts"]] if len(c["steps"]) * len(c["counts"]) < 300 else [(r.choice(c["steps"]), r.choice(c["counts"])) for _ in range(40)]
                mid = (c["every"] * c["tick"]) * c["hi"] / 10 ** 6                                                     # the loads near the time of a kick are the interesting ones
                every = sorted(every, key=lambda x: abs(x[0] * x[1] - mid))[:12]
                for step, count in every:
                    self.send(dict(c, tasks=[], mode=False), (step, count), 0 if c["window"] is None else ceil(F(c["window"], 100) * count) + 1, (1 << 20, 1 << 20), 40, [], ("bad", 0, result))
            if w.startswith("Q34301"):
                t = [t for t, x in zip(c["tasks"], p.tasks) if t["name"] == w.split()[1] and m.bound(p, x, F(t["within"] * c["tick"], 10 ** 9)) is None][0]
                self.count["Q34301"] += 1
                b = ceil(F(t["within"] * (1000 + c["off"]), 10 ** 6))
                gap = t["n"] * t["T"] + t["D"]
                if t["sleeps"]:                                                  # each round lasts as many ticks as its sleeps, at least
                    gap = sum(1000 * (ceil(F(x * (1000 + c["off"]), 10 ** 6)) + 1) for x in t["sleeps"])
                    t = dict(t, kind="event", within=gap * (1000 + c["off"]) // 1000 + 1)
                if gap / 1000 > b + 1 + c["every"]:                                                                      # then a kick falls into the time in which the task is taken for dead
                    self.send(dict(c, tasks=[dict(t, watched=True, stops=False)], mode=False), (1 << 20, 1 << 20), 0, (1 << 20, 1 << 20), 300, [b], ("bad", 2, result))
        if len(self.lines) > 20000:
            self.flush()

    def close(self, c, then):
        """a kick that is late by a whole tick cannot be shown in whole ns: does the load miss by less than what the rounding makes?"""
        if then[1] not in (-1, 1):
            return False
        step, count = then[3]
        if then[1] < 0:
            miss = (F((c["every"] + 1) * c["tick"] * 1000, (1000 - c["off"]) * 10 ** 6) + F(c["path"], 10 ** 6)) * c["hi"] - step * (count - 1)
        else:
            miss = step * (ceil(F(c["window"], 100) * count) + 1) - F((c["every"] - 1) * c["tick"] * 1000 * c["lo"], (1000 + c["off"]) * 10 ** 6)
        return miss < F((c["every"] + 3) * c["hi"], 10 ** 9)                      # each tick is a whole number of ns

    def flush(self):
        binary = os.environ.get("WATCHDOG_RUN", os.path.join(HERE, "watchdog_run"))
        got = subprocess.run([binary], input="\n".join(self.lines) + "\n", capture_output=True, text=True, check=True).stdout
        for line in got.splitlines():
            w = line.split()
            c, then = self.ask[int(w[1])]
            n = list(map(int, w[2:]))
            if w[0] == "A":
                self.count["reads"] += 40
                if then is True:
                    self.count["ages refused"] += 1
                if then == "old":
                    if not n[0]:
                        self.differ(c, "age: with one tick more no value would be too old")
                    continue
                if n[0] or bool(n[1]) != then:
                    self.differ(c, "age: %d values too old, %d reads got none; refused: %s" % (n[0], n[1], then))
                continue
            self.count["runs"] += n[0]
            if then[0] == "healthy":
                if any(n[1:6]):
                    self.differ(c, "a healthy program is ended: late %d, early %d, no sign of life %d, start %d; kicks taken too early %d" % tuple(n[1:6]))
                if "still" in then[1]:
                    self.count["tick dead"] += 1
                    self.count["still share"] += 100 * n[6] // (then[1]["still"] * 1000)
                    if not 0 < n[6] <= then[1]["still"] * 1000:
                        self.differ(c, "the tick stands still: reset after %d ns, printed %d us" % (n[6], then[1]["still"]))
                printed = {k: list(v) for k, v in then[1].items() if k != "still"}
                for t, most, all_ in zip(c["tasks"], n[7:], n[7 + len(c["tasks"]):]):
                    if not t["watched"]:
                        self.count["not noticed"] += 1
                        if most >= 0:
                            self.differ(c, "%s is not named, and it is noticed" % t["name"])
                    elif t["name"] in then[1]:
                        self.count["stuck"] += 1
                        limit, whole = (1000 * x for x in printed[t["name"]].pop(0))
                        if not 0 <= most <= limit or all_ > whole:
                            self.differ(c, "%s: found after %d ns and %d ns, printed %d and %d" % (t["name"], most, all_, limit, whole))
                        self.count["share"] += 100 * most // limit
                        self.count["longest"], self.count["longest reset"] = max(self.count["longest"], 1000 * most // limit), max(self.count["longest reset"], 1000 * all_ // whole)
            else:
                self.count["bad loads"] += 1
                if not any(n[1:5]):
                    if self.close(c, then):
                        self.count["too close"] += 1
                    else:
                        self.differ(c, "nothing goes wrong with a load or a time that is refused (%d): %s" % then[1:3])
        self.lines, self.ask = [], {}


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    m = load(sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "watchdog.py"))
    r, a = random.Random(int(sys.argv[1])), Attack(m, int(sys.argv[1]))
    for _ in range(int(sys.argv[2])):
        a.program(make(r))
    a.flush()
    n = a.count
    print("programs %d, accepted %d, refused %d, runs %d, stuck tasks %d (found after %d%% of the printed time in the mean, %.1f%% at most, by the reset %.1f%% at most), ages refused %d, tick dead %d (%d%%), not noticed %d, bad loads %d (%d miss by less than can be shown), reads %d, differ %d" % (
        n["programs"], n["accepted"], n["refused"], n["runs"], n["stuck"], n["share"] // max(1, n["stuck"]), n["longest"] / 10, n["longest reset"] / 10, n["ages refused"], n["tick dead"], n["still share"] // max(1, n["tick dead"]), n["not noticed"], n["bad loads"], n["too close"], n["reads"], n["differ"]))
    for w in a.wrong:
        print("---- " + w)
    sys.exit(1 if n["differ"] else 0)


if __name__ == "__main__":
    main()
