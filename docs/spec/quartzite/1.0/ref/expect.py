#!/usr/bin/env python3
"""Reference for chapter 17: what the expectations of a test say about a run.
Python 3, standard library only.

usage: python3 -I expect.py <file>           judges every run of the file and says why
       python3 -I expect.py --check <file>   compares every run with the result that stands behind it (`= ..`)

A run is a list of lines; a blank line ends it, `#` starts a comment.  Times are whole numbers of one unit, such as ns.
  run <length>                                        the run goes from 0 to this time
  net <name> <level> <time>:<level> ..                a net: its level at 0, then its changes; 1 is high, 0 is low
  switch <name> <bounce> <state> <time>:<state> ..    a contact, 1 is closed; at each change it bounces for this time
  value <name> <value> <time>:<value> ..              a voltage or another quantity, it stays until it changes
  event <name> <time> ..                              the times at which an event of the program came
  expect <name> count <probe> <from>..<to> [<window>]        both ends inside; probe: <net>.rose  <net>.fell  <net>.edges  <event>
  expect <name> high <net> <from>..<to> [<window>]           the part of the time at high level, as numbers: 0.25..1
  expect <name> value <value> <from>..<to> [<window>]        inside the band at every moment; `..5` and `5..` are open
  expect <name> text <net> <bit> <byte>,<byte>,.. [<window>] what a terminal reads: 8 bits, no parity, 1 stop bit, the
        length of a bit as a whole number or a fraction (78125/9), the bytes as numbers; `-` for no byte
  window: `after <time>`, `during <time>..<time>`, `within <time>`, `within <time> after <probe>`: one for each time that the
        probe fires; none: the whole run.  What happens at the first moment of a window is in it, what happens at its end is not
The result has a word for each expectation: passed if it holds in each window that lies inside the run, failed if not in one
of them, open if there is none.
"""
import sys
from fractions import Fraction


def number(text, other):
    return Fraction(text) if text else other


