#!/usr/bin/env python3
"""Reference for chapter 13: the loads of the watchdog, the time until a task that shows no life is found, and the age of data.
Python 3, standard library only. All numbers are exact.

usage: python3 -I watchdog.py <file>            judges every program of the file
       python3 -I watchdog.py --check <file>    compares every program with the result that stands behind it (`= ..`)

A program is a list of lines; a line that begins with `=` holds its result and ends it, and so does a blank line. `#` starts a comment.
The chip:
  clock 29500..34000              the band of the watchdog clock in Hz
  step 4 8 16 32 64 128 256       clocks in one count: one of these is set up
  count 1..4096                   the counts that can be loaded; `count 2048 4096 8192` where there are only some
  window                          the chip can refuse a kick that comes too early
The program:
  tick 1ms off 1%                 the tick, and how far its frequency can be off (4.6)
  path 20us                       the longest time of the panic path, with one new start of it (14.6); without the line 0
  start 712ms                     the longest time from the start of the watchdog to the first task (chapter 15)
  watchdog every 250ms startup 1.5s window 50%
  watch control                   a line of the watchdog
  watch console within 10s
  task control every 10ms deadline 10ms errors 3     a task with a period; `errors 3`: count(.., consecutive: 3)
  task current rate 50us deadline 40us               one that a block or a part starts, at most 50us after the last time
  task pedal event                one that something else starts, and nobody says how often at least; it may have a line, and so may
  task console background sleeps 1s 10ms             one of the background; `sleeps`: those that each of its rounds makes
                                  Two lines with one name are two run lines of one task: `watch` asks each of them
  optional                        the policy has `supervision.watchdog: optional`
  mode night stops control pedal
  age fix 200ms                   a shared object with an age
  age fix 200ms from 100ms response 3ms              set by a task with this period, which has done so 3ms after it is due
  age fix 200ms rate 100ms response 3ms              by one that a block or a part starts

The result is `ok`; the smallest and the largest load of the run as step x count, with a window the counts after which each opens; the load
of the start; `still`, the longest time from the last kick to the reset when the tick stands still; for each watched context the longest time
from its last sign of life to the panic, and to the reset when it holds up the tick as well; for each age the greatest number of ticks
between the two counts at which a read gives the value; the tasks that nobody watches. Times are in us, rounded up. Or the findings:
  Q37202 no watchdog               Q37210 task with a stated rate not watched            Q34303 task watched twice
  Q34311 time missing              Q34301 time too short                   Q37223 mode in which no watched task runs
  Q34808 not a whole number of ticks       Q34308 start not shorter than `startup`
  Q07009 window on a chip without  Q33108 no load fits (long: every load is too small; window: it opens too late; start)
  Q34801 an age under which no value is ever given, or one of a healthy setter is refused
"""
import re
import sys
from fractions import Fraction as F
from math import ceil, floor

UNIT = {"us": F(1, 10 ** 6), "ms": F(1, 1000), "s": F(1), "min": F(60), "h": F(3600)}


def time(word):
    m = re.fullmatch(r"([\d.]+)(us|ms|s|min|h)", word)
    if not m:
        raise SystemExit("`%s` is no time" % word)
    return F(m.group(1)) * UNIT[m.group(2)]


class Program:
    def __init__(self, text):
        self.window = self.dog = None
        self.has_window, self.off, self.start, self.path, self.optional = False, F(0), F(0), F(0), False
        self.watches, self.tasks, self.modes, self.ages = [], [], [], []
        for line in text.splitlines():
            w = line.split()
            get = lambda k, f=time, d=None: f(w[w.index(k) + 1]) if k in w else d
            if w[0] == "clock":
                self.lo, self.hi = map(F, w[1].split(".."))
            elif w[0] == "step":
                self.steps = [int(x) for x in w[1:]]
            elif w[0] == "count":
                a = w[1].split("..")
                self.counts = range(int(a[0]), int(a[1]) + 1) if len(a) == 2 else [int(x) for x in w[1:]]
            elif w[0] == "window":
                self.has_window = True
            elif w[0] == "tick":
                self.tick, self.off = time(w[1]), get("off", percent, F(0))
            elif w[0] == "path":
                self.path = time(w[1])
            elif w[0] == "optional":
                self.optional = True
            elif w[0] == "start":
                self.start = time(w[1])
            elif w[0] == "watchdog":
                self.dog = (get("every"), get("startup"), get("window", percent))
            elif w[0] == "watch":
                self.watches.append((w[1], get("within")))
            elif w[0] == "task":
                self.tasks.append((w[1], w[2], get(w[2]) if w[2] in ("every", "rate") else None, get("deadline"), get("errors", int, 1),
                                   [time(x) for x in w[w.index("sleeps") + 1:]] if "sleeps" in w else []))
            elif w[0] == "mode":
                self.modes.append((w[1], set(w[3:])))
            elif w[0] == "age":
                self.ages.append((w[1], time(w[2]), get("from"), get("rate"), get("response", time, F(0))))
            else:
                raise SystemExit("unknown line `%s`" % line)


def percent(word):
    return F(word.rstrip("%")) / 100


def between(counts, least, most):
    """the smallest and the largest count of the chip from `least` to `most`, or None"""
    if isinstance(counts, range):
        ends = max(least, counts[0]), min(most, counts[-1])
        return ends if ends[0] <= ends[1] else None
    inside = [c for c in counts if least <= c <= most]
    return (inside[0], inside[-1]) if inside else None


def long_enough(clocks, step):
    """the smallest count that is not over within so many clocks; the first count can end right after the kick"""
    return ceil(clocks / step) + 1


