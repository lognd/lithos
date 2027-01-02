#!/usr/bin/env python3
"""Wrong versions of avr_tail.py. Each must be found by the scheduler of avr_tail_attack.py and be seen by at least five programs of avr_tail.txt.
usage: python3 -I avr_tail_wrong.py <random programs for each>"""
import os
import random
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from avr_tail_attack import load, make, schedule  # noqa: E402

WRONG = [
    ("a section does not change the byte", "max(self.system, int(step[1]))", "self.system"),
    ("the end of a section starts nobody", "self.system = before\n                self.tail()", "self.system = before"),
    ("a signal starts nobody", "self.marks.add(step[1])\n                self.tail()", "self.marks.add(step[1])"),
    ("a task starts on top of an equal one", "self.p.level[t] > self.system]", "self.p.level[t] >= self.system]"),
    ("the lowest ready task goes first", "task = max(ready, key=", "task = min(ready, key="),
    ("one task for each handler", "            self.system = before\n\n    def run", "            self.system = before\n            return\n\n    def run"),
    ("the mark is cleared after the run", "            self.marks.remove(task)\n            before, self.system = self.system, self.p.level[task]\n            self.run(task)\n",
     "            before, self.system = self.system, self.p.level[task]\n            self.run(task)\n            self.marks.discard(task)\n"),
    ("the old level is not put back", "            self.system = before\n\n    def run", "\n    def run"),
    ("the end of a section puts 0 into the byte", "self.system = before\n                self.tail()", "self.system = 0\n                self.tail()"),
    ("a wait forgets where it stood", "self.behind[task] = k", "self.behind[task] = 0"),
    ("a run cannot be interrupted", "for _ in range(int(step[1])):\n                    self.interrupts()\n                    self.pass_time(task)", "self.pass_time(task, int(step[1]))"),
    ("a pause counts its own units only", "while self.now < done:\n                    self.interrupts()\n                    if self.now < done:\n                        self.pass_time(task + \".\")",
     "for _ in range(int(step[1])):\n                    self.interrupts()\n                    self.pass_time(task + \".\")"),
    ("nobody runs in a pause", "while self.now < done:\n                    self.interrupts()\n                    if self.now < done:\n                        self.pass_time(task + \".\")", "self.pass_time(task + \".\", int(step[1]))"),
    ("the interrupt that came first goes first", "h = min(self.due, key=list(self.p.handlers).index)", "h = self.due[0]"),
    ("an interrupt that comes twice is two", "if h not in self.due:", "if True:"),
    ("a lock can be interrupted", "self.pass_time(task, int(step[1]))\n            elif step[0] == \"signal\"", "[(self.interrupts(), self.pass_time(task)) for _ in range(int(step[1]))]\n            elif step[0] == \"signal\""),
    ("of equal tasks the last goes first", "task = max(ready, key=", "task = max(reversed(ready), key="),
    ("the end of a body forgets the first step", "self.behind[task] = 0\n                break", "break"),
    ("a task as high as the ceiling starts in the section", "max(self.system, int(step[1]))", "max(self.system, int(step[1]) - 1)"),
]


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    path = os.path.join(HERE, "avr_tail.py")
    source, right, bad = open(path).read(), load(path, "right"), 0
    table = right.read(open(os.path.join(HERE, "avr_tail.txt")).read()) if os.path.exists(os.path.join(HERE, "avr_tail.txt")) else []
    r = random.Random(11)
    programs = [(text, schedule(right.Program(text))) for text in (make(r) for _ in range(int(sys.argv[1])))]

    def differs(m, text, want):
        try:
            return m.judge(m.Program(text)) != want
        except (AssertionError, RecursionError):
            return True
    with tempfile.TemporaryDirectory() as d:
        for k, (name, old, new) in enumerate(WRONG):
            assert source.count(old) == 1, (name, source.count(old))
            with open(os.path.join(d, "w%d.py" % k), "w") as f:
                f.write(source.replace(old, new))
            m = load(os.path.join(d, "w%d.py" % k), "w%d" % k)
            found, seen = sum(differs(m, *x) for x in programs), sum(differs(m, *x) for x in table)
            bad += found < 1 or seen < 5
            print("%-50s found %5d times, seen in avr_tail.txt %3d%s" % (name, found, seen, "" if found and seen > 4 else "   TOO FEW"), flush=True)
    print("%d wrong versions, %d too few" % (len(WRONG), bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
