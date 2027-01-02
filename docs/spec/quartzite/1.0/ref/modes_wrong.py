#!/usr/bin/env python3
"""Wrong versions. Each one of modes.py must be found by modes_run.c on random programs and be seen by at least five programs of modes.txt; each
wrong runtime inside modes_run.c must do harm that its letters show, without a look at modes.py.
usage: python3 -I modes_wrong.py <random programs for each>"""
import os
import random
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from modes_attack import load, make, numbers, raw, run  # noqa: E402

FREE = "if self.waits and not any(name in self.open for name in self.waits[1]):"
STOP = "self.stopped = self.mode[1] | (self.waits[1] if self.waits else set())"
BEFORE = (STOP, "before, " + STOP.replace(" = ", " = self.stopped, ", 1))
DUE = "if self.now % c.period == 0 and c.name not in self.open:"
FILL = "self.to_fill |= {name for name, modes in self.p.fills.items() if self.mode[0] in modes}"
WRONG = [
    ("the change waits for nobody", (FREE, "if self.waits:")),
    ("the change waits for every release", (FREE, FREE.replace("self.waits[1]", "self.begun"))),
    ("the change waits for what the active mode stops", (FREE, FREE.replace("self.waits[1]", "self.mode[1]"))),
    ("the change does not wait for handlers", (FREE, FREE.replace("self.waits[1]", "self.waits[1] - {c.name for c in self.p.contexts if c.kind == 'edge'}"))),
    ("the change comes one tick after the look", ("self.come.discard(event)", "self.come.discard(event)\n                    self.seen = number"),
     (FREE, FREE[:-1] + " and number > self.seen:")),
    ("the change comes at the end of the last release", ("                    del self.open[c.name]\n", "                    del self.open[c.name]\n                    if self.waits and not any(x in self.open for x in self.waits[1]):\n"
     "                        self.mode, self.waits = self.waits, None\n                        self.changes.append((self.now // TICK, self.mode[0]))\n                        self.stopped = set(self.mode[1])\n")),
    ("two changes in one tick", ("self.changes.append((number, self.mode[0]))", "self.changes.append((number, self.mode[0]))\n            return self.tick(number)")),
    ("what the waiting mode stops still begins", (STOP, "self.stopped = set(self.mode[1])")),
    ("what the active mode stops begins while a mode waits", (STOP, "self.stopped = set(self.waits[1] if self.waits else self.mode[1])")),
    ("what a mode has stopped never comes back", (STOP, STOP.replace(" = ", " = self.stopped | ", 1))),
    ("the entry mode stops nothing", ("self.mode, self.waits = p.modes[0], None", "self.mode, self.waits = (p.modes[0][0], set(), p.modes[0][2]), None")),
    ("the last line of a mode counts", ("for event, name in on:", "for event, name in reversed(on):")),
    ("the event is not used up", ("                    self.come.discard(event)\n", "")),
    ("an event that is not named stays", ("self.come &= {event for event, _ in on}", "pass")),
    ("every event is dropped at the look", ("self.come &= {event for event, _ in on}", "self.come.clear()")),
    ("events that come while a mode waits are lost", (FREE, "if self.waits:\n            self.come.clear()\n        " + FREE)),
    ("a task that starts again is due at once", BEFORE, (DUE, "if (self.now % c.period == 0 or c.name in before) and c.name not in self.open:")),
    ("a task that starts again is due a period later", (STOP, BEFORE[1] + "\n        self.base = {**getattr(self, 'base', {}), **{x: self.now for x in before - self.stopped}}"),
     (DUE, "if (self.now - self.base.get(c.name, 0)) % c.period == 0 and c.name not in before - self.stopped and c.name not in self.open:")),
    ("a line is opened at the change", BEFORE, ("if self.shut[c.name] == 0:", "if self.shut[c.name] == 0 or c.name in before:")),
    ("the spacing stands still in a stop", ("self.shut.get(c.name, 0) - 1)", "self.shut.get(c.name, 0) - (c.name not in self.stopped))")),
    ("a line is closed for one tick less", ("-(-c.period // TICK) + 1", "-(-c.period // TICK)")),
    ("an edge that waits enters after the stop", ("                self.lines.discard(c.name)\n                self.asks.discard(c.name)\n                self.kept", "                self.lines.discard(c.name)\n                self.kept")),
    ("a kept start outlives the stop", ("                self.asks.discard(c.name)\n                self.kept.discard(c.name)\n", "                self.asks.discard(c.name)\n")),
    ("a signal to a stopped task is kept", ("            if c.source != source or c.name in self.stopped:\n", "            if c.source == source and c.name in self.stopped and c.kind == 'event':\n                self.kept.add(c.name)\n"
     "            if c.source != source or c.name in self.stopped:\n"), ("                self.asks.discard(c.name)\n                self.kept.discard(c.name)\n", "                self.asks.discard(c.name)\n")),
    ("a signal during a release is lost", ("                self.kept.add(c.name)\n", "                pass\n")),
    ("a kept start does not ask for the spacing", ("if c.name in self.kept and self.spaced(c):", "if c.name in self.kept:")),
    ("what falls due in a release is kept", (DUE, "if self.now % c.period == 0 and c.name in self.open:\n                    self.kept.add(c.name)\n                elif self.now % c.period == 0:")),
    ("equal levels interrupt each other", ("(c.level, self.open.get(c.name, 0) > 0, ", "(c.level, ")),
    ("a release that is open at the change fills", (FILL, FILL + "\n            for name in self.to_fill & set(self.open):\n                self.to_fill.discard(name)\n                self.filled[name].append(self.now)")),
    ("only what the change starts again fills", (FILL, FILL.replace("in modes}", "in modes and name in self.stopped}"))),
    ("the next change forgets what was to be filled", (FILL, FILL.replace("|=", "="))),
    ("the mode that waits counts as entered", (FILL, "pass"), ("self.come.discard(event)", "self.come.discard(event)\n                    " + FILL.replace("self.mode[0]", "self.waits[0]"))),
    ("a mode fills when it is left", (FILL, FILL.replace("self.mode[0]", "self.changes[-2][1]"))),
    ("every release in the mode fills", ("            self.to_fill.discard(c.name)\n", "")),
    ("the first mode is entered at the start", ("self.to_fill, self.filled = set(), ", "self.to_fill, self.filled = {n for n, m in p.fills.items() if p.modes[0][0] in m}, ")),
]
RUNTIMES = ["the change waits for nobody", "what the waiting mode stops still begins", "a task that starts again is due at once",
            "a task that starts again is due a period later", "the count of the period stands still in a stop", "a line is opened at the change",
            "the spacing is counted from the last tick that was handled", "the watchdog asks what the waiting mode stops", "the change is no sign of life",
            "the change does not wait for handlers", "an edge that waits enters after the stop", "a signal to a stopped task is kept",
            "the change fills the variables itself", "only what the change starts again fills", "the next change forgets what was to be filled"]


