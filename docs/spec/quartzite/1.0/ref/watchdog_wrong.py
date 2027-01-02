#!/usr/bin/env python3
"""Wrong versions of watchdog.py. Each of WRONG must be found by the simulator, and every one be seen by at least five programs of watchdog.txt.
usage: python3 -I watchdog_wrong.py <random programs for each> [first] [last]"""
import importlib.util
import os
import random
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("a kick is never late", "late = ((every + p.tick) /", "late = (every /"),
    ("the window is asked as if no kick were late", "early = (every - p.tick) /", "early = every /"),
    ("the tick is exact for the late side", "(every + p.tick) / (1 - p.off) + p.path", "(every + p.tick) + p.path"),
    ("the tick is exact for the early side", "(every - p.tick) / (1 + p.off) * p.lo", "(every - p.tick) * p.lo"),
    ("the share is one of the time, not of the frequency", "(every + p.tick) / (1 - p.off) + p.path", "(every + p.tick) * (1 + p.off) + p.path"),
    ("the share counts for the period only, not for the late tick", "(every + p.tick) / (1 - p.off) + p.path", "every / (1 - p.off) + p.tick + p.path"),
    ("the panic path takes no time", "/ (1 - p.off) + p.path) * p.hi", "/ (1 - p.off)) * p.hi"),
    ("the slow end of the clock for the late side", "+ p.path) * p.hi", "+ p.path) * p.lo"),
    ("the fast end of the clock for the window", "(1 + p.off) * p.lo", "(1 + p.off) * p.hi"),
    ("the first count is a whole one", "return ceil(clocks / step) + 1", "return ceil(clocks / step)"),
    ("the clocks are rounded down", "return ceil(clocks / step) + 1", "return floor(clocks / step) + 1"),
    ("the window opens one count early", "return ceil(p.dog[2] * count) + 1", "return ceil(p.dog[2] * count)"),
    ("only the first step is tried", "for step in p.steps:\n        most", "for step in p.steps[:1]:\n        most"),
    ("a load beyond the largest count", "ends = max(least, counts[0]), min(most, counts[-1])", "ends = max(least, counts[0]), most if most < 9999 else least + 9999"),
    ("the largest load ignores the window", "most = p.counts[-1] if not window else floor((floor(early / step) - 1) / window)", "most = p.counts[-1]"),
    ("errors in a row are not counted", "gap = errors * every +", "gap = every +"),
    ("the deadline is left out of the bound", "+ (every if deadline is None else deadline)", ""),
    ("the period is left out of the bound", "gap = errors * every +", "gap = (errors - 1) * every +"),
    ("a source counts its time in ticks", "every * p.off * (kind == \"rate\")", "0"),
    ("a written time counts in ticks", "ceil(ticks_of(p, written))", "ceil(written / p.tick)"),
    ("the sleeps of a round are not looked at", "return given if given >= least else None", "return given"),
    ("a sleep lasts as long as it says", "sum(ceil(ticks_of(p, d)) + 1 for d in sleeps)", "sum(floor(d / p.tick) for d in sleeps)"),
    ("only the longest sleep counts", "sum(ceil(ticks_of(p, d)) + 1 for d in sleeps)", "max([ceil(ticks_of(p, d)) + 1 for d in sleeps] or [0])"),
    ("the tick that looks is never late", "p.dog[0] / p.tick + 1) * slow", "p.dog[0] / p.tick) * slow"),
    ("the tick looks at once, not at the next kick", "most + p.dog[0] / p.tick + 1) * slow", "most + 1) * slow"),
    ("the bound is rounded down to a tick", "/ p.tick)\n        if written", "// p.tick)\n        if written"),
    ("the tick is exact in the times to the end", "p.tick / (1 - p.off)\n", "p.tick\n"),
    ("a hang that stops the tick is found as soon as one that does not", "us((most + 1) * slow + still)", "us((most + p.dog[0] / p.tick + 1) * slow)"),
    ("the last kick comes with the last sign of life", "us((most + 1) * slow + still)", "us(still)"),
    ("the fast end of the clock when the tick stands still", "run[0][0] * run[0][1] / p.lo", "run[0][0] * run[0][1] / p.hi"),
    ("one count less when the tick stands still", "run[0][0] * run[0][1] / p.lo", "run[0][0] * (run[0][1] - 1) / p.lo"),
    ("the start is asked at the slow end of the clock", "start = smallest(p, startup * p.hi)", "start = smallest(p, startup * p.lo)"),
    ("a value may be one tick older", "/ p.tick) - 1\n", "/ p.tick)\n"),
    ("a value is refused one tick too early", "/ p.tick) - 1\n", "/ p.tick) - 2\n"),
    ("an age is counted with an exact tick", "floor(age * (1 - p.off) / p.tick)", "floor(age / p.tick)"),
    ("the age may be as long as the period of the setter", "max(1, ceil(ticks_of(p, response))) - 1", "-1"),
    ("the response of the setter is left out", "max(1, ceil(ticks_of(p, response))) - 1", "0"),
    ("one tick more than the response is asked for", "max(1, ceil(ticks_of(p, response))) - 1", "ceil(ticks_of(p, response)) + 1"),
    ("a source sets the object at a tick", "ceil(ticks_of(p, rate) + ticks_of(p, response))", "ceil(ticks_of(p, rate)) + max(1, ceil(ticks_of(p, response))) - 1 if False else floor(ticks_of(p, rate) + ticks_of(p, response))"),
    ("a source sets the object in the time of the tick", "ceil(ticks_of(p, rate) + ticks_of(p, response))", "ceil((rate + response) / p.tick)"),
    ("only a task with a period needs a line", 't[1] in ("every", "rate")))', 't[1] == "every"))'),
    ("a task that any event starts needs a line", 't[1] in ("every", "rate")))', 't[1] != "background"))'),
    ("only the last run line of a task is asked", "lines = [t for t in p.tasks if t[0] == n]", "lines = [t for t in p.tasks if t[0] == n][-1:]"),
    ("only the first run line of a task is asked", "for most in [bound(p, t, written) for t in p.tasks if t[0] == n]:", "for most in [bound(p, t, written) for t in p.tasks if t[0] == n][:1] * sum(t[0] == n for t in p.tasks):"),
    ("a mode is not looked at", "for m, stops in p.modes if not set(named) - stops]", "for m, stops in p.modes if False]"),
]
# What the simulator cannot see, for it is no matter of time: for these the table alone is asked
TABLE = [
    ("the bound is computed although a longer time is written", "given = least if written is None else", "given = least if written is None or every else"),
    ("a written time is compared in whole ticks", "written is not None and written < gap:", "written is not None and ceil(written / p.tick) < ceil(gap / p.tick):"),
    ("a written time that is too short is taken", "if written is not None and written < gap:", "if False:"),
    ("times in 32 bits of us", "ceil(seconds * 10 ** 6)", "ceil(seconds * 10 ** 6) % 2 ** 32"),
    ("the count of an age in 16 bits", "(a[0], kept(p, a[1]))", "(a[0], kept(p, a[1]) % 2 ** 16)"),
    ("the count of an age in 32 bits", "(a[0], kept(p, a[1]))", "(a[0], kept(p, a[1]) % 2 ** 32)"),
    ("a start as long as `startup` is taken", "if p.start >= startup:", "if p.start > startup:"),
    ("a start that is too long is taken", "if p.start >= startup:", "if False:"),
    ("of two equal loads the larger step", "return min(fit)[1:] if fit else None", "return min(fit, key=lambda x: (x[0], -x[1]))[1:] if fit else None"),
    ("a second line for one task is taken", 'found.append("Q34303 " + n)', "pass"),
    ("a missing time is taken for one too short", '"Q34311 " if written is None', '"Q34301 " if written is None'),
    ("a period of the looks that is no whole number of ticks is taken", "if (every / p.tick).denominator != 1:", "if False:"),
    ("a window on a chip without one is taken", 'found.append("Q07009 window")', 'found += ["Q33108 " + loads(p)] if isinstance(loads(p), str) else ["Q07009"]'),
    ("only a program with a period needs a watchdog", "if p.tasks and not p.optional else []", "if due and not p.optional else []"),
    ("the policy cannot do without a watchdog", "if p.tasks and not p.optional else []", "if p.tasks else []"),
    ("nobody hears who is not watched", '["unwatched " + " ".join(left)] * bool(left)', "[]"),
    ("a background task does not count as watched in a mode", "if not set(named) - stops]", 'if not {t[0] for t in p.tasks if t[0] in named and t[1] != "background"} - stops]'),
]


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def verdict(m, text):
    try:
        return m.judge(m.Program(text))
    except (TypeError, ValueError, IndexError) as e:
        return "breaks: %s" % e


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    first, last = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 else (0, len(WRONG + TABLE))
    sys.dont_write_bytecode = True
    attack, right = load(os.path.join(HERE, "watchdog_attack.py"), "attack"), load(os.path.join(HERE, "watchdog.py"), "right")
    source, bad = open(os.path.join(HERE, "watchdog.py")).read(), 0
    table = right.read(open(os.path.join(HERE, "watchdog.txt")).read()) if os.path.exists(os.path.join(HERE, "watchdog.txt")) else []
    r, programs = random.Random(5), []
    with tempfile.TemporaryDirectory() as d:
        for k, (name, old, new) in list(enumerate(WRONG + TABLE))[first:last]:
            assert source.count(old) == 1, (name, source.count(old))
            path = os.path.join(d, "wrong%d.py" % k)
            open(path, "w").write(source.replace(old, new))
            wrong, n, other, broken = load(path, "wrong%d" % k), 0, 0, 0
            a = attack.Attack(wrong, 100 + k)
            while k < len(WRONG) and n < int(sys.argv[1]) and a.count["differ"] + broken < 10 and other < 200:
                if n == len(programs):
                    c = attack.make(r)
                    programs.append((c, right.judge(right.Program(attack.text(c)))))
                c, result = programs[n]
                n += 1
                says = verdict(wrong, attack.text(c))
                if says != result:                                               # the others say nothing about this version
                    other += 1
                    if says.startswith("breaks"):
                        broken += 1
                        continue
                    a.program(c)
                    if other % 20 == 0:
                        a.flush()
            a.flush()
            found, seen = a.count["differ"] + broken, sum(verdict(wrong, text) != result for text, result in table)
            bad += (found < 1 and k < len(WRONG)) or seen < 5
            print("%-65s %5d programs, %3d judged otherwise, found by the simulator %3d, seen in watchdog.txt %3d%s" % (name, n, other, found, seen, "" if (found > 0 or k >= len(WRONG)) and seen > 4 else "   TOO FEW"), flush=True)
    print("%d wrong versions, %d too few" % (last - first, bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