def smallest(p, clocks):
    fit = [(step * c[0], step, c[0]) for step in p.steps for c in [between(p.counts, long_enough(clocks, step), p.counts[-1])] if c]
    return min(fit)[1:] if fit else None


def opens(p, count):
    """after so many counts a kick is taken; one more than the share, because the first count can be short"""
    return ceil(p.dog[2] * count) + 1


def loads(p):
    """(smallest, largest) load as (step, count), or the word for the side on which none fits"""
    every, _, window = p.dog
    late = ((every + p.tick) / (1 - p.off) + p.path) * p.hi                      # a kick is at most one tick late: the most clocks between two
    early = (every - p.tick) / (1 + p.off) * p.lo                                # and the fewest: the window has to be open then
    fit = []
    for step in p.steps:
        most = p.counts[-1] if not window else floor((floor(early / step) - 1) / window)
        ends = between(p.counts, long_enough(late, step), most)
        fit += [(step * c, step, c) for c in ends or ()]
    if fit:
        return min(fit)[1:], max(fit, key=lambda x: (x[0], -x[1]))[1:]            # of two equal loads the one with the shorter count
    return "window" if smallest(p, late) else "long"


def ticks_of(p, seconds):
    """so many ticks at most fall into this time of another clock"""
    return seconds * (1 + p.off) / p.tick


def bound(p, task, written):
    """the most ticks between two signs of life of this run line; None: the time is missing or too short"""
    _, kind, every, deadline, errors, sleeps = task
    if written is None and every is None:
        return None
    if every is None:
        least = sum(ceil(ticks_of(p, d)) + 1 for d in sleeps)
    else:                                                                        # its period and its deadline are counted in ticks, a source has its own clock
        gap = errors * every + (every if deadline is None else deadline)
        least = ceil((gap + every * p.off * (kind == "rate")) / p.tick)
        if written is not None and written < gap:
            return None
    given = least if written is None else ceil(ticks_of(p, written))
    return given if given >= least else None


def kept(p, age):
    """the greatest difference of the two counts at which the value is surely not older"""
    return floor(age * (1 - p.off) / p.tick) - 1


def judge(p):
    found = []
    due = list(dict.fromkeys(t[0] for t in p.tasks if t[1] in ("every", "rate")))
    named = [n for n, _ in p.watches]
    for name, age, period, rate, response in p.ages:
        if period is not None:                                                   # it is due at a tick, so its values lie at the same places in one
            least = ceil(period / p.tick) + max(1, ceil(ticks_of(p, response))) - 1
        else:
            least = 1 if rate is None else ceil(ticks_of(p, rate) + ticks_of(p, response))
        if kept(p, age) < max(1, least):
            found.append("Q34801 " + name)
    if p.dog is None:
        found += ["Q37202"] if p.tasks and not p.optional else []
    else:
        every, startup, window = p.dog
        found += ["Q37210 " + n for n in due if n not in named]
        for k, (n, written) in enumerate(p.watches):
            lines = [t for t in p.tasks if t[0] == n]
            if n in named[:k]:
                found.append("Q34303 " + n)
            elif any(bound(p, t, written) is None for t in lines):
                found.append(("Q34311 " if written is None else "Q34301 ") + n)
        found += ["Q37223 " + m for m, stops in p.modes if not set(named) - stops]
        if (every / p.tick).denominator != 1:
            found.append("Q34808 every")
        if p.start >= startup:
            found.append("Q34308")
        start = smallest(p, startup * p.hi)
        if window is not None and not p.has_window:
            found.append("Q07009 window")
        else:
            run = loads(p)
            found += ["Q33108 " + run] if isinstance(run, str) else []
        found += ["Q33108 start"] if start is None else []
    if found:
        return ", ".join(found)
    out, us = ["ok"], lambda seconds: ceil(seconds * 10 ** 6)
    if p.dog is not None:
        opened = "" if window is None else " open %s" % "..".join(str(opens(p, c)) for _, c in run)
        still, slow = run[0][0] * run[0][1] / p.lo, p.tick / (1 - p.off)
        out += ["run %s%s" % ("..".join("%dx%d" % x for x in run), opened), "start %dx%d" % start, "still %d" % us(still)]
        for n, written in p.watches:
            for most in [bound(p, t, written) for t in p.tasks if t[0] == n]:    # the last kick is at most `most` ticks behind it, and one tick late
                out.append("%s %d %d" % (n, us((most + p.dog[0] / p.tick + 1) * slow), us((most + 1) * slow + still)))
    out += ["age %s %d" % (a[0], kept(p, a[1])) for a in p.ages]
    left = list(dict.fromkeys(t[0] for t in p.tasks if t[0] not in named))
    return ", ".join(out + ["unwatched " + " ".join(left)] * bool(left))


def read(text):
    programs, now = [], []
    for line in text.splitlines() + [""]:
        line = line.split("#")[0].rstrip()
        if line.startswith("=") or not line.strip():
            if now:
                programs.append(("\n".join(now), line[1:].strip() if line.startswith("=") else None))
            now = []
        else:
            now.append(line)
    return programs


def main():
    files = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(files) != 1:
        sys.exit(__doc__)
    bad, n = 0, 0
    for n, (text, want) in enumerate(read(open(files[0]).read()), 1):
        got = judge(Program(text))
        if "--check" not in sys.argv:
            print(n, got)
        elif got != want:
            bad += 1
            print("program %d: %s, expected %s" % (n, got, want))
    if "--check" in sys.argv:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
