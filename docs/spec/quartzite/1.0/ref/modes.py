#!/usr/bin/env python3
"""Reference for the change of a mode (chapter 10b): when it comes, and which releases begin around it.
Python 3, standard library only.

The rule. A context is *stopped* while the active mode stops it, or the mode that waits. At each tick, in this order:
1. If no mode waits, the first line `on` of the active mode whose event has come makes its mode the one that waits. This event is used up, and
   events that the active mode does not name are dropped. Another one that it names stays there for the next mode.
2. If a mode waits and no release is open of a context that it stops, it is the active one from now on.
3. A stopped context begins no release, its line is closed, and what its source gives is forgotten. For every other context: a task with a period
   is due when the number of the tick is a multiple of the period; a closed line is opened when its spacing has been counted; a start that was
   held back begins when its spacing has passed.
4. A variable that an entry of a mode sets to its first value is filled by the context that has it, never by the tick: the first release that begins
   after the change begins with that. A release that is open across the change keeps what it has.
Between two ticks the sources work. An edge on an open line enters its handler, and the entry closes the line for ceil(d) + 1 ticks. A signal
starts its task at once, but while the last release is open or its spacing has not passed the start is kept, once.

usage: python3 -I modes.py <file>            prints the result of every program of the file
       python3 -I modes.py --check <file>    compares every program with the result that stands behind it (`= ..`)

A program is a list of lines; a line that begins with `=` holds its result and ends it, and so does a blank line. `#` starts a comment.
All times are in ticks, with at most two digits behind the point.
  every control 2 deadline 1 time 0.3            a task with a period of 2 that needs 0.3 of the processor
  event log e spacing 3 deadline 2 time 0.4      a task that the event `e` starts
  edge btn spacing 5 deadline 1 time 0.05        a handler; its edge has the same name
  signal control 3 0.1 launch                    the third release of `control` signals `launch` when it has had 0.1 of the processor
  mode pad: on launch flight                     a mode; the first one is the entry
  mode flight: stops btn log; on landed ground; on lost pad
  fill control flight ground                     `control` has a variable with `on [mode.flight.entry, mode.ground.entry] -> init`
  at 3.42 btn 7.6 lost                           moments at which an edge or a signal comes from outside
  until 20                                       the end of the run
Handlers lie above tasks, a shorter deadline above a longer one. Equal ones share a level: they do not interrupt each other, and the first in the
file goes first. What falls together with a tick comes before it. A late release goes on, as with `count` on its run line.

The result: the modes with the ticks at which they became active, then for each context the moments at which its releases began to be open. `0-6` are
all moments of its period from 0 to 6. For a handler it is the moment of its entry. Behind `fill` stand those that began by filling.
"""
import sys

TICK = 100                                                                      # the unit is a hundredth of a tick


def units(word):
    whole, _, part = word.partition(".")
    if not (whole + part).isdigit() or len(part) > 2:
        raise SystemExit("no time: `%s`" % word)
    return int(whole) * TICK + int((part + "00")[:2])


class Context:
    def __init__(self, kind, words):
        self.kind, self.name = kind, words[0]
        self.source = words.pop(1) if kind == "event" else words[0] if kind == "edge" else None
        if kind != "every":
            assert words.pop(1) == "spacing"
        assert words[2] == "deadline" and words[4] == "time"
        self.period, self.deadline, self.time = units(words[1]), units(words[3]), units(words[5])
        self.level = (kind == "edge", -self.deadline)


class Program:
    def __init__(self, text):
        self.contexts, self.signals, self.modes, self.outside, self.until, self.fills = [], {}, [], [], 0, {}
        for line in text.splitlines():
            head, *w = line.replace(":", " : ").replace(";", " ; ").split()
            if head in ("every", "event", "edge"):
                self.contexts.append(Context(head, w))
            elif head == "signal":
                self.signals.setdefault((w[0], int(w[1])), []).append((units(w[2]), w[3]))
            elif head == "mode":
                stops, on = set(), []
                for part in " ".join(w[2:]).split(";"):
                    p = part.split()
                    if p[:1] == ["stops"]:
                        stops |= set(p[1:])
                    elif p[:1] == ["on"]:
                        on.append((p[1], p[2]))
                self.modes.append((w[0], stops, on))
            elif head == "at":
                self.outside += [(units(t), s) for t, s in zip(w[::2], w[1::2])]
            elif head == "fill":
                self.fills[w[0]] = set(w[1:])
            elif head == "until":
                self.until = units(w[0])
            else:
                raise SystemExit("unknown line `%s`" % line)
        self.outside.sort(key=lambda x: x[0])
        for s in self.signals.values():
            s.sort(key=lambda x: x[0])


