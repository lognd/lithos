#!/usr/bin/env python3
"""Wrong versions of expect.py: each has one plausible mistake, and each must be seen by the vectors and by the second program.
usage: python3 -I expect_wrong.py <vectors> <random runs for each>      build expect_ticks first (see expect_attack.py)"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import expect_attack

WRONG = [
    # windows
    ("a window that the run cuts off is judged", 'if a < b <= self.length]', 'if a < b]'),
    ("a window may not end where the run ends", 'if a < b <= self.length]', 'if a < b < self.length]'),
    ("no window at all is a pass", '"open" if not results', '"passed" if not results'),
    ("no window at all is a failure", '"open" if not results', '"failed" if not results'),
    ("one good window is enough", '"failed" if bad else', '"failed" if len(bad) == len(results) else'),
    ("only the first event opens a window", 'for t in self.times(words[3])]', 'for t in self.times(words[3])[:1]]'),
    ("only the last event opens a window", 'for t in self.times(words[3])]', 'for t in self.times(words[3])[-1:]]'),
    ("a new event ends the window before it", '[(t, t + int(words[1])) for t in self.times(words[3])]',
     '[(t, min([t + int(words[1])] + [x for x in self.times(words[3]) if x > t])) for t in self.times(words[3])]'),
    ("`after` begins with the run", 'found = [(int(words[1]), self.length)]', 'found = [(0, self.length)]'),
    ("`within` without an event is `after`", 'found = [(0, int(words[1]))]', 'found = [(int(words[1]), self.length)]'),
    # events
    ("what happens at the end of a window counts", 'sum(a <= t < b for t', 'sum(a <= t <= b for t'),
    ("the event that opens a window is not in it", 'sum(a <= t < b for t', 'sum(a < t < b for t'),
    ("the level at the start is an edge", 'for t, level in self.nets[net][1:] if', 'for t, level in self.nets[net] if'),
    ("a net that is set to its own level has an edge", 'if Fraction(v) != out[-1][1]:', 'if True:'),
    ("rose and fell are exchanged", 'level == (what == "rose")', 'level == (what == "fell")'),
    ("edges are the rising ones", 'if what == "edges" or level', 'if level'),
    # the time at high level
    ("high is what the net is at the beginning", 'level == 1), Fraction(0)) / (b - a)]', 'level == 1 and t <= a), Fraction(0)) / (b - a)]'),
    ("high counts from the beginning of the run", 'min(end, b) - max(t, a)', 'min(end, b) - t'),
    ("high is a part of the whole run", 'Fraction(0)) / (b - a)]', 'Fraction(0)) / self.length]'),
    ("the last stretch of high is left out", 'for t, _ in line[1:]] + [b]', 'for t, _ in line[1:]] + [0]'),
    ("low is counted", 'zip(line, ends) if level == 1)', 'zip(line, ends) if level == 0)'),
    # a value
    ("the value at the beginning of a window is not looked at", 'seen = [self.level(line, a)] +', 'seen = [self.level(line, a)][:0] +'),
    ("a value counts when it is in the band once", 'return all(number(low, x)', 'return any(number(low, x)'),
    ("only the value at the end counts", 'for t, v in line if a < t < b]\n', 'for t, v in line if a < t < b]\n            seen = seen[-1:]\n'),
    ("the ends of a band are outside", '<= x <= number(high, x)', '<= x < number(high, x + 1)'),
    # the terminal
    ("the terminal looks at the beginning of a bit", 'Fraction(2 * k + 3, 2))', 'Fraction(2 * k + 2, 2))'),
    ("the terminal takes the start bit for data", 'Fraction(2 * k + 3, 2))', 'Fraction(2 * k + 1, 2))'),
    ("the highest bit comes first", '<< k for k', '<< 7 - k for k'),
    ("a spike is a start bit", 'if self.level(line, t + bit / 2) != 0:', 'if False:'),
    ("a broken stop bit is not seen", 'byte if self.level(line, free) == 1 else None', 'byte'),
    ("a byte with a broken stop bit is dropped", '            out.append((t, byte if', '            if self.level(line, free) == 1:\n                out.append((t, byte if'),
    ("every falling edge begins a byte", 'if t < free or level != 0:', 'if level != 0:'),
    ("a byte that the run cuts off is read", 'if t + bit * Fraction(19, 2) >= self.length:', 'if False:'),
    ("a byte belongs to the window in which it ends", 'if a <= t < b]\n            return', 'if a <= t + Fraction(words[1]) * Fraction(19, 2) < b]\n            return'),
    ("the terminal is switched on when the window begins", 'for t, byte in self.read(words[0], Fraction(words[1])) if a <= t < b]',
     'for t, byte in self.on(a).read(words[0], Fraction(words[1])) if a <= t < b]'),
    ("the text has to stand somewhere in what was read", 'return seen == [int(x) for x in words[2].split(",") if x != "-"], seen',
     'return ",".join(str(int(x)) for x in words[2].split(",") if x != "-") in ",".join(str(x) for x in seen), seen'),
    # the contact
    ("a contact does not bounce", 'if bounce else ((t, new),):', 'if False else ((t, new),):'),
    ("a contact bounces when it closes only", 'if bounce else ((t, new),):', 'if bounce and new == 1 else ((t, new),):'),
    ("a contact is open from the start until 0.8", '((t, new), (t + Fraction(bounce, 5), old)', '((t, old), (t + Fraction(bounce, 5), old)'),
    ("a contact goes on bouncing after the next change", 'if (end is None or at < end) and state', 'if state'),
    ("a contact bounces until the end of its time", 'Fraction(4 * bounce, 5)', 'Fraction(5 * bounce, 5)'),
]
ON = '''    def on(self, a):
        """the terminal of one wrong version: it sees nothing before a"""
        import copy
        other = copy.copy(self)
        other.nets = {n: [(0, Fraction(1))] + [(t, v) for t, v in line if t >= a and t > 0] for n, line in self.nets.items()}
        return other

    def judge(self):
'''


def main():
    vectors, count = sys.argv[1], int(sys.argv[2])
    source = open(os.path.join(HERE, "expect.py")).read().replace("    def judge(self):\n", ON)
    texts, wants = [], []
    for block in open(vectors).read().split("\n\n"):
        lines = [x for x in block.split("\n") if x.split("#")[0].strip()]
        if lines:
            texts.append("\n".join(lines[:-1]))
            wants.append(lines[-1][1:].strip())
    r = random.Random(7)
    runs = [expect_attack.random_run(r) for _ in range(count)]
    walk = expect_attack.walked(runs)
    seen = lambda module, ts, ws: sum(a != b for a, b in zip(expect_attack.judged(ts, module), ws))
    good = expect_attack.load(source)
    assert seen(good, texts, wants) == 0 and seen(good, runs, walk) == 0
    weak = 0
    for name, old, new in WRONG:
        assert source.count(old) == 1, (name, source.count(old))
        module = expect_attack.load(source.replace(old, new))
        a, b = seen(module, texts, wants), seen(module, runs, walk)
        weak += a < 5 or b == 0
        print("%-60s %4d vectors %6d random runs%s" % (name, a, b, "   NOT SEEN" if not a or not b else "   weak" if a < 5 else ""), flush=True)
    print("%d wrong versions on %d vectors and %d random runs; %d seen too rarely" % (len(WRONG), len(texts), count, weak))
    sys.exit(1 if weak else 0)


if __name__ == "__main__":
    main()