class Run:
    def __init__(self, lines):
        of = lambda word: [x[1:] for x in lines if x[0] == word]
        self.length = int(of("run")[0][0])
        self.nets = {x[0]: self.changes(x[1:]) for x in of("net")}
        self.values = {x[0]: self.changes(x[1:]) for x in of("value")}
        self.events = {x[0]: sorted(int(t) for t in x[1:]) for x in of("event")}
        for name, bounce, *states in of("switch"):
            self.nets[name] = self.bounced(self.changes(states), int(bounce))
        self.expects = of("expect")

    @staticmethod
    def changes(words):
        """[(time, value)], the first one at 0; what does not change the value is no change"""
        out = [(0, Fraction(words[0]))]
        for word in words[1:]:
            t, v = word.split(":")
            assert int(t) > out[-1][0] or len(out) > 1 and int(t) >= out[-1][0], "times have to rise: " + word
            if Fraction(v) != out[-1][1]:
                out.append((int(t), Fraction(v)))
        return out

    @staticmethod
    def bounced(changes, bounce):
        """after a change the contact is in its new state for 0.2 of the bounce, in the old one until 0.8, then in the new one;
        the next change ends this and begins anew"""
        out = [changes[0]]
        for k, (t, new) in enumerate(changes[1:], 1):
            old, end = changes[k - 1][1], changes[k + 1][0] if k + 1 < len(changes) else None
            for at, state in ((t, new), (t + Fraction(bounce, 5), old), (t + Fraction(4 * bounce, 5), new)) if bounce else ((t, new),):
                if (end is None or at < end) and state != out[-1][1]:
                    out.append((at, state))
        return out

    # ---------------------------------------------------------------- what can be seen

    def times(self, probe):
        """the times at which a probe fires"""
        if probe in self.events:
            return self.events[probe]
        net, what = probe.rsplit(".", 1)
        return [t for t, level in self.nets[net][1:] if what == "edges" or level == (what == "rose")]

    @staticmethod
    def level(changes, t):
        """the value at this moment; a change counts from its own moment on"""
        return [v for at, v in changes if at <= t][-1]

    def read(self, net, bit):
        """[(begin of the start bit, byte or None)]: what a terminal reads that is connected all the time; None: no stop bit"""
        line, out, free = self.nets[net], [], Fraction(0)
        for (_, before), (t, level) in zip(line, line[1:]):
            if t < free or level != 0:
                continue                                          # inside a byte, or no falling edge
            if self.level(line, t + bit / 2) != 0:
                free = t + bit / 2                                # a spike, no start bit
                continue
            if t + bit * Fraction(19, 2) >= self.length:
                break                                             # the run ends before the stop bit
            byte = sum(int(self.level(line, t + bit * Fraction(2 * k + 3, 2))) << k for k in range(8))
            free = t + bit * Fraction(19, 2)
            out.append((t, byte if self.level(line, free) == 1 else None))
        return out

    # ---------------------------------------------------------------- the windows and the judgement

    def windows(self, words):
        """the windows [from, to) of an expectation that lie inside the run"""
        if not words:
            found = [(0, self.length)]
        elif words[0] == "after":
            found = [(int(words[1]), self.length)]
        elif words[0] == "during":
            found = [tuple(int(x) for x in words[1].split(".."))]
        elif len(words) == 2:
            found = [(0, int(words[1]))]
        else:
            found = [(t, t + int(words[1])) for t in self.times(words[3])]
        return [(a, b) for a, b in found if a < b <= self.length]

    def holds(self, what, words, a, b):
        """does the expectation hold in this window, and what was seen there"""
        if what == "text":
            seen = [byte for t, byte in self.read(words[0], Fraction(words[1])) if a <= t < b]
            return seen == [int(x) for x in words[2].split(",") if x != "-"], seen
        low, high = words[1].split("..")
        if what == "count":
            seen = [sum(a <= t < b for t in self.times(words[0]))]
        elif what == "high":
            line = self.nets[words[0]]
            ends = [t for t, _ in line[1:]] + [b]
            seen = [sum((max(0, min(end, b) - max(t, a)) for (t, level), end in zip(line, ends) if level == 1), Fraction(0)) / (b - a)]
        else:
            line = self.values[words[0]]
            seen = [self.level(line, a)] + [v for t, v in line if a < t < b]
        return all(number(low, x) <= x <= number(high, x) for x in seen), seen

    def judge(self):
        """[(name, passed, failed or open, the first window that decided, what was seen in it)]"""
        out = []
        for name, what, *words in self.expects:
            count = 3 if what == "text" else 2
            windows = self.windows(words[count:])
            results = [(a, b) + self.holds(what, words[:count], a, b) for a, b in windows]
            bad = [x for x in results if not x[2]]
            word = "open" if not results else "failed" if bad else "passed"
            out.append((name, word, (bad or results or [None])[0]))
        return out

    def text(self):
        return " ".join("%s:%s" % (name, word) for name, word, _ in self.judge())

    def report(self):
        lines = []
        for name, word, at in self.judge():
            seen = "" if at is None else ": from %s to %s was seen %s" % (at[0], at[1], ", ".join(str(x) for x in at[3][:8]) or "nothing")
            lines.append("  %-8s %s%s" % (word, name, seen))
        return "\n".join(lines)


def read(text):
    """[(run, the expected result or None)]"""
    runs, now, want = [], [], None
    for line in text.splitlines() + [""]:
        words = line.split("#")[0].split()
        if words and words[0] == "=":
            want = " ".join(words[1:])
        elif words:
            now.append(words)
        elif now and not line.strip():
            runs.append((Run(now), want))
            now, want = [], None
    return runs


def main():
    files = [x for x in sys.argv[1:] if x != "--check"]
    if len(files) != 1:
        sys.exit(__doc__)
    differ, runs = 0, read(open(files[0]).read())
    for k, (r, want) in enumerate(runs, 1):
        if "--check" not in sys.argv:
            print("%d.\n%s\n" % (k, r.report()))
        elif r.text() != want:
            differ += 1
            print("run %d: %s\n   expected: %s" % (k, r.text(), want))
    if "--check" in sys.argv:
        print("%d runs, %d differ" % (len(runs), differ))
        sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
