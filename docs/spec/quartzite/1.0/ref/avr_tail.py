#!/usr/bin/env python3
"""Reference for the end of a handler on an AVR (chapter 10): one level of interrupts, any number of task levels.
Python 3, standard library only.

The rule. One byte holds the *system level*: 0 in the background, the level of the task that runs, or the ceiling of its open section.
1. A handler runs with interrupts off. At its end, before it returns, it runs the ready tasks:
2. while a ready task lies above the system level, take the highest, clear its mark, put its level into the byte, switch interrupts on, run it,
   switch them off and put the old level back. Then return.
3. A signal in a task sets the mark and does step 2 at once; the end of a section puts the old level back and does step 2. Both begin with
   interrupts off and end with interrupts on.
4. A wait ends the run of a task; its answer sets the mark again, and the task goes on behind the wait.
5. A wait in a section stays in its place, with the ceiling in the byte and interrupts on.

usage: python3 -I avr_tail.py <file>            prints the trace of every program of the file
       python3 -I avr_tail.py --check <file>    compares every program with the result that stands behind it (`= ..`)

A program is a list of lines; a line that begins with `=` holds its result and ends it, and so does a blank line. `#` starts a comment.
  task low 1: run 2; section 3; run 1; pause 4; end; run 1       a task of level 1 and the steps of its body
  handler rx 1: low high                                         a handler that takes 1 unit and gives `low` and `high` something to do
  at 0 rx 5 rx                                                   the moments at which the interrupts come
Steps: `run n` n units of work; `off n` n units with interrupts off (a `lock`); `signal t`; `section c` .. `end` a transaction that keeps the
ceiling c; `pause n` a wait in a section: the chip is done n units later, higher tasks run meanwhile; `wait` a wait outside of a section.
Among tasks of one level the first in the file goes first. An interrupt that comes while its handler has not begun is the same one.

The result lists who has the processor from when to when, `low.` while it pauses in its section, then the number of runs of each task. What
the background gets is not listed.
"""
import sys


class Program:
    def __init__(self, text):
        self.level, self.body, self.handlers, self.at = {}, {}, {}, []
        for line in text.splitlines():
            head, _, rest = line.partition(":")
            w = head.split()
            if w[0] == "task":
                self.level[w[1]], self.body[w[1]] = int(w[2]), [s.split() for s in rest.split(";") if s.strip()]
            elif w[0] == "handler":
                self.handlers[w[1]] = (int(w[2]), rest.split())
            elif w[0] == "at":
                self.at += [(int(t), h) for t, h in zip(w[1::2], w[2::2])]
            else:
                raise SystemExit("unknown line `%s`" % line)
        self.at.sort(key=lambda x: x[0])


class Machine:
    def __init__(self, p):
        self.p, self.now, self.system = p, 0, 0
        self.marks, self.behind, self.runs = set(), dict.fromkeys(p.level, 0), dict.fromkeys(p.level, 0)      # behind: the step at which the task goes on
        self.coming, self.due, self.trace, self.stack = list(p.at), [], [], []
        while self.coming or self.due:                                           # the background
            self.interrupts()
            if self.coming:
                self.now = max(self.now, self.coming[0][0])

    def pass_time(self, who, n=1):
        if self.trace and self.trace[-1][0] == who and self.trace[-1][2] == self.now:
            self.trace[-1][2] += n
        elif n:
            self.trace.append([who, self.now, self.now + n])
        self.now += n

    def interrupts(self):
        """a place at which interrupts are on: every handler whose interrupt has come runs now"""
        while True:
            while self.coming and self.coming[0][0] <= self.now:
                h = self.coming.pop(0)[1]
                if h not in self.due:
                    self.due.append(h)
            if not self.due:
                return
            h = min(self.due, key=list(self.p.handlers).index)
            self.due.remove(h)
            time, tasks = self.p.handlers[h]
            self.pass_time(h, time)
            self.marks |= set(tasks)
            self.tail()

    def tail(self):
        """interrupts are off"""
        while True:
            ready = [t for t in self.p.level if t in self.marks and self.p.level[t] > self.system]
            if not ready:
                return
            task = max(ready, key=lambda t: self.p.level[t])
            self.marks.remove(task)
            before, self.system = self.system, self.p.level[task]
            self.run(task)
            self.system = before

    def run(self, task):
        assert task not in self.stack and all(self.p.level[t] < self.p.level[task] for t in self.stack), "%s on top of %s" % (task, self.stack)
        self.stack.append(task)
        self.runs[task] += 1
        body, k, before = self.p.body[task], self.behind[task], None
        while True:
            self.interrupts()
            if k == len(body):
                self.behind[task] = 0
                break
            step, k = body[k], k + 1
            if step[0] == "run":
                for _ in range(int(step[1])):
                    self.interrupts()
                    self.pass_time(task)
            elif step[0] == "off":
                self.pass_time(task, int(step[1]))
            elif step[0] == "signal":
                self.marks.add(step[1])
                self.tail()
            elif step[0] == "section":
                before, self.system = self.system, max(self.system, int(step[1]))
            elif step[0] == "end":
                self.system = before
                self.tail()
            elif step[0] == "pause":
                done = self.now + int(step[1])
                while self.now < done:
                    self.interrupts()
                    if self.now < done:
                        self.pass_time(task + ".")
            elif step[0] == "wait":
                self.behind[task] = k
                break
            else:
                raise SystemExit("unknown step `%s`" % step[0])
        self.stack.pop()


def judge(p):
    m = Machine(p)
    assert not m.marks and m.system == 0
    return ", ".join("%s %d-%d" % tuple(x) for x in m.trace) + "; " + " ".join("%s %d" % x for x in m.runs.items())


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