class Machine:
    def __init__(self, p):
        self.p, self.now = p, 0
        self.mode, self.waits = p.modes[0], None                                # the active mode, the one that waits
        self.come = set()                                                       # events of modes that have come
        self.stopped = set(self.mode[1])
        self.open = {}                                                          # a context with an open release: the processor time that it has had
        self.lines, self.asks, self.shut = set(), set(), {}                     # open lines, edges that wait for the processor, ticks still to count
        self.kept, self.last = set(), {}                                        # starts that are kept, the moment of the last start
        self.begun = {c.name: [] for c in p.contexts}
        self.to_fill, self.filled = set(), {c.name: [] for c in p.contexts}
        self.changes = [(0, self.mode[0])]
        self.run()

    def run(self):
        outside = list(self.p.outside)
        while self.now < self.p.until:
            while outside and outside[0][0] <= self.now:
                self.comes(outside.pop(0)[1])
            if self.now % TICK == 0:
                self.tick(self.now // TICK)
            c = self.highest()
            if c and c.name not in self.open:                                   # the entry of a handler
                self.asks.discard(c.name)
                self.lines.discard(c.name)
                self.shut[c.name] = -(-c.period // TICK) + 1
                self.begin(c)
            until = [(self.now // TICK + 1) * TICK] + [t for t, _ in outside[:1]]
            if c:
                had = self.open[c.name]
                marks = self.p.signals.get((c.name, len(self.begun[c.name])), [])
                until.append(self.now + min([m for m, _ in marks if m > had] + [c.time]) - had)
            step = min(until) - self.now
            self.now += step
            if c:
                self.open[c.name] = had + step
                for m, e in marks:
                    if had < m <= had + step:
                        self.comes(e)
                if had + step == c.time:
                    del self.open[c.name]
                    if c.name in self.kept and self.spaced(c):
                        self.begin(c)

    def highest(self):
        """who has the processor: the highest level, there first the one that has begun, then the first in the file"""
        ready = [c for c in self.p.contexts if c.name in self.open or c.name in self.asks]
        return max(ready, key=lambda c: (c.level, self.open.get(c.name, 0) > 0, -self.p.contexts.index(c)), default=None)

    def begin(self, c):
        self.kept.discard(c.name)
        self.open[c.name] = 0
        self.last[c.name] = self.now
        self.begun[c.name].append(self.now)
        if c.name in self.to_fill:
            self.to_fill.discard(c.name)
            self.filled[c.name].append(self.now)

    def spaced(self, c):
        return c.name not in self.last or self.now >= self.last[c.name] + c.period

    def comes(self, source):
        """an edge or a signal"""
        if any(source == e for _, _, on in self.p.modes for e, _ in on):
            self.come.add(source)
        for c in self.p.contexts:
            if c.source != source or c.name in self.stopped:
                continue
            if c.kind == "edge":
                if c.name in self.lines:
                    self.asks.add(c.name)
            elif c.name in self.open or not self.spaced(c):
                self.kept.add(c.name)
            else:
                self.begin(c)

    def tick(self, number):
        if self.waits is None:
            on = self.mode[2]
            for event, name in on:
                if event in self.come:
                    self.waits = next(m for m in self.p.modes if m[0] == name)
                    self.come.discard(event)
                    break
            self.come &= {event for event, _ in on}
        if self.waits and not any(name in self.open for name in self.waits[1]):
            self.mode, self.waits = self.waits, None
            self.changes.append((number, self.mode[0]))
            self.to_fill |= {name for name, modes in self.p.fills.items() if self.mode[0] in modes}
        self.stopped = self.mode[1] | (self.waits[1] if self.waits else set())
        for c in self.p.contexts:
            self.shut[c.name] = max(0, self.shut.get(c.name, 0) - 1)
            if c.name in self.stopped:
                self.lines.discard(c.name)
                self.asks.discard(c.name)
                self.kept.discard(c.name)
            elif c.kind == "every":
                if self.now % c.period == 0 and c.name not in self.open:        # one that is due while the last is open is left out
                    self.begin(c)
            elif c.kind == "edge":
                if self.shut[c.name] == 0:
                    self.lines.add(c.name)
            elif c.name in self.kept and c.name not in self.open and self.spaced(c):
                self.begin(c)


def written(c, moments, filled):
    def number(t):
        return "%d" % (t // TICK) if t % TICK == 0 else ("%d.%02d" % divmod(t, TICK)).rstrip("0")
    out = []
    for t in moments:
        if c.kind == "every" and out and out[-1][1] + c.period == t:
            out[-1][1] = t
        else:
            out.append([t, t])
    return " ".join([c.name] + [number(a) if a == b else number(a) + "-" + number(b) for a, b in out] + ["fill"] * bool(filled) + [number(t) for t in filled])


def judge(p):
    m = Machine(p)
    return "; ".join([", ".join("%s %d" % (name, at) for at, name in m.changes)] + [written(c, m.begun[c.name], m.filled[c.name]) for c in p.contexts])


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