def differs(m, text, want):
    try:
        return raw(m, m.Program(text)).strip() != want
    except (AssertionError, RecursionError, KeyError):
        return True


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    path, bad = os.path.join(HERE, "modes.py"), 0
    source, right, r = open(path).read(), load(path, "right"), random.Random(11)
    table = os.path.join(HERE, "modes.txt")
    seen = [t for t, _ in right.read(open(table).read())] if os.path.exists(table) else []
    texts = [make(r) for _ in range(int(sys.argv[1]))]
    ps = [right.Program(t) for t in texts]
    want = [trace.strip() for _, trace in run([numbers(p, 0, 0) for p in ps])]
    seen = [(t, raw(right, right.Program(t)).strip()) for t in seen]
    with tempfile.TemporaryDirectory() as d:
        for k, (name, *changes) in enumerate(WRONG):
            text = source
            for old, new in changes:
                assert text.count(old) == 1, (name, old, text.count(old))
                text = text.replace(old, new)
            with open(os.path.join(d, "w%d.py" % k), "w") as f:
                f.write(text)
            m = load(os.path.join(d, "w%d.py" % k), "w%d" % k)
            found, table_n = sum(differs(m, *x) for x in zip(texts, want)), sum(differs(m, *x) for x in seen)
            bad += found < 1 or table_n < 5
            print("%-55s found %5d times, seen in modes.txt %3d%s" % (name, found, table_n, "" if found and table_n > 4 else "   TOO FEW"), flush=True)
    late = [numbers(p, r.choice([20, 50, 99]), r.randrange(1, 10 ** 9)) for p in ps + [right.Program(make(r)) for _ in range(3 * len(ps))]]
    for k, name in enumerate(RUNTIMES, 1):
        got = [x[0] for x in run(late, k)]
        letters = {c: sum(c in x for x in got) for c in "abcdefghi" if any(c in x for x in got)}
        bad += not letters
        print("runtime %2d: %-60s %s" % (k, name, " ".join("%s %d" % x for x in letters.items()) or "   NOT FOUND"))
    print("%d wrong versions and %d wrong runtimes, %d not found or seen too rarely" % (len(WRONG), len(RUNTIMES), bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
